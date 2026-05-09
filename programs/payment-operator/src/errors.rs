// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
use anchor_lang::prelude::*;

#[error_code]
pub enum OperatorError {
    #[msg("operator pubkey in PaymentInfo does not match the OperatorState PDA")]
    OperatorPubkeyMismatch,
    #[msg("authority signer does not match the operator's authority")]
    AuthorityMismatch,
    #[msg("condition program account list mismatch")]
    ConditionAccountsMismatch,
    #[msg("hook program account list mismatch")]
    HookAccountsMismatch,
    #[msg("CPI to slot program returned non-zero")]
    SlotProgramFailed,
    #[msg("CPI to auth-capture-escrow failed")]
    EscrowCpiFailed,
}
