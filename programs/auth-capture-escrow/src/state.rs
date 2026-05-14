// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
//! On-chain state and `PaymentInfo` definition.
//!
//! `PaymentInfo` is the canonical wire-format struct the SDK encodes via Borsh
//! to derive `payment_info_hash` (sha256 of canonical Borsh bytes). The hash
//! is the seed for the per-payment PDA and the binding between client signature,
//! authorization, and every subsequent operator action.

use anchor_lang::prelude::*;
use sha2::{Digest, Sha256};

/// Canonical `PaymentInfo` for the escrow primitive. Field names mirror the
/// `base/commerce-payments` Solidity struct; the escrow is intentionally
/// scheme-agnostic. Spec-level renames (`captureAuthorizer` ↔ `operator`,
/// `captureDeadline` ↔ `authorizationExpiry`, `refundDeadline` ↔
/// `refundExpiry`) live at the SDK/extra layer.
///
/// Slot dispatch (condition/hook plugins) is NOT in `PaymentInfo`. That's
/// the operator program's concern — `paymentInfo.operator` is a
/// `payment-operator` per-merchant `OperatorState` PDA, and that PDA's
/// account holds the slot config.
///
/// Field order, types, and sizes are part of the wire format and affect
/// the canonical hash; do not reorder.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq, Debug)]
pub struct PaymentInfo {
    /// Single signer permitted to call `capture`/`void`/`refund`/`charge`.
    /// Typically the per-merchant `OperatorState` PDA from the
    /// `payment-operator` factory; may also be a wallet for ad-hoc use.
    pub operator: Pubkey,
    /// Funder of the authorization.
    pub payer: Pubkey,
    /// Final recipient of `payTo` portion of `splits`.
    pub receiver: Pubkey,
    /// SPL token mint. Pilot supports SPL Token only (Token-2022 deferred).
    pub mint: Pubkey,
    /// Maximum amount that can be authorized — capture amount must be ≤ this.
    pub max_amount: u64,
    /// Tx must include `authorize`/`charge` before this.
    pub pre_approval_expiry: i64,
    /// `capture`/`charge` must occur before this.
    pub authorization_expiry: i64,
    /// Refunds allowed until this.
    pub refund_expiry: i64,
    /// Floor on operator-fee bps the operator may select on capture.
    pub min_fee_bps: u16,
    /// Cap on operator-fee bps.
    pub max_fee_bps: u16,
    /// Operator-fee recipient. Independent of the immutable protocol-fee
    /// receiver in `ProtocolFeeConfig`.
    pub fee_receiver: Pubkey,
    /// 32-byte client-supplied salt for uniqueness. EVM uses uint256 — we
    /// accept the raw bytes here and document the cross-SDK invariant in
    /// `scheme_authCapture_svm.md`.
    pub salt: [u8; 32],
}

impl PaymentInfo {
    /// Compute the canonical `payment_info_hash` used as the PDA seed and
    /// the cross-SDK binding. SHA-256 of the Borsh-serialized struct.
    pub fn hash(&self) -> Result<[u8; 32]> {
        let bytes = self.try_to_vec()?;
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        Ok(hasher.finalize().into())
    }
}

/// Per-payment state PDA. Mirrors EVM `PaymentState`.
#[account]
#[derive(Default)]
pub struct PaymentState {
    pub has_collected_payment: bool,
    pub capturable_amount: u64,
    pub refundable_amount: u64,
    pub payment_info_hash: [u8; 32],
    pub bump: u8,
}

impl PaymentState {
    pub const SEED: &'static [u8] = b"payment";
    /// Discriminator (8) + bool + u64 + u64 + [u8;32] + u8.
    pub const LEN: usize = 8 + 1 + 8 + 8 + 32 + 1;
}

/// Immutable protocol-fee config. Initialized once at deploy time; cannot be
/// changed thereafter.
#[account]
#[derive(Default)]
pub struct ProtocolFeeConfig {
    pub initialized: bool,
    pub protocol_fee_bps: u16,
    pub protocol_fee_receiver: Pubkey,
    pub bump: u8,
}

impl ProtocolFeeConfig {
    pub const SEED: &'static [u8] = b"protocol-fee-config";
    /// Discriminator (8) + bool + u16 + Pubkey + u8.
    pub const LEN: usize = 8 + 1 + 2 + 32 + 1;
}

/// One entry in the splits vector — a recipient and the token amount they get.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq, Debug)]
pub struct SplitEntry {
    pub recipient: Pubkey,
    pub amount: u64,
}
