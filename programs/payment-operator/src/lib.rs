// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
//! `payment-operator` — factory + slot dispatch program for x402r.
//!
//! Architectural role: equivalent to `PaymentOperatorFactory` +
//! `PaymentOperator` in `base/commerce-payments`, collapsed into one Solana
//! program because per-merchant program deploys aren't economical on SVM.
//!
//! Each merchant calls `create_operator(authority, slots...)` once. That
//! ix:
//!   - Allocates an `OperatorState` PDA at `[b"operator", authority]`.
//!   - The PDA's address IS the merchant's operator pubkey
//!     (`paymentInfo.operator` for every payment routed through this merchant).
//!   - The PDA holds the merchant's slot configuration
//!     (`condition_programs`, `hook_programs`).
//!
//! Subsequent ixs (`authorize`, `charge`, `capture`, `void`, `refund`)
//! load the per-merchant `OperatorState`, run pre-action conditions
//! (CPI into each non-null `condition_programs[i]`), CPI into the escrow
//! signing as the `OperatorState` PDA, then run post-action hooks.
//!
//! `reclaim` is NOT exposed here — payers call `auth-capture-escrow.reclaim`
//! directly. The escape hatch must not pass through any operator code.

use anchor_lang::prelude::*;

pub mod errors;
pub mod events;
pub mod instructions;
pub mod slots;
pub mod state;

pub use errors::*;
pub use events::*;
pub use instructions::*;
pub use state::*;

declare_id!("PmtOpr11111111111111111111111111111111111111");

/// Slot-array width. Mirrors EVM's 10-slot operator model at a smaller width
/// for the pilot (open question 5). Bumping this requires a coordinated SDK
/// + program release.
pub const SLOT_COUNT: usize = 3;

#[program]
pub mod payment_operator {
    use super::*;

    /// Factory ix. Creates a per-merchant operator instance: allocates the
    /// `OperatorState` PDA at `[b"operator", authority]` and writes the
    /// initial slot config. The PDA's address becomes
    /// `paymentInfo.operator` for all subsequent payments through this
    /// merchant.
    pub fn create_operator(
        ctx: Context<CreateOperator>,
        condition_programs: [Option<Pubkey>; SLOT_COUNT],
        hook_programs: [Option<Pubkey>; SLOT_COUNT],
    ) -> Result<()> {
        instructions::create_operator::handler(ctx, condition_programs, hook_programs)
    }

    /// Update slot configuration. Signer: the `authority` that created the
    /// operator instance. The operator pubkey itself doesn't change — only
    /// the policy.
    pub fn update_operator(
        ctx: Context<UpdateOperator>,
        condition_programs: [Option<Pubkey>; SLOT_COUNT],
        hook_programs: [Option<Pubkey>; SLOT_COUNT],
    ) -> Result<()> {
        instructions::update_operator::handler(ctx, condition_programs, hook_programs)
    }

    pub fn authorize(
        ctx: Context<OperatorAuthorize>,
        payment_info: auth_capture_escrow::PaymentInfo,
        amount: u64,
        collector_data: Vec<u8>,
    ) -> Result<()> {
        instructions::authorize::handler(ctx, payment_info, amount, collector_data)
    }

    pub fn charge(
        ctx: Context<OperatorCharge>,
        payment_info: auth_capture_escrow::PaymentInfo,
        amount: u64,
        splits: Vec<auth_capture_escrow::SplitEntry>,
        collector_data: Vec<u8>,
    ) -> Result<()> {
        instructions::charge::handler(ctx, payment_info, amount, splits, collector_data)
    }

    pub fn capture(
        ctx: Context<OperatorCapture>,
        payment_info: auth_capture_escrow::PaymentInfo,
        amount: u64,
        splits: Vec<auth_capture_escrow::SplitEntry>,
    ) -> Result<()> {
        instructions::capture::handler(ctx, payment_info, amount, splits)
    }

    pub fn void(
        ctx: Context<OperatorVoid>,
        payment_info: auth_capture_escrow::PaymentInfo,
    ) -> Result<()> {
        instructions::void::handler(ctx, payment_info)
    }

    pub fn refund(
        ctx: Context<OperatorRefund>,
        payment_info: auth_capture_escrow::PaymentInfo,
        amount: u64,
        collector_data: Vec<u8>,
    ) -> Result<()> {
        instructions::refund::handler(ctx, payment_info, amount, collector_data)
    }
}
