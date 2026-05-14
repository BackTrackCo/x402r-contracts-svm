# x402r-contracts-svm

Anchor workspace for the x402r `authCapture` scheme on Solana.

> **Pilot. Unaudited.** Mainnet usage is at users' own risk. Pilot scope: `x402r-notes/plans/AUTHCAPTURE_SVM_PILOT.md`. Spec: `x402r-scheme/specs/schemes/authCapture/scheme_authCapture_svm.md`.

## Scope

This branch ships the base commerce-payments primitives only: the escrow and the SPL token collector. The x402r-specific extensions (payment-operator factory, condition plugins) ship in a follow-up PR that stacks on top of this one.

## Architectural symmetry with `base/commerce-payments`

The base primitives are structured so each piece has a direct SVM counterpart of its EVM analog:

| `base/commerce-payments` (EVM) | This workspace (SVM) |
| :--- | :--- |
| `AuthCaptureEscrow` | `auth-capture-escrow` |
| `EIP3009TokenCollector` / `Permit2TokenCollector` | `spl-token-collector` (and future Token-2022 / bridge collectors slot in via the same `ITokenCollector` interface) |

## Programs

| Program | Role |
| --- | --- |
| `auth-capture-escrow` | Pure escrow primitive. Holds funds, enforces expiries, validates splits + protocol fee. CPIs into a token collector for fund movement. Knows nothing about plugins / arbitration. |
| `spl-token-collector` | The pilot's only `ITokenCollector` impl. SPL Token transfers for both `collect_authorize` (payer ATA → vault) and `collect_refund` (treasury → payer). |

`reclaim` lives on the escrow and is called by the payer directly: the payer's deadline-based escape hatch is intentionally not delegated, so it remains callable regardless of any wrappers later layered on top.

## Toolchain

- Anchor 0.31+
- Solana CLI 2.x
- Rust stable
- pnpm 10
- Codama (Kit-client generator)
- Vitest (tests) — Codama-generated client only, no `anchor-ts`
- Trident (fuzz)

```bash
anchor build
anchor test --skip-deploy        # localnet, vitest under the hood
pnpm codama:generate              # regenerates the @x402r/svm-client Kit clients
pnpm fuzz                         # Trident fuzz on splits
```

## Deploy

Program IDs are keypair-derived per cluster. After `anchor deploy`, pin the resulting addresses into `Anchor.toml` and `x402r-scheme/packages/svm/src/authCapture/shared/constants.ts`.

```bash
pnpm deploy:devnet
pnpm deploy:mainnet
```

The protocol-fee config (`protocolFeeBps`, `protocolFeeReceiver`) is **immutable** for this pilot. Both are baked into the escrow program at deploy via the `initialize_protocol_fee_config` one-shot ix; see `migrations/`.

## Layout

```
programs/auth-capture-escrow      # Escrow primitive
programs/spl-token-collector      # ITokenCollector impl for SPL
tests/                            # Vitest + Codama-generated Kit clients
fuzz/                             # Trident fuzz harnesses
migrations/                       # Deploy scripts (devnet + mainnet-beta)
codama/                           # Codama Kit-client generation
```
