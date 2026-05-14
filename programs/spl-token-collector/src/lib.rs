// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
//! `spl-token-collector` — `ITokenCollector` implementation for SPL Token.
//!
//! Two instructions, both invoked via CPI from `auth-capture-escrow`:
//!
//!   - `collect_authorize(payment_info_hash, amount, _data)`
//!     SPL transfer payer ATA → vault ATA. Authority: payer (signer of the
//!     outer tx; signer status propagates through CPI).
//!
//!   - `collect_refund(payment_info_hash, amount, _data)`
//!     SPL transfer source ATA → payer ATA. Authority: source ATA's authority
//!     (typically the operator's treasury, signed via `invoke_signed` from
//!     `payment-operator`).
//!
//! `collector_data` is unused for the pilot — kept on the wire so future
//! collectors that need extra parameters (Token-2022 transfer hooks,
//! pre-signed authorization receipts, bridge attestations) can use it
//! without breaking the escrow's CPI shape.
//!
//! This is the reference impl. Future Token-2022 / cross-chain collectors
//! can fork this file as a starting point.

use anchor_lang::prelude::*;
use anchor_spl::token::{transfer, Mint, Token, TokenAccount, Transfer};

declare_id!("SPLCo11ector1111111111111111111111111111111");

#[program]
pub mod spl_token_collector {
    use super::*;

    /// Collect funds from payer into vault. Called by escrow on
    /// `authorize` / `charge`.
    ///
    /// `_payment_info_hash` is provided by the escrow so collectors that
    /// want to enforce per-payment policies (rate limits, allowlists) can
    /// inspect it. The pilot's SPL collector ignores it.
    pub fn collect_authorize(
        ctx: Context<CollectAuthorize>,
        _payment_info_hash: [u8; 32],
        amount: u64,
        _data: Vec<u8>,
    ) -> Result<()> {
        require!(amount > 0, CollectorError::ZeroAmount);
        transfer(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.source_ata.to_account_info(),
                    to: ctx.accounts.dest_ata.to_account_info(),
                    authority: ctx.accounts.authority.to_account_info(),
                },
            ),
            amount,
        )?;
        Ok(())
    }

    /// Refund funds from source (operator treasury) to payer ATA. Called by
    /// escrow on `refund`.
    pub fn collect_refund(
        ctx: Context<CollectRefund>,
        _payment_info_hash: [u8; 32],
        amount: u64,
        _data: Vec<u8>,
    ) -> Result<()> {
        require!(amount > 0, CollectorError::ZeroAmount);
        transfer(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.source_ata.to_account_info(),
                    to: ctx.accounts.dest_ata.to_account_info(),
                    authority: ctx.accounts.authority.to_account_info(),
                },
            ),
            amount,
        )?;
        Ok(())
    }
}

/// `collect_authorize` accounts. Called via CPI from escrow; the escrow
/// passes its `remaining_accounts` straight through, so the layout here
/// determines what the escrow's caller must include.
#[derive(Accounts)]
pub struct CollectAuthorize<'info> {
    /// Payer's ATA (source).
    #[account(mut)]
    pub source_ata: Account<'info, TokenAccount>,
    /// Vault ATA (destination, owned by escrow's payment_state PDA).
    #[account(mut)]
    pub dest_ata: Account<'info, TokenAccount>,
    /// Source authority — for SPL: the payer themselves.
    pub authority: Signer<'info>,
    pub mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token>,
}

/// `collect_refund` accounts. The source authority is whoever owns the
/// refund treasury — typically the `payment-operator`'s per-merchant
/// `OperatorState` PDA, signed via `invoke_signed`.
#[derive(Accounts)]
pub struct CollectRefund<'info> {
    /// Treasury ATA (source, typically operator's PDA-owned ATA).
    #[account(mut)]
    pub source_ata: Account<'info, TokenAccount>,
    /// Payer ATA (destination).
    #[account(mut)]
    pub dest_ata: Account<'info, TokenAccount>,
    /// Source authority. May be a wallet or a PDA passed via `invoke_signed`.
    /// CHECK: signer status validated by the SPL transfer CPI itself.
    pub authority: AccountInfo<'info>,
    pub mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token>,
}

#[error_code]
pub enum CollectorError {
    #[msg("zero amount")]
    ZeroAmount,
}
