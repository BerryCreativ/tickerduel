#!/usr/bin/env bash
# Deploy Ticker Duel to Solana devnet and initialize the play-token mint.
# Devnet only. The deployer wallet must already hold SOL. The public faucet
# asks for a captcha, so this script does not request an airdrop.
set -euo pipefail
cd "$(dirname "$0")/.."

CLUSTER="${SOLANA_CLUSTER:-https://api.devnet.solana.com}"
solana config set --url "$CLUSTER" >/dev/null
echo "Deployer $(solana address)"
echo "Balance  $(solana balance)"

anchor build
anchor deploy --provider.cluster "$CLUSTER"

(cd client && npm ci && node scripts/initialize.mjs)
echo "Program $(solana-keygen pubkey target/deploy/ticker_duel-keypair.json)"
echo "https://explorer.solana.com/address/$(solana-keygen pubkey target/deploy/ticker_duel-keypair.json)?cluster=devnet"
