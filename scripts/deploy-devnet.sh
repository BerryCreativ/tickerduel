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

# Devnet only accepts new deployments built for sBPFv3 (SIMD-0500).
# cargo-build-sbf 4.6+ with platform-tools v1.58 emits that format.
ver="$(cargo-build-sbf --version 2>/dev/null | awk '{print $2}' | head -1)"
major="${ver%%.*}"
minor="$(echo "$ver" | cut -d. -f2)"
if [ -z "${major}" ] || [ "${major}" -lt 4 ] || { [ "${major}" -eq 4 ] && [ "${minor}" -lt 6 ]; }; then
  echo "Need cargo-build-sbf 4.6 or newer on PATH (platform-tools v1.58, --arch v3). Found: ${ver:-none}" >&2
  exit 1
fi
cargo-build-sbf --arch v3 --manifest-path Cargo.toml --sbf-out-dir target/deploy
solana program deploy target/deploy/ticker_duel.so \
  --program-id target/deploy/ticker_duel-keypair.json \
  --url "$CLUSTER"

(cd client && npm ci && node scripts/initialize.mjs)
echo "Program $(solana-keygen pubkey target/deploy/ticker_duel-keypair.json)"
echo "https://explorer.solana.com/address/$(solana-keygen pubkey target/deploy/ticker_duel-keypair.json)?cluster=devnet"
