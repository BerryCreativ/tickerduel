# Ticker Duel

Sixty-second head-to-head market duels on Solana devnet. Two players lock the same stake, MagicBlock VRF draws the asset and a twist, and the round itself runs on a MagicBlock ephemeral rollup so every long, short, and flat is a fast zero-fee click. Best simulated P&L takes the pot. A season leaderboard stays on Solana.

Built by Berry Creative LLC for MagicBlock Solana Blitz v11. MIT license.

**Devnet only.** The stake is a play token this program mints. It has no real value, cannot be redeemed, and is not a wager. Do not point this at mainnet.

## Program

| | |
| --- | --- |
| Program id | `G238HbjUaDVSTtHumZK4KsK97LgHha3fq1h62mmdzXVz` |
| Cluster | Solana devnet |
| Play mint | `EJyjPouejGTTQB7bKv3cD5TiMAYH5d78TqRagFDKrs5g` |
| Rollup | `https://devnet-as.magicblock.app` (validator `MAS1Dt9qreoRMQ14YQuhg8UTZMMzDdKhmkZMECCzk57`, SDK 0.18 / validator 1.1.1) |
| VRF queue | `Cuj97ggrhhidhbu39TijNVqE74xvKJ69gDervRUXAxGh` |
| Explorer | [devnet account](https://explorer.solana.com/address/G238HbjUaDVSTtHumZK4KsK97LgHha3fq1h62mmdzXVz?cluster=devnet) |

The program is deployed. A full duel (VRF callback, rollup moves against the JUP Pyth feed, commit, payout) is written up in [docs/DEVNET_RUN.md](docs/DEVNET_RUN.md).

How delegation and VRF fit together is in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Prerequisites

- Rust 1.89 (`rust-toolchain.toml` pins it)
- Solana CLI 4.4.2
- Anchor CLI 1.0.2
- Node.js 22

```bash
sh -c "$(curl -sSfL https://release.anza.xyz/v4.4.2/install)"
curl -L -o anchor https://github.com/solana-foundation/anchor/releases/download/v1.0.2/anchor-1.0.2-x86_64-unknown-linux-gnu
chmod +x anchor && sudo mv anchor /usr/local/bin/
```

## Build and test

`./scripts/test.sh` is the only test command. Do not use `anchor test`. Anchor builds before its own test script and does not pass `--arch v0`. LiteSVM 0.10 then rejects an sBPFv3 binary with `InvalidAccountData`.

```bash
./scripts/test.sh
```

The script builds an sBPF v0 binary with the `testing` feature and then runs the tests:

```bash
anchor build --ignore-keys --no-idl -- --features testing --arch v0
cargo test -p ticker-duel --features testing -- --test-threads=1
```

Solana CLI 4.4.2 and Anchor CLI 1.0.2 are the versions this path is written for. Devnet deploys stay on `--arch v3` in `scripts/deploy-devnet.sh`. Do not run `cargo test` by itself: the LiteSVM test reads `target/deploy/ticker_duel.so`, which the script builds first.

The feature adds two instructions used only by LiteSVM. The devnet build does not enable it.

A fresh run looks like:

```text
15 passed (unit) + 1 passed (LiteSVM duel flow) + 0 failed
```

The LiteSVM test creates the play mint, locks equal stakes, opens a round from a fixed seed, goes long, settles against the recorded tape, pays the pot, and checks the leaderboard. It uses the public SPL Token and Associated Token programs saved under `programs/ticker_duel/tests/fixtures/`.

A fresh clone does not have `target/deploy/ticker_duel-keypair.json` (keypairs are gitignored). The first `anchor build` creates one. If Anchor says the keypair does not match the declared id, either keep this id and drop the generated keypair in place of the one that matches `G238…`, or run `anchor keys sync`, rebuild, and update the id in `client/src/chain.ts` and `client/scripts/initialize.mjs`.

## Deploy

Devnet rejects new programs that are not sBPFv3. `scripts/deploy-devnet.sh` builds with `cargo-build-sbf` 4.6 (`--arch v3`, platform-tools v1.58), deploys, and calls `initialize` with testing locked off. The test script builds v0 on purpose. A v0 binary is rejected on devnet.

You need about 5 SOL on the deployer wallet for a fresh deploy. The public RPC faucet is closed; [faucet.solana.com](https://faucet.solana.com) asks for a captcha.

```bash
cargo install cargo-build-sbf --version 4.6.0 --locked
solana config set --url https://api.devnet.solana.com
./scripts/deploy-devnet.sh
```

That creates the DUEL mint (6 decimals, mint authority is the config PDA) and the season leaderboard. The current deployment is already initialized, so a second run of the initializer exits without changing the mint.

## Client

```bash
cd client
npm ci
npm run dev
```

Open the printed local URL.

- **Practice duel** makes two burner keypairs in the browser, asks devnet for SOL, mints play tokens, and plays both seats. If the airdrop is refused, the page links each burner to the faucet. Fund both, then press Check balances.
- **Use my wallet** is the same program through Solana wallet-adapter, on devnet. One wallet is one seat. Share the duel code so the other seat can join.

GitHub Pages build:

```bash
cd client
GITHUB_PAGES=true npm run build
```

The workflow `.github/workflows/pages.yml` publishes that build on pushes to `main` that touch `client/` or the workflow. The site is [https://berrycreativ.github.io/tickerduel/](https://berrycreativ.github.io/tickerduel/).

## Round rules

Stake in the client is 10 DUEL. The faucet gives 100 DUEL at a time, up to 1,000 per player.

VRF picks one of SOL, BTC, ETH, JUP, and one twist:

- Clean tape: 60 seconds, higher P&L wins
- 2× round: scores are doubled
- Reverse round: lower P&L wins
- Sudden death: 30 seconds

On the rollup, a fresh MagicBlock Pyth Lazer print is the price. If that print is missing or older than 30 seconds, the round locks to the recorded tape that was written into the duel when randomness landed. The page says which one you are on.

## Known limits

- The program and one completed duel are on devnet. Practice mode still needs devnet SOL for its burner wallets. The RPC faucet is often closed, so those wallets may need [faucet.solana.com](https://faucet.solana.com).
- Devnet airdrops are often rate limited. Burner wallets then need the faucet by hand.
- `devnet-us` is validator 2.0. This build uses the Asia 1.1.1 validator and `ephemeral-rollups-sdk` 0.18, which is the line that matches those public rollups.
- `claim` pays the pot and posts the season board after the account is back on Solana. Settle does not schedule a leaderboard write while the delegation program still owns the duel.
- Duels created before v0.1.1 are shorter than the current account. The finished tables from the earlier runs do not need another instruction. New tables use the larger account.
- A revealed round that was delegated but never armed can be brought home with `recall`, then refunded with `cancel` once the ready timer has passed. The timer starts when the round is revealed, not when the table was created. `recall` clears the handoff flag before the account comes home.
- The mint has no token metadata. Wallets show the mint address.
- Cancelling: the creator can refund a duel that nobody joined. After the second player joins, a refund is available 3 minutes after that join if the draw is never requested, 3 minutes after the draw is requested if randomness never arrives, or 10 minutes after the round is revealed if it is never armed. `arm` requires the handoff flag `delegate` sets, and `recall` clears it, so a round cannot go live on the base layer and trap the stake.
- Commit back to Solana is not instant. The client waits for the settled account before it claims.

## Layout

```text
programs/ticker_duel   Anchor program
client                 Static web client
docs/ARCHITECTURE.md   Delegation, VRF, and prices
scripts/test.sh        The only test command
scripts/deploy-devnet.sh
```
