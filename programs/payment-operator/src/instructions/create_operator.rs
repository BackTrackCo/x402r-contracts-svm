// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
//! Factory ix. Allocates an `OperatorState` PDA at `[b"operator", authority]`
//! and writes the initial slot config. The PDA's address is the operator
//! pubkey for every payment subsequently routed through this merchant.

use anchor_lang::prelude::*;

use crate::events::OperatorCreated;
use crate::state::OperatorState;
use crate::SLOT_COUNT;

#[derive(Accounts)]
pub struct CreateOperator<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        init,
        payer = authority,
        space = OperatorState::LEN,
        seeds = [OperatorState::SEED, authority.key().as_ref()],
        bump,
    )]
    pub operator: Account<'info, OperatorState>,
    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<CreateOperator>,
    condition_programs: [Option<Pubkey>; SLOT_COUNT],
    hook_programs: [Option<Pubkey>; SLOT_COUNT],
) -> Result<()> {
    let op = &mut ctx.accounts.operator;
    op.authority = ctx.accounts.authority.key();
    op.condition_programs = condition_programs;
    op.hook_programs = hook_programs;
    op.bump = ctx.bumps.operator;

    emit!(OperatorCreated {
        authority: op.authority,
        operator: op.key(),
    });
    Ok(())
}
