#!/usr/bin/env bash
# Local tests load an sBPF v0 binary. LiteSVM 0.10 rejects sBPFv3.
# This is the only supported test path. `anchor test` is not: Anchor's
# own build does not pass --arch v0. Devnet deploys stay on --arch v3.
set -euo pipefail
cd "$(dirname "$0")/.."

anchor build --ignore-keys --no-idl -- --features testing --arch v0
cargo test -p ticker-duel --features testing -- --test-threads=1
