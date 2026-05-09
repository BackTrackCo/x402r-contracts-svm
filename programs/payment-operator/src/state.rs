// SPDX-License-Identifier: BUSL-1.1
// CONTRACTS UNAUDITED: USE AT YOUR OWN RISK
//! Per-merchant operator state. The PDA's address is also the merchant's
//! operator pubkey (set as `paymentInfo.operator` for every payment routed
//! through this merchant). Storing data + signing-as-PDA in a single
//! account is deliberate: it keeps the operator-pubkey ↔ slot-config
//! binding atomic and means the escrow only sees one "operator" address
//! per merchant.

use anchor_lang::prelude::*;

use crate::SLOT_COUNT;

/// Per-merchant operator instance. PDA seeds: `[b"operator", authority]`.
#[account]
#[derive(Default)]
pub struct OperatorState {
    /// Merchant's wallet/PDA. Signs `update_operator`, `capture`, `void`,
    /// `refund`. Independent from the operator pubkey itself (which is
    /// THIS account's address — derived via the PDA seeds).
    pub authority: Pubkey,
    /// Pre-action `ICondition` programs. `None` slots are skipped.
    pub condition_programs: [Option<Pubkey>; SLOT_COUNT],
    /// Post-action `IHook` programs. `None` slots are skipped.
    pub hook_programs: [Option<Pubkey>; SLOT_COUNT],
    /// PDA bump for `[b"operator", authority]`. Used in `invoke_signed`
    /// when CPIing into the escrow.
    pub bump: u8,
}

impl OperatorState {
    pub const SEED: &'static [u8] = b"operator";
    /// Discriminator (8) + Pubkey + 3*(1 + 32) + 3*(1 + 32) + u8.
    /// Each `Option<Pubkey>` is 1 (tag) + 32 (data) = 33 bytes.
    pub const LEN: usize = 8 + 32 + (SLOT_COUNT * 33) + (SLOT_COUNT * 33) + 1;
}

/// Action discriminants passed to slot programs as the third byte of the
/// `check_condition` / `run` payloads. Lifecycle order so slot programs that
/// switch on the action don't memorize an arbitrary scheme.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionKind {
    Authorize = 0,
    Charge = 1,
    Capture = 2,
    Void = 3,
    Refund = 4,
}

impl ActionKind {
    pub fn as_u8(self) -> u8 {
        self as u8
    }
}
