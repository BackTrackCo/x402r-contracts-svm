// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
use anchor_lang::prelude::*;

use crate::errors::OperatorError;
use crate::events::OperatorUpdated;
use crate::state::OperatorState;
use crate::SLOT_COUNT;

#[derive(Accounts)]
pub struct UpdateOperator<'info> {
    pub authority: Signer<'info>,
    #[account(
        mut,
        seeds = [OperatorState::SEED, authority.key().as_ref()],
        bump = operator.bump,
        constraint = operator.authority == authority.key() @ OperatorError::AuthorityMismatch,
    )]
    pub operator: Account<'info, OperatorState>,
}

pub fn handler(
    ctx: Context<UpdateOperator>,
    condition_programs: [Option<Pubkey>; SLOT_COUNT],
    hook_programs: [Option<Pubkey>; SLOT_COUNT],
) -> Result<()> {
    let op = &mut ctx.accounts.operator;
    op.condition_programs = condition_programs;
    op.hook_programs = hook_programs;
    emit!(OperatorUpdated {
        authority: op.authority,
        operator: op.key(),
    });
    Ok(())
}
