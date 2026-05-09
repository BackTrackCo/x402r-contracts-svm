// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
//! `authorize` — runs pre-action conditions, CPIs into
//! `auth-capture-escrow.authorize` signing as the per-merchant operator
//! PDA, runs post-action hooks.

use anchor_lang::prelude::*;
use anchor_lang::solana_program::{instruction::Instruction, program::invoke_signed};

use auth_capture_escrow::PaymentInfo;

use crate::errors::OperatorError;
use crate::slots::{count_filled_slots, run_post_action_hooks, run_pre_action_conditions};
use crate::state::{ActionKind, OperatorState};

/// `sha256("global:authorize")[..8]` of the escrow's `authorize` ix.
/// Hard-coded to keep CPI lean. Keep in sync with the escrow's IDL.
const ESCROW_AUTHORIZE_DISC: [u8; 8] = [46, 9, 7, 154, 184, 220, 197, 87];

#[derive(Accounts)]
#[instruction(payment_info: PaymentInfo)]
pub struct OperatorAuthorize<'info> {
    /// Operator authority (merchant). Signer.
    pub authority: Signer<'info>,
    /// Per-merchant `OperatorState`. Its address is `paymentInfo.operator`.
    #[account(
        seeds = [OperatorState::SEED, authority.key().as_ref()],
        bump = operator.bump,
        constraint = operator.authority == authority.key() @ OperatorError::AuthorityMismatch,
        constraint = operator.key() == payment_info.operator @ OperatorError::OperatorPubkeyMismatch,
    )]
    pub operator: Account<'info, OperatorState>,
    /// CHECK: instructions sysvar — slot programs read the outer signer through this.
    pub instructions_sysvar: UncheckedAccount<'info>,
    /// CHECK: escrow program — invoke_signed target.
    pub auth_capture_escrow_program: UncheckedAccount<'info>,
    // Remaining accounts:
    //   1. The full `auth_capture_escrow::authorize` account list, in the
    //      order declared by the escrow's `Authorize` Accounts struct.
    //   2. Then any additional accounts required by the token collector
    //      (forwarded through escrow's remaining_accounts to the collector).
    //   3. Then condition slot accounts: per filled slot, [program_account,
    //      ...declared_accounts_per_slot[i]] — but for the pilot every slot
    //      declares zero extra accounts so it's just [program_account].
    //   4. Then hook slot accounts in the same shape.
}

pub fn handler(
    ctx: Context<OperatorAuthorize>,
    payment_info: PaymentInfo,
    amount: u64,
    collector_data: Vec<u8>,
) -> Result<()> {
    let payment_info_hash = payment_info.hash()?;
    let conditions = ctx.accounts.operator.condition_programs;
    let hooks = ctx.accounts.operator.hook_programs;
    let n_conditions = count_filled_slots(&conditions);
    let n_hooks = count_filled_slots(&hooks);
    let zero_accs = [0u8; crate::SLOT_COUNT];

    // Partition `remaining_accounts`:
    //   [escrow_accounts (count = N) | condition_slots | hook_slots]
    // The escrow's Authorize struct declares 9 named accounts: operator,
    // payment_state, vault, mint, rent_payer, token_collector, token_program,
    // associated_token_program, system_program. We compute that count from
    // the metas the escrow expects. For the pilot we hardcode 9 and forward
    // any "above-9" accounts as the escrow's own remaining_accounts (which
    // it uses for the collector's account list).
    //
    // The caller is responsible for laying out accounts in the right order.
    // Slot accounts come strictly after escrow's account list.
    const ESCROW_NAMED_ACCOUNTS: usize = 9;

    let total = ctx.remaining_accounts.len();
    let escrow_extras = total
        .checked_sub(ESCROW_NAMED_ACCOUNTS)
        .ok_or(OperatorError::ConditionAccountsMismatch)?
        .checked_sub(n_conditions + n_hooks)
        .ok_or(OperatorError::ConditionAccountsMismatch)?;

    let escrow_section_end = ESCROW_NAMED_ACCOUNTS + escrow_extras;
    let escrow_accounts = &ctx.remaining_accounts[..escrow_section_end];

    // Run pre-action conditions.
    let mut slot_iter = ctx.remaining_accounts[escrow_section_end..].iter();
    if n_conditions > 0 {
        run_pre_action_conditions(
            &conditions,
            &payment_info_hash,
            ActionKind::Authorize,
            &ctx.accounts.instructions_sysvar.to_account_info(),
            &mut slot_iter,
            &zero_accs,
        )?;
    }

    // Build CPI to escrow.authorize.
    let mut data = Vec::with_capacity(8 + 256);
    data.extend_from_slice(&ESCROW_AUTHORIZE_DISC);
    data.extend_from_slice(&payment_info.try_to_vec()?);
    data.extend_from_slice(&amount.to_le_bytes());
    data.extend_from_slice(&(collector_data.len() as u32).to_le_bytes());
    data.extend_from_slice(&collector_data);

    let metas: Vec<AccountMeta> = escrow_accounts
        .iter()
        .map(|a| AccountMeta {
            pubkey: *a.key,
            is_signer: a.is_signer,
            is_writable: a.is_writable,
        })
        .collect();

    let mut infos: Vec<AccountInfo> = escrow_accounts.iter().cloned().collect();
    infos.push(ctx.accounts.auth_capture_escrow_program.to_account_info());

    let auth_key = ctx.accounts.authority.key();
    let bump = ctx.accounts.operator.bump;
    let signer_seeds: &[&[u8]] = &[OperatorState::SEED, auth_key.as_ref(), std::slice::from_ref(&bump)];
    let signers = &[signer_seeds];

    let ix = Instruction {
        program_id: *ctx.accounts.auth_capture_escrow_program.key,
        accounts: metas,
        data,
    };
    invoke_signed(&ix, &infos, signers).map_err(|_| error!(OperatorError::EscrowCpiFailed))?;

    if n_hooks > 0 {
        run_post_action_hooks(
            &hooks,
            &payment_info_hash,
            ActionKind::Authorize,
            amount,
            &ctx.accounts.instructions_sysvar.to_account_info(),
            &mut slot_iter,
            &zero_accs,
        )?;
    }
    Ok(())
}
