// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
//! Trident fuzz harness shared types. Each fuzz target binary in
//! `fuzz_tests/` reuses these arbitrary-derived input shapes.

use arbitrary::Arbitrary;

/// One fuzz-generated split entry. Recipient is sampled from a small set of
/// fixtures (receiver / protocol-fee / operator-fee / random unrelated key).
#[derive(Arbitrary, Debug, Clone)]
pub struct FuzzSplit {
    pub recipient_kind: u8, // 0=receiver 1=protocol_fee 2=operator_fee 3=random
    pub amount: u64,
}

#[derive(Arbitrary, Debug, Clone)]
pub struct FuzzSplitsInput {
    pub amount: u64,
    pub protocol_fee_bps: u16,
    pub min_fee_bps: u16,
    pub max_fee_bps: u16,
    pub entries: Vec<FuzzSplit>,
}
