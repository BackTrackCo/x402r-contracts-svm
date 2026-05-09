/**
 * Deploy + initialize the protocol-fee config in one shot.
 *
 * Usage:
 *   pnpm tsx migrations/deploy.ts <devnet|mainnet-beta> <protocolFeeBps> <protocolFeeReceiver>
 *
 * Run AFTER `anchor deploy --provider.cluster <cluster>`. This script only
 * invokes the `initialize_protocol_fee_config` instruction — `anchor deploy`
 * is what actually loads the .so onto the cluster.
 *
 * The config is **immutable** once initialized; do not run twice on the same
 * deployment.
 */
import {
  createSolanaRpc,
  createSolanaRpcSubscriptions,
  devnet,
  mainnet,
  pipe,
  appendTransactionMessageInstructions,
  createTransactionMessage,
  generateKeyPairSigner,
  sendAndConfirmTransactionFactory,
  setTransactionMessageFeePayerSigner,
  setTransactionMessageLifetimeUsingBlockhash,
  signTransactionMessageWithSigners,
  type Address,
  address,
} from "@solana/kit";

async function main() {
  const [, , clusterArg, bpsArg, receiverArg] = process.argv;
  if (!clusterArg || !bpsArg || !receiverArg) {
    console.error(
      "Usage: pnpm tsx migrations/deploy.ts <devnet|mainnet-beta> <protocolFeeBps> <protocolFeeReceiver>",
    );
    process.exit(1);
  }
  const protocolFeeBps = Number(bpsArg);
  if (!Number.isInteger(protocolFeeBps) || protocolFeeBps < 0 || protocolFeeBps > 10_000) {
    throw new Error("protocolFeeBps must be 0..10000");
  }
  const protocolFeeReceiver = address(receiverArg) as Address;

  const cluster = clusterArg === "devnet" ? "devnet" : "mainnet-beta";
  const rpcUrl =
    cluster === "devnet"
      ? "https://api.devnet.solana.com"
      : "https://api.mainnet-beta.solana.com";
  const wsUrl =
    cluster === "devnet"
      ? "wss://api.devnet.solana.com"
      : "wss://api.mainnet-beta.solana.com";

  const rpc = createSolanaRpc(cluster === "devnet" ? devnet(rpcUrl) : mainnet(rpcUrl));
  const rpcSubs = createSolanaRpcSubscriptions(wsUrl);

  // TODO: replace with the Codama-generated initialize_protocol_fee_config
  // ix builder once the client lives at `../codama/generated/auth_capture_escrow/`.
  console.log(
    `[deploy] cluster=${cluster} protocolFeeBps=${protocolFeeBps} protocolFeeReceiver=${protocolFeeReceiver}`,
  );
  console.log(
    "[deploy] TODO: invoke auth_capture_escrow.initialize_protocol_fee_config via Codama client",
  );

  // Suppress unused-vars warnings until the Codama wiring lands.
  void rpc;
  void rpcSubs;
  void sendAndConfirmTransactionFactory;
  void pipe;
  void appendTransactionMessageInstructions;
  void createTransactionMessage;
  void generateKeyPairSigner;
  void setTransactionMessageFeePayerSigner;
  void setTransactionMessageLifetimeUsingBlockhash;
  void signTransactionMessageWithSigners;
}

main().catch(err => {
  console.error(err);
  process.exit(1);
});
