// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
//! `ITokenCollector` CPI helper.
//!
//! Token collectors are pluggable adapters that handle "external party →
//! escrow vault" (authorize/charge) and "external party → payer" (refund).
//! The escrow knows nothing about the asset-transfer method — it just CPIs
//! into the collector with a well-known instruction shape.
//!
//! The pilot ships a single `spl-token-collector`. Future Token-2022,
//! cross-chain, or streaming collectors implement the same interface and
//! slot in.
//!
//! Wire format (the bytes appended to the Anchor instruction discriminator):
//!
//! ```text
//! collect_authorize: [disc(8) | payment_info_hash(32) | amount(u64 LE) | collector_data(Vec<u8>)]
//! collect_refund:    [disc(8) | payment_info_hash(32) | amount(u64 LE) | collector_data(Vec<u8>)]
//! ```
//!
//! The escrow forwards `remaining_accounts` to the collector unchanged so
//! the collector can declare any account list it needs (payer ATA, vault
//! ATA, signer accounts, mint, etc.).

use anchor_lang::prelude::*;
use anchor_lang::solana_program::{instruction::Instruction, program::invoke};

use crate::errors::EscrowError;

/// `sha256("global:collect_authorize")[..8]`. Hard-coded so the escrow
/// doesn't need to parse the IDL at runtime; the collector MUST expose an
/// instruction with this exact name.
pub const COLLECT_AUTHORIZE_DISC: [u8; 8] = [187, 156, 174, 70, 195, 87, 21, 173];

/// `sha256("global:collect_refund")[..8]`.
pub const COLLECT_REFUND_DISC: [u8; 8] = [33, 122, 8, 154, 42, 119, 207, 44];

/// CPI helper for `collect_authorize` and `collect_refund`. The caller picks
/// the discriminator. `remaining` accounts (everything after the collector
/// program account) are passed straight through to the collector.
pub fn invoke_collector<'info>(
    discriminator: [u8; 8],
    collector_program: &AccountInfo<'info>,
    payment_info_hash: &[u8; 32],
    amount: u64,
    collector_data: &[u8],
    accounts: &[AccountInfo<'info>],
) -> Result<()> {
    let mut data = Vec::with_capacity(8 + 32 + 8 + 4 + collector_data.len());
    data.extend_from_slice(&discriminator);
    data.extend_from_slice(payment_info_hash);
    data.extend_from_slice(&amount.to_le_bytes());
    // Borsh `Vec<u8>` length prefix (u32 LE) + payload.
    data.extend_from_slice(&(collector_data.len() as u32).to_le_bytes());
    data.extend_from_slice(collector_data);

    let metas: Vec<AccountMeta> = accounts
        .iter()
        .map(|a| AccountMeta {
            pubkey: *a.key,
            is_signer: a.is_signer,
            is_writable: a.is_writable,
        })
        .collect();

    let mut infos = Vec::with_capacity(accounts.len() + 1);
    infos.extend(accounts.iter().cloned());
    infos.push(collector_program.clone());

    let ix = Instruction {
        program_id: *collector_program.key,
        accounts: metas,
        data,
    };
    invoke(&ix, &infos).map_err(|_| error!(EscrowError::CollectorFailed))
}
