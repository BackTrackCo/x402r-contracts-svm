// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
use anchor_lang::prelude::*;

#[event]
pub struct OperatorCreated {
    pub authority: Pubkey,
    pub operator: Pubkey,
}

#[event]
pub struct OperatorUpdated {
    pub authority: Pubkey,
    pub operator: Pubkey,
}
