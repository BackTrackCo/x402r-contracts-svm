// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
//! `refund` — collector handles "external party → payer". For the pilot's
//! `spl-token-collector`, "external party" is the operator's own treasury
//! (an ATA the operator pre-funded). A future cross-chain or
//! receiver-initiated refund collector would slot in here without escrow
//! changes.
//!
//! Signer: operator (validated against `paymentInfo.operator`).

use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token};

use crate::collectors::{invoke_collector, COLLECT_REFUND_DISC};
use crate::errors::EscrowError;
use crate::events::PaymentRefunded;
use crate::state::{PaymentInfo, PaymentState};

#[derive(Accounts)]
#[instruction(payment_info: PaymentInfo)]
pub struct Refund<'info> {
    #[account(address = payment_info.operator @ EscrowError::InvalidSender)]
    pub operator: Signer<'info>,
    #[account(
        mut,
        seeds = [PaymentState::SEED, &payment_info.hash()?],
        bump = payment_state.bump,
    )]
    pub payment_state: Account<'info, PaymentState>,
    #[account(address = payment_info.mint @ EscrowError::MintMismatch)]
    pub mint: Account<'info, Mint>,
    /// CHECK: collector program.
    pub token_collector: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token>,
}

pub fn handler(
    ctx: Context<Refund>,
    payment_info: PaymentInfo,
    amount: u64,
    collector_data: Vec<u8>,
) -> Result<()> {
    require!(amount > 0, EscrowError::ZeroAmount);
    let now = Clock::get()?.unix_timestamp;
    require!(
        now <= payment_info.refund_expiry,
        EscrowError::AfterRefundExpiry
    );

    let payment_info_hash = payment_info.hash()?;
    require!(
        ctx.accounts.payment_state.payment_info_hash == payment_info_hash,
        EscrowError::PaymentInfoHashMismatch
    );
    require!(
        ctx.accounts.payment_state.refundable_amount >= amount,
        EscrowError::InsufficientRefundable
    );

    invoke_collector(
        COLLECT_REFUND_DISC,
        &ctx.accounts.token_collector.to_account_info(),
        &payment_info_hash,
        amount,
        &collector_data,
        ctx.remaining_accounts,
    )?;

    ctx.accounts.payment_state.refundable_amount = ctx
        .accounts
        .payment_state
        .refundable_amount
        .checked_sub(amount)
        .ok_or(EscrowError::InsufficientRefundable)?;

    emit!(PaymentRefunded {
        payment_info_hash,
        amount,
    });
    Ok(())
}
