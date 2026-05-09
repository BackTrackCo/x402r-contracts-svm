// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
//! Anchor events. Names mirror EVM `AuthCaptureEscrow` so off-chain indexers
//! can share field semantics across chains.

use anchor_lang::prelude::*;

#[event]
pub struct PaymentAuthorized {
    pub payment_info_hash: [u8; 32],
    pub payer: Pubkey,
    pub amount: u64,
}

#[event]
pub struct PaymentCharged {
    pub payment_info_hash: [u8; 32],
    pub payer: Pubkey,
    pub amount: u64,
}

#[event]
pub struct PaymentCaptured {
    pub payment_info_hash: [u8; 32],
    pub amount: u64,
}

#[event]
pub struct PaymentVoided {
    pub payment_info_hash: [u8; 32],
    pub amount: u64,
}

#[event]
pub struct PaymentRefunded {
    pub payment_info_hash: [u8; 32],
    pub amount: u64,
}

#[event]
pub struct PaymentReclaimed {
    pub payment_info_hash: [u8; 32],
    pub amount: u64,
}
