// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
//! `capture` — distribute previously-authorized escrow funds per `splits`.
//! Signer: operator. Direct intra-program SPL transfers; no collector
//! indirection because the vault is the source.

use anchor_lang::prelude::*;
use anchor_spl::token::{transfer, Token, TokenAccount, Transfer};

use crate::errors::EscrowError;
use crate::events::PaymentCaptured;
use crate::splits::validate_splits;
use crate::state::{PaymentInfo, PaymentState, ProtocolFeeConfig, SplitEntry};

#[derive(Accounts)]
#[instruction(payment_info: PaymentInfo)]
pub struct Capture<'info> {
    #[account(address = payment_info.operator @ EscrowError::InvalidSender)]
    pub operator: Signer<'info>,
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
        associated_token::authority = receiver,
    )]
    pub receiver_ata: Account<'info, TokenAccount>,
    /// CHECK: must match `payment_info.receiver`.
    #[account(address = payment_info.receiver)]
    pub receiver: UncheckedAccount<'info>,
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = protocol_fee_receiver,
    )]
    pub protocol_fee_receiver_ata: Account<'info, TokenAccount>,
    /// CHECK: validated against config.
    #[account(address = protocol_fee_config.protocol_fee_receiver @ EscrowError::ProtocolFeeReceiverMismatch)]
    pub protocol_fee_receiver: UncheckedAccount<'info>,
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = operator_fee_receiver,
    )]
    pub operator_fee_receiver_ata: Account<'info, TokenAccount>,
    /// CHECK: validated against payment_info.fee_receiver.
    #[account(address = payment_info.fee_receiver)]
    pub operator_fee_receiver: UncheckedAccount<'info>,
    #[account(
        seeds = [ProtocolFeeConfig::SEED],
        bump = protocol_fee_config.bump,
        constraint = protocol_fee_config.initialized @ EscrowError::ProtocolFeeConfigNotInitialized,
    )]
    pub protocol_fee_config: Account<'info, ProtocolFeeConfig>,
    #[account(address = payment_info.mint @ EscrowError::MintMismatch)]
    pub mint: Account<'info, anchor_spl::token::Mint>,
    pub token_program: Program<'info, Token>,
}

pub fn handler(
    ctx: Context<Capture>,
    payment_info: PaymentInfo,
    amount: u64,
    splits: Vec<SplitEntry>,
) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    require!(amount > 0, EscrowError::ZeroAmount);
    require!(
        now <= payment_info.authorization_expiry,
        EscrowError::AfterAuthorizationExpiry
    );

    let payment_info_hash = payment_info.hash()?;
    require!(
        ctx.accounts.payment_state.payment_info_hash == payment_info_hash,
        EscrowError::PaymentInfoHashMismatch
    );
    require!(
        ctx.accounts.payment_state.capturable_amount >= amount,
        EscrowError::InsufficientAuthorization
    );

    let _validated = validate_splits(
        &splits,
        amount,
        &payment_info.receiver,
        ctx.accounts.protocol_fee_config.protocol_fee_bps,
        &ctx.accounts.protocol_fee_config.protocol_fee_receiver,
        &payment_info.fee_receiver,
        payment_info.min_fee_bps,
        payment_info.max_fee_bps,
    )?;

    let seeds: &[&[u8]] = &[
        PaymentState::SEED,
        ctx.accounts.payment_state.payment_info_hash.as_ref(),
        std::slice::from_ref(&ctx.accounts.payment_state.bump),
    ];
    let signer_seeds = &[seeds];

    for entry in splits.iter() {
        let dest_info = if entry.recipient == payment_info.receiver {
            ctx.accounts.receiver_ata.to_account_info()
        } else if entry.recipient == ctx.accounts.protocol_fee_config.protocol_fee_receiver {
            ctx.accounts.protocol_fee_receiver_ata.to_account_info()
        } else if entry.recipient == payment_info.fee_receiver {
            ctx.accounts.operator_fee_receiver_ata.to_account_info()
        } else {
            return err!(EscrowError::SplitsDisallowedRecipient);
        };

        transfer(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.vault.to_account_info(),
                    to: dest_info,
                    authority: ctx.accounts.payment_state.to_account_info(),
                },
                signer_seeds,
            ),
            entry.amount,
        )?;
    }

    let state = &mut ctx.accounts.payment_state;
    state.capturable_amount = state
        .capturable_amount
        .checked_sub(amount)
        .ok_or(EscrowError::InsufficientAuthorization)?;
    state.refundable_amount = state
        .refundable_amount
        .checked_add(amount)
        .ok_or(EscrowError::ExceedsMaxAmount)?;

    emit!(PaymentCaptured {
        payment_info_hash,
        amount,
    });
    Ok(())
}
