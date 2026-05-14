// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
//! Fuzz target: slot dispatch. Generates random condition_programs /
//! hook_programs slot arrays and exercises the CPI fan-out logic, looking
//! for malformed-account-list crashes or signer leakage. Real CPI execution
//! requires the trident "honggfuzz" feature with a banks client; this
//! scaffold defines the input shape so a follow-up can wire it through.

use auth_capture_escrow::SLOT_COUNT;
use trident_client::fuzzing::*;

#[derive(Arbitrary, Debug, Clone)]
pub struct FuzzSlotInput {
    pub condition_present: [bool; SLOT_COUNT],
    pub hook_present: [bool; SLOT_COUNT],
    pub action: u8,
    pub payment_info_hash: [u8; 32],
    pub amount: u64,
}

fuzz_target!(|_input: FuzzSlotInput| {
    // TODO: stand up a banks-client harness, build the action ix with the
    // sampled slot mask, and invoke. For the pilot we keep this as a scaffold.
});
