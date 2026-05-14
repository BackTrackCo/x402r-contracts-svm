// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
//! `charge` — single-shot path: collect funds via the token collector and
//! distribute per `splits` directly to receivers in one tx. Funds never sit
//! in the escrow vault; the collector deposits to vault and the same ix
//! drains the vault per splits.
//!
//! Signers: operator (validated against `paymentInfo.operator`) plus whatever
//! the collector requires (typically payer).

use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{transfer, Mint, Token, TokenAccount, Transfer};

use crate::collectors::{invoke_collector, COLLECT_AUTHORIZE_DISC};
use crate::errors::EscrowError;
use crate::events::PaymentCharged;
use crate::splits::validate_splits;
use crate::state::{PaymentInfo, PaymentState, ProtocolFeeConfig, SplitEntry};

#[derive(Accounts)]
#[instruction(payment_info: PaymentInfo)]
pub struct Charge<'info> {
    #[account(address = payment_info.operator @ EscrowError::InvalidSender)]
    pub operator: Signer<'info>,
    #[account(
        init,
        payer = rent_payer,
        space = PaymentState::LEN,
        seeds = [PaymentState::SEED, &payment_info.hash()?],
        bump,
    )]
    pub payment_state: Account<'info, PaymentState>,
    /// Vault — collector deposits here, then we redistribute. The vault must
    /// exist as the SPL transfer destination but holds funds only briefly
    /// within this ix.
    #[account(
        init_if_needed,
        payer = rent_payer,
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
    pub mint: Account<'info, Mint>,
    #[account(mut)]
    pub rent_payer: Signer<'info>,
    /// CHECK: collector program.
    pub token_collector: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<Charge>,
    payment_info: PaymentInfo,
    amount: u64,
    splits: Vec<SplitEntry>,
    collector_data: Vec<u8>,
) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    require!(amount > 0, EscrowError::ZeroAmount);
    require!(amount <= payment_info.max_amount, EscrowError::ExceedsMaxAmount);
    require!(
        now <= payment_info.pre_approval_expiry,
        EscrowError::AfterPreApprovalExpiry
    );
    require!(
        now <= payment_info.authorization_expiry,
        EscrowError::AfterAuthorizationExpiry
    );
    require!(
        payment_info.pre_approval_expiry <= payment_info.authorization_expiry
            && payment_info.authorization_expiry <= payment_info.refund_expiry,
        EscrowError::InvalidExpiries
    );

    let state = &mut ctx.accounts.payment_state;
    require!(
        !state.has_collected_payment,
        EscrowError::PaymentAlreadyCollected
    );

    let payment_info_hash = payment_info.hash()?;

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

    // Collect funds into vault.
    invoke_collector(
        COLLECT_AUTHORIZE_DISC,
        &ctx.accounts.token_collector.to_account_info(),
        &payment_info_hash,
        amount,
        &collector_data,
        ctx.remaining_accounts,
    )?;

    // Distribute per splits — vault → each recipient ATA, signed by the
    // payment_state PDA.
    let pi_hash = payment_info_hash;
    let bump = ctx.bumps.payment_state;
    let seeds: &[&[u8]] = &[PaymentState::SEED, pi_hash.as_ref(), std::slice::from_ref(&bump)];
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
    state.has_collected_payment = true;
    state.capturable_amount = 0;
    state.refundable_amount = amount;
    state.payment_info_hash = pi_hash;
    state.bump = bump;

    emit!(PaymentCharged {
        payment_info_hash: pi_hash,
        payer: payment_info.payer,
        amount,
    });

    Ok(())
}
