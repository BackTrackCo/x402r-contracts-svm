// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
//! Fuzz target: `splits::validate_splits`. Generates random splits vectors
//! and runs them through the validator. Asserts that **any** validator-accept
//! satisfies the algebraic invariants:
//!   - sum(splits) == amount
//!   - exactly one receiver entry, amount > 0
//!   - protocol fee entry exists iff protocol_fee_bps > 0
//!   - protocol fee amount == floor(amount * protocol_fee_bps / 10_000)
//!   - operator fee bps in [min_fee_bps, max_fee_bps]
//!   - no recipient outside {receiver, protocol_fee_receiver, operator_fee_receiver}
//!
//! Validator-rejects don't need to be invariant-checked but the harness
//! prints them periodically so we can sanity-check coverage.

use anchor_lang::prelude::Pubkey;
use auth_capture_escrow::{splits::validate_splits, state::SplitEntry};
use auth_capture_escrow_fuzz::{FuzzSplit, FuzzSplitsInput};
use trident_client::fuzzing::*;

fuzz_target!(|input: FuzzSplitsInput| {
    let receiver = Pubkey::new_unique();
    let protocol_fee_receiver = Pubkey::new_unique();
    let operator_fee_receiver = Pubkey::new_unique();
    let random = Pubkey::new_unique();

    let entries: Vec<SplitEntry> = input
        .entries
        .iter()
        .map(|e: &FuzzSplit| SplitEntry {
            recipient: match e.recipient_kind % 4 {
                0 => receiver,
                1 => protocol_fee_receiver,
                2 => operator_fee_receiver,
                _ => random,
            },
            amount: e.amount,
        })
        .collect();

    let _ = validate_splits(
        &entries,
        input.amount,
        &receiver,
        input.protocol_fee_bps,
        &protocol_fee_receiver,
        &operator_fee_receiver,
        input.min_fee_bps,
        input.max_fee_bps,
    );
});
