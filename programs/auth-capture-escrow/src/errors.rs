// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
//! Error codes. Names mirror the EVM `AuthCaptureEscrow` custom errors so the
//! SDK's `invalid_reason` mapping table stays parallel between EVM and SVM.

use anchor_lang::prelude::*;

#[error_code]
pub enum EscrowError {
    #[msg("zero amount")]
    ZeroAmount,
    #[msg("amount exceeds maxAmount")]
    ExceedsMaxAmount,
    #[msg("now > preApprovalExpiry")]
    AfterPreApprovalExpiry,
    #[msg("now > authorizationExpiry")]
    AfterAuthorizationExpiry,
    #[msg("now > refundExpiry")]
    AfterRefundExpiry,
    #[msg("invalid expiry ordering: preApprovalExpiry <= authorizationExpiry <= refundExpiry required")]
    InvalidExpiries,
    #[msg("payment already collected")]
    PaymentAlreadyCollected,
    #[msg("insufficient capturable amount")]
    InsufficientAuthorization,
    #[msg("zero authorization (already captured/voided/reclaimed)")]
    ZeroAuthorization,
    #[msg("insufficient refundable amount")]
    InsufficientRefundable,
    #[msg("operator mismatch")]
    InvalidSender,
    #[msg("payer mismatch")]
    InvalidPayer,
    #[msg("operator fee bps out of [minFeeBps, maxFeeBps] range")]
    FeeBpsOutOfRange,
    #[msg("fee bps > 10_000")]
    FeeBpsOverflow,
    #[msg("invalid fee bps range: minFeeBps > maxFeeBps")]
    InvalidFeeBpsRange,
    #[msg("splits do not sum to amount")]
    SplitsSumMismatch,
    #[msg("splits missing receiver entry")]
    SplitsMissingReceiver,
    #[msg("splits missing protocol fee entry")]
    SplitsMissingProtocolFee,
    #[msg("splits protocol fee amount mismatch")]
    SplitsWrongProtocolFee,
    #[msg("splits operator fee receiver mismatch")]
    SplitsWrongOperatorFeeReceiver,
    #[msg("splits include disallowed recipient")]
    SplitsDisallowedRecipient,
    #[msg("splits exceed MAX_SPLITS")]
    SplitsTooMany,
    #[msg("paymentInfo hash mismatches PDA")]
    PaymentInfoHashMismatch,
    #[msg("payment state mint does not match paymentInfo.mint")]
    MintMismatch,
    #[msg("payment state vault not the expected ATA")]
    VaultMismatch,
    #[msg("protocol fee config has not been initialized")]
    ProtocolFeeConfigNotInitialized,
    #[msg("protocol fee config already initialized")]
    ProtocolFeeConfigAlreadyInitialized,
    #[msg("protocol fee receiver passed in does not match config")]
    ProtocolFeeReceiverMismatch,
    #[msg("CPI to token collector failed")]
    CollectorFailed,
    #[msg("reclaim before capture deadline")]
    ReclaimBeforeDeadline,
    #[msg("token account owner mismatch")]
    TokenAccountOwnerMismatch,
}
