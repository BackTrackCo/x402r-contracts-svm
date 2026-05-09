/**
 * After `anchor deploy --provider.cluster <cluster>`, write the resulting
 * program IDs into:
 *   - Anchor.toml `[programs.<cluster>]`
 *   - x402r-scheme/packages/svm/src/authCapture/shared/constants.ts
 *
 * Solana program IDs are keypair-derived per cluster; cross-cluster
 * determinism is not pursued for the pilot (Phase A open question 2).
 */
import { execSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const PROGRAMS = [
  { name: "auth_capture_escrow", keypairPath: "target/deploy/auth_capture_escrow-keypair.json" },
  { name: "payment_operator", keypairPath: "target/deploy/payment_operator-keypair.json" },
  { name: "spl_token_collector", keypairPath: "target/deploy/spl_token_collector-keypair.json" },
  {
    name: "static_address_condition",
    keypairPath: "target/deploy/static_address_condition-keypair.json",
  },
  {
    name: "receiver_condition",
    keypairPath: "target/deploy/receiver_condition-keypair.json",
  },
  {
    name: "payer_condition",
    keypairPath: "target/deploy/payer_condition-keypair.json",
  },
];

function programId(keypairPath: string): string {
  return execSync(`solana-keygen pubkey ${keypairPath}`, {
    cwd: join(import.meta.dirname, ".."),
  })
    .toString()
    .trim();
}

const cluster = process.argv[2];
if (cluster !== "devnet" && cluster !== "mainnet-beta") {
  console.error("Usage: pnpm tsx migrations/pin-program-ids.ts <devnet|mainnet-beta>");
  process.exit(1);
}

const ids = PROGRAMS.map(p => ({ name: p.name, id: programId(p.keypairPath) }));
console.log(`[pin] cluster=${cluster}`);
ids.forEach(p => console.log(`  ${p.name}: ${p.id}`));

// Write into Anchor.toml.
const anchorTomlPath = join(import.meta.dirname, "..", "Anchor.toml");
let anchor = readFileSync(anchorTomlPath, "utf8");
const tomlSection = cluster === "devnet" ? "[programs.devnet]" : "[programs.mainnet]";
const sectionLines = ids.map(p => `${p.name} = "${p.id}"`).join("\n");
const sectionRegex = new RegExp(`(${tomlSection.replace(/[.[\]]/g, "\\$&")}\\n)([\\s\\S]*?)(?=\\n\\[)`, "m");
if (sectionRegex.test(anchor)) {
  anchor = anchor.replace(sectionRegex, `$1${sectionLines}\n`);
} else {
  anchor += `\n${tomlSection}\n${sectionLines}\n`;
}
writeFileSync(anchorTomlPath, anchor);
console.log(`[pin] wrote ${tomlSection} -> Anchor.toml`);

// Surface the addresses so a human can paste them into the SDK constants
// file. Automating the constants edit is more brittle than helpful.
console.log("\n[pin] paste the following into");
console.log(
  "      x402r-scheme/packages/svm/src/authCapture/shared/constants.ts",
);
console.log(`\n  ${cluster.toUpperCase().replace("-", "_")}: {`);
ids.forEach(p =>
  console.log(`    ${camel(p.name)}: '${p.id}' as Address,`),
);
console.log("  },");

function camel(s: string): string {
  return s.replace(/_(.)/g, (_, c) => c.toUpperCase());
}
