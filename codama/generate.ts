/**
 * Generate Solana Kit clients for the escrow, collector, payment-operator,
 * and the three built-in condition programs from their Anchor IDLs.
 *
 * Run after `anchor build`. Outputs land in
 * `x402r-contracts-svm/codama/generated/<program>/` AND
 * `x402r-scheme/packages/svm/src/codama-generated/<program>/` so both the
 * test suite and the SDK consume the same Kit client.
 */
import { rootNodeFromAnchor } from "@codama/nodes-from-anchor";
import { renderJavaScriptVisitor } from "@codama/renderers-js";
import { createFromRoot } from "codama";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const PROGRAMS = [
  "auth_capture_escrow",
  "payment_operator",
  "spl_token_collector",
  "static_address_condition",
  "receiver_condition",
  "payer_condition",
];

const ROOT = join(import.meta.dirname, "..");

for (const program of PROGRAMS) {
  const idlPath = join(ROOT, "target", "idl", `${program}.json`);
  let idl;
  try {
    idl = JSON.parse(readFileSync(idlPath, "utf8"));
  } catch (err) {
    console.error(
      `[codama] could not read IDL ${idlPath}. Run \`anchor build\` first.`,
      err,
    );
    process.exit(1);
  }
  const codama = createFromRoot(rootNodeFromAnchor(idl));

  // Local copy for in-repo tests.
  codama.accept(
    renderJavaScriptVisitor(join(ROOT, "codama", "generated", program), {
      formatCode: true,
    }),
  );

  // SDK copy so `@x402r/svm` ships without re-deriving.
  const sdkOut = join(
    ROOT,
    "..",
    "x402r-scheme",
    "packages",
    "svm",
    "src",
    "codama-generated",
    program,
  );
  codama.accept(renderJavaScriptVisitor(sdkOut, { formatCode: true }));

  console.log(`[codama] generated ${program} -> ${sdkOut}`);
}
