// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
//! Slot dispatch — pre-action `condition_programs` and post-action
//! `hook_programs`. CPI fan-out lives here, not in the escrow.
//!
//! Wire format (Anchor instruction discriminator + Borsh args):
//!
//! ```text
//! check_condition: [disc(8) | payment_info_hash(32) | action(u8)]
//! run            : [disc(8) | payment_info_hash(32) | action(u8) | amount(u64 LE)]
//! ```
//!
//! Slot programs receive the outer signer through the `instructions` sysvar
//! (Solana's per-tx introspection account). The escrow does not propagate
//! signer status into the slot CPI, so address-match conditions read the
//! outer signer themselves.

use anchor_lang::prelude::*;
use anchor_lang::solana_program::{instruction::Instruction, program::invoke};
use anchor_lang::solana_program::sysvar::instructions::ID as SYSVAR_INSTRUCTIONS_ID;

use crate::errors::OperatorError;
use crate::state::ActionKind;
use crate::SLOT_COUNT;

/// `sha256("global:check_condition")[..8]`. Slot programs MUST expose an
/// instruction with this exact discriminator.
pub const CHECK_CONDITION_DISC: [u8; 8] = [248, 39, 159, 162, 154, 144, 233, 240];

/// `sha256("global:run")[..8]`.
pub const HOOK_RUN_DISC: [u8; 8] = [123, 28, 160, 105, 247, 128, 121, 9];

/// Invoke every non-null condition program. Each filled slot consumes one
/// program account from `remaining` followed by `accounts_per_slot[i]`
/// declared accounts.
pub fn run_pre_action_conditions<'info>(
    condition_programs: &[Option<Pubkey>; SLOT_COUNT],
    payment_info_hash: &[u8; 32],
    action: ActionKind,
    instructions_sysvar: &AccountInfo<'info>,
    remaining: &mut std::slice::Iter<AccountInfo<'info>>,
    accounts_per_slot: &[u8],
) -> Result<()> {
    require!(
        instructions_sysvar.key() == SYSVAR_INSTRUCTIONS_ID,
        OperatorError::ConditionAccountsMismatch
    );
    for (i, slot) in condition_programs.iter().enumerate() {
        let Some(program_id) = slot else { continue };
        let count = *accounts_per_slot
            .get(i)
            .ok_or(OperatorError::ConditionAccountsMismatch)? as usize;

        let program_info = remaining
            .next()
            .ok_or(OperatorError::ConditionAccountsMismatch)?;
        require!(
            program_info.key == program_id,
            OperatorError::ConditionAccountsMismatch
        );

        let mut metas = Vec::with_capacity(count + 1);
        let mut infos = Vec::with_capacity(count + 2);
        metas.push(AccountMeta::new_readonly(SYSVAR_INSTRUCTIONS_ID, false));
        infos.push(instructions_sysvar.clone());
        for _ in 0..count {
            let acc = remaining
                .next()
                .ok_or(OperatorError::ConditionAccountsMismatch)?;
            metas.push(AccountMeta {
                pubkey: *acc.key,
                is_signer: acc.is_signer,
                is_writable: acc.is_writable,
            });
            infos.push(acc.clone());
        }

        let mut data = Vec::with_capacity(8 + 32 + 1);
        data.extend_from_slice(&CHECK_CONDITION_DISC);
        data.extend_from_slice(payment_info_hash);
        data.push(action.as_u8());

        let ix = Instruction {
            program_id: *program_id,
            accounts: metas,
            data,
        };
        infos.push(program_info.clone());
        invoke(&ix, &infos).map_err(|_| error!(OperatorError::SlotProgramFailed))?;
    }
    Ok(())
}

/// Invoke every non-null hook program after the action's core logic has
/// run. A hook failure aborts the parent ix (CEI: state mutation already
/// happened, abort rolls everything back).
pub fn run_post_action_hooks<'info>(
    hook_programs: &[Option<Pubkey>; SLOT_COUNT],
    payment_info_hash: &[u8; 32],
    action: ActionKind,
    amount: u64,
    instructions_sysvar: &AccountInfo<'info>,
    remaining: &mut std::slice::Iter<AccountInfo<'info>>,
    accounts_per_slot: &[u8],
) -> Result<()> {
    require!(
        instructions_sysvar.key() == SYSVAR_INSTRUCTIONS_ID,
        OperatorError::HookAccountsMismatch
    );
    for (i, slot) in hook_programs.iter().enumerate() {
        let Some(program_id) = slot else { continue };
        let count = *accounts_per_slot
            .get(i)
            .ok_or(OperatorError::HookAccountsMismatch)? as usize;

        let program_info = remaining
            .next()
            .ok_or(OperatorError::HookAccountsMismatch)?;
        require!(
            program_info.key == program_id,
            OperatorError::HookAccountsMismatch
        );

        let mut metas = Vec::with_capacity(count + 1);
        let mut infos = Vec::with_capacity(count + 2);
        metas.push(AccountMeta::new_readonly(SYSVAR_INSTRUCTIONS_ID, false));
        infos.push(instructions_sysvar.clone());
        for _ in 0..count {
            let acc = remaining
                .next()
                .ok_or(OperatorError::HookAccountsMismatch)?;
            metas.push(AccountMeta {
                pubkey: *acc.key,
                is_signer: acc.is_signer,
                is_writable: acc.is_writable,
            });
            infos.push(acc.clone());
        }

        let mut data = Vec::with_capacity(8 + 32 + 1 + 8);
        data.extend_from_slice(&HOOK_RUN_DISC);
        data.extend_from_slice(payment_info_hash);
        data.push(action.as_u8());
        data.extend_from_slice(&amount.to_le_bytes());

        let ix = Instruction {
            program_id: *program_id,
            accounts: metas,
            data,
        };
        infos.push(program_info.clone());
        invoke(&ix, &infos).map_err(|_| error!(OperatorError::SlotProgramFailed))?;
    }
    Ok(())
}

pub fn count_filled_slots(slots: &[Option<Pubkey>; SLOT_COUNT]) -> usize {
    slots.iter().filter(|s| s.is_some()).count()
}
