// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
//! Splits validation: enforce the additive `totalFee = protocolFee + operatorFee`
//! model from EVM. The operator chooses the operator-fee bps within
//! `[minFeeBps, maxFeeBps]`; the protocol-fee portion is always
//! `floor(amount * protocolFeeBps / 10_000)` and goes to the immutable
//! `protocol_fee_receiver`.
//!
//! Rules (also documented in the spec doc):
//!   - `splits.len() <= MAX_SPLITS` (3)
//!   - `sum(splits) == amount`
//!   - exactly one entry to `payment_info.receiver`
//!   - exactly one entry to `protocol_fee_receiver`, with amount =
//!     `floor(amount * protocol_fee_bps / 10_000)`
//!   - at most one entry to `payment_info.fee_receiver` (operator fee), with
//!     `amount` such that `bps = amount * 10_000 / capture_amount` falls in
//!     `[minFeeBps, maxFeeBps]`. Use `bps_from_amount` rounding-inclusive,
//!     same as EVM.
//!   - any other recipient is rejected.

use anchor_lang::prelude::*;

use crate::{errors::EscrowError, state::SplitEntry, MAX_SPLITS};

/// Result of validating a `splits` vector. The values are recorded for
/// event emission / debugging only.
pub struct ValidatedSplits {
    pub receiver_amount: u64,
    pub protocol_fee_amount: u64,
    pub operator_fee_amount: u64,
}

/// Validate splits. `amount` is the capture/charge amount (sum of all splits).
pub fn validate_splits(
    splits: &[SplitEntry],
    amount: u64,
    receiver: &Pubkey,
    protocol_fee_bps: u16,
    protocol_fee_receiver: &Pubkey,
    operator_fee_receiver: &Pubkey,
    min_fee_bps: u16,
    max_fee_bps: u16,
) -> Result<ValidatedSplits> {
    require!(amount > 0, EscrowError::ZeroAmount);
    require!(splits.len() <= MAX_SPLITS, EscrowError::SplitsTooMany);
    require!(min_fee_bps <= max_fee_bps, EscrowError::InvalidFeeBpsRange);
    require!(max_fee_bps <= 10_000, EscrowError::FeeBpsOverflow);
    require!(protocol_fee_bps <= 10_000, EscrowError::FeeBpsOverflow);

    // Use checked arithmetic everywhere — `overflow-checks = true` in release
    // also catches it but explicit is better.
    let expected_protocol_fee: u64 = ((amount as u128) * (protocol_fee_bps as u128) / 10_000u128)
        .try_into()
        .map_err(|_| error!(EscrowError::ExceedsMaxAmount))?;

    let mut receiver_amount: Option<u64> = None;
    let mut protocol_fee_amount: Option<u64> = None;
    let mut operator_fee_amount: u64 = 0;
    let mut sum: u64 = 0;

    for entry in splits.iter() {
        require!(entry.amount > 0, EscrowError::ZeroAmount);
        sum = sum
            .checked_add(entry.amount)
            .ok_or(EscrowError::ExceedsMaxAmount)?;

        if entry.recipient == *receiver {
            require!(receiver_amount.is_none(), EscrowError::SplitsDisallowedRecipient);
            receiver_amount = Some(entry.amount);
        } else if entry.recipient == *protocol_fee_receiver {
            require!(
                protocol_fee_amount.is_none(),
                EscrowError::SplitsDisallowedRecipient
            );
            protocol_fee_amount = Some(entry.amount);
        } else if entry.recipient == *operator_fee_receiver {
            // At most one operator-fee entry. `Some(0)` is impossible because
            // entry.amount > 0 enforced above; a missing entry collapses to 0.
            require!(operator_fee_amount == 0, EscrowError::SplitsDisallowedRecipient);
            operator_fee_amount = entry.amount;
        } else {
            return err!(EscrowError::SplitsDisallowedRecipient);
        }
    }

    require!(sum == amount, EscrowError::SplitsSumMismatch);
    let receiver_amount = receiver_amount.ok_or(EscrowError::SplitsMissingReceiver)?;

    // Protocol fee must always appear (even if bps == 0 the entry is required
    // to be absent in that case — EVM enforces the same: empty config skips
    // the receiver). Pilot rule: if protocol_fee_bps > 0, an entry MUST exist
    // with the exact amount. If protocol_fee_bps == 0, NO entry to the
    // protocol fee receiver is allowed.
    let protocol_fee_amount = if protocol_fee_bps == 0 {
        require!(
            protocol_fee_amount.is_none(),
            EscrowError::SplitsWrongProtocolFee
        );
        0u64
    } else {
        let actual = protocol_fee_amount.ok_or(EscrowError::SplitsMissingProtocolFee)?;
        require!(
            actual == expected_protocol_fee,
            EscrowError::SplitsWrongProtocolFee
        );
        actual
    };

    // Operator fee bps must be within [min, max]. Compute round-down bps and
    // require that `amount * 10_000 / capture_amount == bps_chosen`. Equivalent
    // to "operator fee amount is exactly bps * capture_amount / 10_000" for
    // some integer bps in the allowed range — which prevents the operator
    // from claiming a non-integer-bps fee that would still pass the [min,max] check.
    if operator_fee_amount > 0 {
        // Reverse-derive bps from amount: bps = floor(opfee * 10_000 / amount)
        let derived_bps_u128 = (operator_fee_amount as u128) * 10_000u128 / (amount as u128);
        let derived_bps: u16 = derived_bps_u128
            .try_into()
            .map_err(|_| error!(EscrowError::FeeBpsOverflow))?;

        // Equality check: opfee == bps * amount / 10_000. Round-trip detects
        // operator trying to slip in a non-integer-bps amount.
        let round_trip_amount: u64 = ((derived_bps as u128) * (amount as u128) / 10_000u128)
            .try_into()
            .map_err(|_| error!(EscrowError::ExceedsMaxAmount))?;
        require!(
            round_trip_amount == operator_fee_amount,
            EscrowError::FeeBpsOutOfRange
        );

        require!(
            derived_bps >= min_fee_bps && derived_bps <= max_fee_bps,
            EscrowError::FeeBpsOutOfRange
        );
    } else {
        // operator_fee_amount == 0 is allowed only if min_fee_bps == 0.
        require!(min_fee_bps == 0, EscrowError::FeeBpsOutOfRange);
    }

    Ok(ValidatedSplits {
        receiver_amount,
        protocol_fee_amount,
        operator_fee_amount,
    })
}
