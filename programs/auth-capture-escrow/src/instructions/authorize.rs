// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
//! `authorize` — collect funds via the token collector and lock them in the
//! per-payment escrow vault. Two-phase entry point.
//!
//! Signers:
//!   - `operator` — typically a `payment-operator` per-merchant PDA, signing
//!     via `invoke_signed` from the parent CPI.
//!   - Whatever signer the collector requires (typically the payer; passed
//!     through via `remaining_accounts` to the collector).
//!
//! The collector is supplied per-tx; the escrow does not bake it in. This
//! lets the same escrow back SPL Token (via `spl-token-collector`),
//! Token-2022 with extensions (via a future `token2022-collector`), or any
//! other asset-transfer mechanism.

use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{Mint, Token, TokenAccount};

use crate::collectors::{invoke_collector, COLLECT_AUTHORIZE_DISC};
use crate::errors::EscrowError;
use crate::events::PaymentAuthorized;
use crate::state::{PaymentInfo, PaymentState};

#[derive(Accounts)]
#[instruction(payment_info: PaymentInfo)]
pub struct Authorize<'info> {
    /// Operator-as-signer. Validated against `paymentInfo.operator`.
    #[account(address = payment_info.operator @ EscrowError::InvalidSender)]
    pub operator: Signer<'info>,
    /// Per-payment state PDA.
    #[account(
        init,
        payer = rent_payer,
        space = PaymentState::LEN,
        seeds = [PaymentState::SEED, &payment_info.hash()?],
        bump,
    )]
    pub payment_state: Account<'info, PaymentState>,
    /// Escrow vault: associated token account owned by `payment_state`. The
    /// collector will write into this account.
    #[account(
        init_if_needed,
        payer = rent_payer,
        associated_token::mint = mint,
        associated_token::authority = payment_state,
    )]
    pub vault: Account<'info, TokenAccount>,
    #[account(address = payment_info.mint @ EscrowError::MintMismatch)]
    pub mint: Account<'info, Mint>,
    /// Funds rent for the new accounts. Typically the facilitator/feePayer.
    #[account(mut)]
    pub rent_payer: Signer<'info>,
    /// CHECK: collector program; validated only by virtue of the CPI succeeding.
    pub token_collector: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<Authorize>,
    payment_info: PaymentInfo,
    amount: u64,
    collector_data: Vec<u8>,
) -> Result<()> {
    require!(amount > 0, EscrowError::ZeroAmount);
    require!(amount <= payment_info.max_amount, EscrowError::ExceedsMaxAmount);

    let now = Clock::get()?.unix_timestamp;
    require!(
        now <= payment_info.pre_approval_expiry,
        EscrowError::AfterPreApprovalExpiry
    );
    require!(
        payment_info.pre_approval_expiry <= payment_info.authorization_expiry
            && payment_info.authorization_expiry <= payment_info.refund_expiry,
        EscrowError::InvalidExpiries
    );
    require!(
        payment_info.min_fee_bps <= payment_info.max_fee_bps,
        EscrowError::InvalidFeeBpsRange
    );
    require!(payment_info.max_fee_bps <= 10_000, EscrowError::FeeBpsOverflow);

    let state = &mut ctx.accounts.payment_state;
    require!(
        !state.has_collected_payment,
        EscrowError::PaymentAlreadyCollected
    );

    let payment_info_hash = payment_info.hash()?;

    // CPI into the collector. Everything in `remaining_accounts` is forwarded
    // unchanged so the collector can declare its own account list (e.g.
    // payer ATA + payer signer + spl-token program for `spl-token-collector`).
    invoke_collector(
        COLLECT_AUTHORIZE_DISC,
        &ctx.accounts.token_collector.to_account_info(),
        &payment_info_hash,
        amount,
        &collector_data,
        ctx.remaining_accounts,
    )?;

    state.has_collected_payment = true;
    state.capturable_amount = amount;
    state.refundable_amount = 0;
    state.payment_info_hash = payment_info_hash;
    state.bump = ctx.bumps.payment_state;

    emit!(PaymentAuthorized {
        payment_info_hash,
        payer: payment_info.payer,
        amount,
    });

    Ok(())
}
