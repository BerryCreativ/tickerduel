#!/usr/bin/env bash
# Local tests load an sBPF v0 binary. LiteSVM 0.10 rejects sBPFv3, and
# Anchor 1.0.2 with platform-tools v1.52 cannot build v3. Devnet deploys
# stay on --arch v3 in scripts/deploy-devnet.sh.
set -euo pipefail
cd "$(dirname "$0")/.."

anchor build --ignore-keys --no-idl -- --features testing --arch v0
cargo test -p ticker-duel --features testing -- --test-threads=1
