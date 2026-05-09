// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
//! Static-address `ICondition` — generic.
//!
//! `init_config(target: Pubkey)` creates a config PDA seeded by
//! `[b"static-address-config", caller_pubkey]`. `check_condition(payment_info_hash, action)`
//! reads the outer transaction's signer through the `instructions` sysvar and
//! requires it equals `config.target`.
//!
//! Most third-party arbiter integrations should fork this as a starting point —
//! it is the smallest useful `ICondition` impl.

use anchor_lang::prelude::*;
use anchor_lang::solana_program::sysvar::instructions::{
    load_current_index_checked, load_instruction_at_checked,
};

declare_id!("StAtAdr1111111111111111111111111111111111");

#[program]
pub mod static_address_condition {
    use super::*;

    pub fn init_config(ctx: Context<InitConfig>, target: Pubkey) -> Result<()> {
        let config = &mut ctx.accounts.config;
        config.target = target;
        config.bump = ctx.bumps.config;
        Ok(())
    }

    /// `ICondition` entry point. Discriminator `sha256("global:check_condition")[..8]`.
    /// Args: `payment_info_hash: [u8;32], action: u8`.
    pub fn check_condition(
        ctx: Context<CheckCondition>,
        _payment_info_hash: [u8; 32],
        _action: u8,
    ) -> Result<()> {
        let outer_signer = read_outer_signer(&ctx.accounts.instructions_sysvar)?;
        require_keys_eq!(
            outer_signer,
            ctx.accounts.config.target,
            ConditionError::SignerMismatch
        );
        Ok(())
    }
}

#[account]
#[derive(Default)]
pub struct StaticAddressConfig {
    pub target: Pubkey,
    pub bump: u8,
}

impl StaticAddressConfig {
    /// Discriminator (8) + Pubkey + u8.
    pub const LEN: usize = 8 + 32 + 1;
    pub const SEED_PREFIX: &'static [u8] = b"static-address-config";
}

#[derive(Accounts)]
#[instruction(target: Pubkey)]
pub struct InitConfig<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        init,
        payer = authority,
        space = StaticAddressConfig::LEN,
        seeds = [StaticAddressConfig::SEED_PREFIX, authority.key().as_ref()],
        bump,
    )]
    pub config: Account<'info, StaticAddressConfig>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CheckCondition<'info> {
    /// CHECK: instructions sysvar — read-only introspection of outer signer.
    pub instructions_sysvar: UncheckedAccount<'info>,
    pub config: Account<'info, StaticAddressConfig>,
}

/// Read the outer transaction's first signer via the instructions sysvar.
/// The outer instruction is the one currently executing one CPI level up;
/// for this CPI, that is the parent action (`charge`/`capture`/`void`/`refund`)
/// in the auth-capture-escrow program. We pick the first signer because the
/// escrow's gated actions place the operator (or the payer for `charge`) in
/// position 0.
pub fn read_outer_signer(sysvar: &AccountInfo) -> Result<Pubkey> {
    let current_idx = load_current_index_checked(sysvar)? as usize;
    let outer_ix = load_instruction_at_checked(current_idx, sysvar)?;
    let signer = outer_ix
        .accounts
        .iter()
        .find(|m| m.is_signer)
        .ok_or(ConditionError::NoOuterSigner)?;
    Ok(signer.pubkey)
}

#[error_code]
pub enum ConditionError {
    #[msg("outer signer does not match target")]
    SignerMismatch,
    #[msg("no signer in outer instruction")]
    NoOuterSigner,
}
