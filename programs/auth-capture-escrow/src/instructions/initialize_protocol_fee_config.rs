// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
//! One-shot initializer for the immutable `ProtocolFeeConfig`. Once executed
//! at deploy time, the config can never be changed (no upgrade path beyond
//! redeploying the program with a fresh program-id and config PDA). This is
//! the deliberate pilot trade-off — we punt on the EVM 7-day timelocked swap.

use anchor_lang::prelude::*;

use crate::errors::EscrowError;
use crate::state::ProtocolFeeConfig;

#[derive(Accounts)]
pub struct InitializeProtocolFeeConfig<'info> {
    #[account(mut)]
    pub deployer: Signer<'info>,
    #[account(
        init,
        payer = deployer,
        space = ProtocolFeeConfig::LEN,
        seeds = [ProtocolFeeConfig::SEED],
        bump,
    )]
    pub config: Account<'info, ProtocolFeeConfig>,
    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<InitializeProtocolFeeConfig>,
    protocol_fee_bps: u16,
    protocol_fee_receiver: Pubkey,
) -> Result<()> {
    let config = &mut ctx.accounts.config;
    require!(
        !config.initialized,
        EscrowError::ProtocolFeeConfigAlreadyInitialized
    );
    require!(protocol_fee_bps <= 10_000, EscrowError::FeeBpsOverflow);
    config.initialized = true;
    config.protocol_fee_bps = protocol_fee_bps;
    config.protocol_fee_receiver = protocol_fee_receiver;
    config.bump = ctx.bumps.config;
    Ok(())
}
