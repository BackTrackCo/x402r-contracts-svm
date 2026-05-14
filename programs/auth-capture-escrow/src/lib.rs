// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
//! x402r authCapture escrow program (pilot, unaudited).
//!
//! Pure escrow primitive. Architectural shape mirrors `base/commerce-payments`
//! `AuthCaptureEscrow`: the program holds funds, enforces expiries, validates
//! splits, and gates state-mutating actions on `paymentInfo.operator`. It
//! does NOT know about slot programs, condition/hook plugins, or operator
//! policy — those live in a separate `payment-operator` program. New
//! asset-transfer methods plug in as `ITokenCollector` programs (see
//! `programs/spl-token-collector/`).
//!
//! Lifecycle:
//!
//! ```text
//! authorize → capture → refund     (two-phase, default)
//! authorize → void                 (two-phase, voided)
//! charge    → refund               (single-shot)
//! reclaim                          (payer escape hatch after capture deadline)
//! ```
//!
//! Operator gating:
//!   - `authorize` and `charge` require the operator to sign
//!     (CPI'd from `payment-operator` signing as a per-merchant PDA).
//!   - `capture`, `void`, `refund` require the operator to sign.
//!   - `reclaim` requires the payer to sign (deadline-based escape hatch
//!     must not be defeasible by the operator).
//!
//! Asset transfer:
//!   - `authorize`, `charge`: CPI into `(token_collector, collector_data)`
//!     so the collector handles "external party → escrow vault".
//!   - `refund`: CPI into `(token_collector, collector_data)` so the collector
//!     handles "external party (operator's treasury) → payer".
//!   - `capture`, `void`, `reclaim`: direct intra-program SPL transfers from
//!     the escrow vault — no collector indirection (the vault is the source).

use anchor_lang::prelude::*;

pub mod collectors;
pub mod errors;
pub mod events;
pub mod instructions;
pub mod splits;
pub mod state;

pub use collectors::*;
pub use errors::*;
pub use events::*;
pub use instructions::*;
pub use state::*;

declare_id!("AcESCRow1111111111111111111111111111111111");

/// Maximum number of `splits` entries on `charge` / `capture`. Pilot accepts
/// up to 3: receiver + protocol fee + operator fee.
pub const MAX_SPLITS: usize = 3;

#[program]
pub mod auth_capture_escrow {
    use super::*;

    /// One-shot initializer for the immutable `ProtocolFeeConfig`. Called once
    /// at deploy time per cluster; cannot be re-invoked. Pilot does NOT support
    /// the EVM-style 7-day timelocked swap.
    pub fn initialize_protocol_fee_config(
        ctx: Context<InitializeProtocolFeeConfig>,
        protocol_fee_bps: u16,
        protocol_fee_receiver: Pubkey,
    ) -> Result<()> {
        instructions::initialize_protocol_fee_config::handler(
            ctx,
            protocol_fee_bps,
            protocol_fee_receiver,
        )
    }

    /// Two-phase path: collect funds via the token collector and lock them
    /// in the per-payment escrow vault. Signers required: operator (typically
    /// CPI'd from `payment-operator` signing as the per-merchant PDA) AND
    /// whatever signer the collector expects (typically the payer).
    pub fn authorize(
        ctx: Context<Authorize>,
        payment_info: PaymentInfo,
        amount: u64,
        collector_data: Vec<u8>,
    ) -> Result<()> {
        instructions::authorize::handler(ctx, payment_info, amount, collector_data)
    }

    /// Single-shot path: collect funds and distribute per `splits` in one tx.
    /// Same signer set as `authorize`, plus the operator co-authorizes splits.
    pub fn charge(
        ctx: Context<Charge>,
        payment_info: PaymentInfo,
        amount: u64,
        splits: Vec<SplitEntry>,
        collector_data: Vec<u8>,
    ) -> Result<()> {
        instructions::charge::handler(ctx, payment_info, amount, splits, collector_data)
    }

    /// Capture (settle) a previously authorized payment. Signer: operator.
    pub fn capture(
        ctx: Context<Capture>,
        payment_info: PaymentInfo,
        amount: u64,
        splits: Vec<SplitEntry>,
    ) -> Result<()> {
        instructions::capture::handler(ctx, payment_info, amount, splits)
    }

    /// Void an authorization (return full capturable to payer). Signer: operator.
    pub fn void(ctx: Context<VoidAuthorization>, payment_info: PaymentInfo) -> Result<()> {
        instructions::void::handler(ctx, payment_info)
    }

    /// Refund a captured payment. The token collector handles "refunder ATA →
    /// payer ATA" — for the pilot's `spl-token-collector`, the operator's
    /// authority pre-funds the source ATA. Signer: operator.
    pub fn refund(
        ctx: Context<Refund>,
        payment_info: PaymentInfo,
        amount: u64,
        collector_data: Vec<u8>,
    ) -> Result<()> {
        instructions::refund::handler(ctx, payment_info, amount, collector_data)
    }

    /// Payer reclaims an unspent authorization after the capture deadline.
    /// Bypasses the operator entirely — the escape hatch must not be
    /// defeasible by the operator. Signer: payer.
    pub fn reclaim(ctx: Context<Reclaim>, payment_info: PaymentInfo) -> Result<()> {
        instructions::reclaim::handler(ctx, payment_info)
    }
}
