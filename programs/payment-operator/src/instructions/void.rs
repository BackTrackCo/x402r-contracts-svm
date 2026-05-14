// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
use anchor_lang::prelude::*;
use anchor_lang::solana_program::{instruction::Instruction, program::invoke_signed};

use auth_capture_escrow::PaymentInfo;

use crate::errors::OperatorError;
use crate::slots::{count_filled_slots, run_post_action_hooks, run_pre_action_conditions};
use crate::state::{ActionKind, OperatorState};

const ESCROW_VOID_DISC: [u8; 8] = [147, 218, 58, 239, 81, 31, 91, 98];

/// Escrow `VoidAuthorization` named accounts: operator, payment_state,
/// vault, payer_ata, payer, mint, token_program.
const ESCROW_NAMED_ACCOUNTS: usize = 7;

#[derive(Accounts)]
#[instruction(payment_info: PaymentInfo)]
pub struct OperatorVoid<'info> {
    pub authority: Signer<'info>,
    #[account(
        seeds = [OperatorState::SEED, authority.key().as_ref()],
        bump = operator.bump,
        constraint = operator.authority == authority.key() @ OperatorError::AuthorityMismatch,
        constraint = operator.key() == payment_info.operator @ OperatorError::OperatorPubkeyMismatch,
    )]
    pub operator: Account<'info, OperatorState>,
    /// CHECK: instructions sysvar.
    pub instructions_sysvar: UncheckedAccount<'info>,
    /// CHECK: escrow program.
    pub auth_capture_escrow_program: UncheckedAccount<'info>,
}

pub fn handler(ctx: Context<OperatorVoid>, payment_info: PaymentInfo) -> Result<()> {
    let payment_info_hash = payment_info.hash()?;
    let conditions = ctx.accounts.operator.condition_programs;
    let hooks = ctx.accounts.operator.hook_programs;
    let n_conditions = count_filled_slots(&conditions);
    let n_hooks = count_filled_slots(&hooks);
    let zero_accs = [0u8; crate::SLOT_COUNT];

    let total = ctx.remaining_accounts.len();
    let escrow_extras = total
        .checked_sub(ESCROW_NAMED_ACCOUNTS)
        .ok_or(OperatorError::ConditionAccountsMismatch)?
        .checked_sub(n_conditions + n_hooks)
        .ok_or(OperatorError::ConditionAccountsMismatch)?;
    let escrow_section_end = ESCROW_NAMED_ACCOUNTS + escrow_extras;
    let escrow_accounts = &ctx.remaining_accounts[..escrow_section_end];

    let mut slot_iter = ctx.remaining_accounts[escrow_section_end..].iter();
    if n_conditions > 0 {
        run_pre_action_conditions(
            &conditions,
            &payment_info_hash,
            ActionKind::Void,
            &ctx.accounts.instructions_sysvar.to_account_info(),
            &mut slot_iter,
            &zero_accs,
        )?;
    }

    let mut data = Vec::new();
    data.extend_from_slice(&ESCROW_VOID_DISC);
    data.extend_from_slice(&payment_info.try_to_vec()?);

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
        // amount=0 because void returns the full capturable; the slot doesn't
        // need the figure here (it can read PaymentState if it cares).
        run_post_action_hooks(
            &hooks,
            &payment_info_hash,
            ActionKind::Void,
            0,
            &ctx.accounts.instructions_sysvar.to_account_info(),
            &mut slot_iter,
            &zero_accs,
        )?;
    }
    Ok(())
}
