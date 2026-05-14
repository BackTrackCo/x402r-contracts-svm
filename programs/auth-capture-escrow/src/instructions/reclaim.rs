// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
//! `reclaim` — payer recovers their authorized funds after the operator
//! failed to capture before `authorization_expiry`. Direct intra-program
//! transfer (vault → payer ATA), no collector indirection. Bypasses the
//! operator entirely — the escape hatch must not be defeasible.

use anchor_lang::prelude::*;
use anchor_spl::token::{transfer, Mint, Token, TokenAccount, Transfer};

use crate::errors::EscrowError;
use crate::events::PaymentReclaimed;
use crate::state::{PaymentInfo, PaymentState};

#[derive(Accounts)]
#[instruction(payment_info: PaymentInfo)]
pub struct Reclaim<'info> {
    #[account(mut, address = payment_info.payer @ EscrowError::InvalidPayer)]
    pub payer: Signer<'info>,
    #[account(
        mut,
        seeds = [PaymentState::SEED, &payment_info.hash()?],
        bump = payment_state.bump,
        constraint = payment_state.has_collected_payment @ EscrowError::ZeroAuthorization,
    )]
    pub payment_state: Account<'info, PaymentState>,
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = payment_state,
    )]
    pub vault: Account<'info, TokenAccount>,
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = payer,
    )]
    pub payer_ata: Account<'info, TokenAccount>,
    #[account(address = payment_info.mint @ EscrowError::MintMismatch)]
    pub mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<Reclaim>, payment_info: PaymentInfo) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    require!(
        now > payment_info.authorization_expiry,
        EscrowError::ReclaimBeforeDeadline
    );

    let payment_info_hash = payment_info.hash()?;
    require!(
        ctx.accounts.payment_state.payment_info_hash == payment_info_hash,
        EscrowError::PaymentInfoHashMismatch
    );
    let amount = ctx.accounts.payment_state.capturable_amount;
    require!(amount > 0, EscrowError::ZeroAuthorization);

    let seeds: &[&[u8]] = &[
        PaymentState::SEED,
        ctx.accounts.payment_state.payment_info_hash.as_ref(),
        std::slice::from_ref(&ctx.accounts.payment_state.bump),
    ];
    let signer_seeds = &[seeds];
    transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.vault.to_account_info(),
                to: ctx.accounts.payer_ata.to_account_info(),
                authority: ctx.accounts.payment_state.to_account_info(),
            },
            signer_seeds,
        ),
        amount,
    )?;

    ctx.accounts.payment_state.capturable_amount = 0;

    emit!(PaymentReclaimed {
        payment_info_hash,
        amount,
    });
    Ok(())
}
