// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
//! Payer condition — outer signer must equal `payment_info.payer`.
//! Mirrors `receiver-condition` but checks the payer field. Useful for
//! payer-self-service refunds or payer-arbitrated voids.

use anchor_lang::prelude::*;
use anchor_lang::solana_program::sysvar::instructions::{
    load_current_index_checked, load_instruction_at_checked,
};

declare_id!("pyr1111111111111111111111111111111111111111");

#[program]
pub mod payer_condition {
    use super::*;

    pub fn check_condition(
        ctx: Context<CheckCondition>,
        _payment_info_hash: [u8; 32],
        _action: u8,
    ) -> Result<()> {
        let outer_signer = read_outer_signer(&ctx.accounts.instructions_sysvar)?;
        require_keys_eq!(
            outer_signer,
            ctx.accounts.expected_payer.key(),
            ConditionError::SignerMismatch
        );
        Ok(())
    }
}

#[derive(Accounts)]
pub struct CheckCondition<'info> {
    /// CHECK: instructions sysvar.
    pub instructions_sysvar: UncheckedAccount<'info>,
    /// CHECK: payer pubkey passed by caller.
    pub expected_payer: UncheckedAccount<'info>,
}

pub fn read_outer_signer(sysvar: &AccountInfo) -> Result<Pubkey> {
    let current_idx = load_current_index_checked(sysvar)? as usize;
    let outer_ix = load_instruction_at_checked(current_idx, sysvar)?;
    let signer = outer_ix
        .accounts
        .iter()
        .find(|m| m.is_signer)
        .ok_or(ConditionError::NoOuterSigner)?;
    Ok(signer.pubkey)
}

#[error_code]
pub enum ConditionError {
    #[msg("outer signer does not match payment_info.payer")]
    SignerMismatch,
    #[msg("no signer in outer instruction")]
    NoOuterSigner,
}
