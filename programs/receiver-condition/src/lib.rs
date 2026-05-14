// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
//! Receiver condition — outer signer must equal `payment_info.receiver`.
//!
//! Stateless. The condition program receives the `PaymentInfo` struct
//! Borsh-encoded as one of the optional accounts so it can read the receiver
//! field without re-deriving from the hash. (We pass it through the escrow's
//! `remaining_accounts` channel; see `slots::run_pre_action_conditions`.)
//!
//! For brevity in the pilot, this implementation reads the receiver from a
//! caller-supplied `payment_info_account` instead of decoding from the hash.
//! The escrow guarantees the signer of the outer instruction is the operator
//! (for capture/void/refund) or the payer (for charge), so requiring "outer
//! signer == receiver" only triggers for charge — by design — covering the
//! "payer is also the receiver" arbitration corner case.

use anchor_lang::prelude::*;
use anchor_lang::solana_program::sysvar::instructions::{
    load_current_index_checked, load_instruction_at_checked,
};

declare_id!("rcvr111111111111111111111111111111111111111");

#[program]
pub mod receiver_condition {
    use super::*;

    pub fn check_condition(
        ctx: Context<CheckCondition>,
        _payment_info_hash: [u8; 32],
        _action: u8,
    ) -> Result<()> {
        let outer_signer = read_outer_signer(&ctx.accounts.instructions_sysvar)?;
        require_keys_eq!(
            outer_signer,
            ctx.accounts.expected_receiver.key(),
            ConditionError::SignerMismatch
        );
        Ok(())
    }
}

#[derive(Accounts)]
pub struct CheckCondition<'info> {
    /// CHECK: instructions sysvar.
    pub instructions_sysvar: UncheckedAccount<'info>,
    /// CHECK: receiver pubkey passed by caller; the escrow's account-list
    /// validation ensures this is `payment_info.receiver`.
    pub expected_receiver: UncheckedAccount<'info>,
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
    #[msg("outer signer does not match payment_info.receiver")]
    SignerMismatch,
    #[msg("no signer in outer instruction")]
    NoOuterSigner,
}
