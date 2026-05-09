# x402r-contracts-svm

Anchor workspace for the x402r `authCapture` scheme on Solana.

> **Pilot. Unaudited.** Mainnet usage is at users' own risk. Pilot scope: `x402r-notes/plans/AUTHCAPTURE_SVM_PILOT.md`. Spec: `x402r-scheme/specs/schemes/authCapture/scheme_authCapture_svm.md`.

## Architectural symmetry with `base/commerce-payments`

The pilot is structured so each commerce-payments-adjacent piece has a direct SVM counterpart and could plausibly merge upstream into `x402-foundation/x402` later:

| `base/commerce-payments` (EVM) | This workspace (SVM) |
| :--- | :--- |
| `AuthCaptureEscrow` | `auth-capture-escrow` |
| `PaymentOperatorFactory` + `PaymentOperator` | `payment-operator` (factory + per-merchant instances via PDAs) |
| `EIP3009TokenCollector` / `Permit2TokenCollector` | `spl-token-collector` (and future Token-2022 / bridge collectors slot in via the same `ITokenCollector` interface) |
| `Operator` plugin slots (conditions, hooks) | `static-address-condition`, `receiver-condition`, `payer-condition` (any third-party `ICondition` / `IHook` impl slots in) |

## Programs

| Program | Role |
| --- | --- |
| `auth-capture-escrow` | Pure escrow primitive. Holds funds, enforces expiries, validates splits + protocol fee. CPIs into a token collector for fund movement. Knows nothing about plugins / arbitration. |
| `payment-operator` | Factory: `create_operator` allocates a per-merchant `OperatorState` PDA at `[b"operator", authority]` whose address IS the merchant's operator pubkey. Wraps escrow ixs with pre-action conditions + post-action hooks; CPIs into escrow signing as the per-merchant PDA via `invoke_signed`. |
| `spl-token-collector` | The pilot's only `ITokenCollector` impl. SPL Token transfers for both `collect_authorize` (payer ATA → vault) and `collect_refund` (treasury → payer). |
| `static-address-condition` | Generic `ICondition`: outer signer must equal a configured target address. |
| `receiver-condition` | Stateless `ICondition`: outer signer must equal `payment_info.receiver`. |
| `payer-condition` | Stateless `ICondition`: outer signer must equal `payment_info.payer`. |

`reclaim` lives only on the escrow and is called by the payer directly — it intentionally bypasses the operator program because the payer's deadline-based escape hatch must not be defeasible.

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
pnpm fuzz                         # Trident fuzz on splits + slot dispatch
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
programs/payment-operator         # Factory + slot dispatch
programs/spl-token-collector      # ITokenCollector impl for SPL
programs/static-address-condition # ICondition #1
programs/receiver-condition       # ICondition #2
programs/payer-condition          # ICondition #3
tests/                            # Vitest + Codama-generated Kit clients
fuzz/                             # Trident fuzz harnesses
migrations/                       # Deploy scripts (devnet + mainnet-beta)
codama/                           # Codama Kit-client generation
```
