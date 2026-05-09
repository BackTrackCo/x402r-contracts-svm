/**
 * Integration tests for `auth-capture-escrow`. Runs against the local
 * validator started by `anchor test`.
 *
 * IMPORTANT: tests consume the **Codama-generated Kit client**. Generate it
 * with `pnpm codama:generate` after `anchor build` so the IDL is up to date.
 * Replace the `// @ts-expect-error` stubs below with the real generated
 * imports once the client lives at `../codama/generated/`.
 */
import { describe, it, expect, beforeAll } from "vitest";
import { setupEnv, type TestEnv } from "./utils/setup";

describe("auth-capture-escrow", () => {
  let env: TestEnv;

  beforeAll(async () => {
    env = await setupEnv();
  });

  // ---------------------------------------------------------------- happy paths

  it("authorize -> capture -> refund", async () => {
    // 1. authorize amount = 1_000_000 (1 USDC)
    // 2. capture amount = 1_000_000 with splits [{receiver: 990_000}, {protocolFee: 1_000}, {operatorFee: 9_000}]
    //    given protocolFeeBps=10, minFeeBps=0, maxFeeBps=100, operator picks 90 bps
    // 3. assert receiver_ata, protocol_fee_receiver_ata, operator_fee_receiver_ata balances
    // 4. refund 200_000
    // 5. assert payer_ata up by 200_000, operator_ata down by 200_000
    expect(env.payer).toBeDefined();
    expect.fail("TODO: wire Codama client and finish implementation");
  });

  it("authorize -> void", async () => {
    expect.fail("TODO");
  });

  it("charge (single-shot) -> refund", async () => {
    expect.fail("TODO");
  });

  // ---------------------------------------------------------------- splits failures

  it("rejects splits that don't sum to amount", async () => {
    expect.fail("TODO");
  });

  it("rejects missing protocol fee entry when protocolFeeBps > 0", async () => {
    expect.fail("TODO");
  });

  it("rejects wrong protocol fee amount", async () => {
    expect.fail("TODO");
  });

  it("rejects operator fee above maxFeeBps", async () => {
    expect.fail("TODO");
  });

  it("rejects operator fee below minFeeBps when minFeeBps > 0", async () => {
    expect.fail("TODO");
  });

  it("rejects splits with disallowed recipient", async () => {
    expect.fail("TODO");
  });

  // ---------------------------------------------------------------- timing failures

  it("rejects authorize after preApprovalExpiry", async () => {
    expect.fail("TODO");
  });

  it("rejects double-authorize", async () => {
    expect.fail("TODO");
  });

  it("rejects capture after authorizationExpiry", async () => {
    expect.fail("TODO");
  });

  it("rejects refund after refundExpiry", async () => {
    expect.fail("TODO");
  });

  it("rejects reclaim before authorizationExpiry", async () => {
    expect.fail("TODO");
  });

  it("allows reclaim after authorizationExpiry", async () => {
    expect.fail("TODO");
  });

  // ---------------------------------------------------------------- auth failures

  it("rejects capture from non-operator signer", async () => {
    expect.fail("TODO");
  });

  it("rejects authorize when payer != payment_info.payer", async () => {
    expect.fail("TODO");
  });
});

describe("auth-capture-escrow / slot dispatch", () => {
  it("static-address-condition allows operator-signed capture", async () => {
    expect.fail("TODO: condition slot wired with target=operator");
  });

  it("static-address-condition rejects capture when target != outer signer", async () => {
    expect.fail("TODO");
  });

  it("receiver-condition only passes for charge (payer == receiver edge case)", async () => {
    expect.fail("TODO");
  });

  it("payer-condition gates payer-self-service refund flow", async () => {
    expect.fail("TODO");
  });

  it("multi-slot dispatch: [conditions=[static, receiver], hooks=[]]", async () => {
    expect.fail("TODO");
  });

  it("slot mismatch: paymentInfo's condition_programs differs from accounts -> rejected", async () => {
    expect.fail("TODO");
  });
});
