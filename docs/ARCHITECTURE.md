# Architecture

Ticker Duel is a two-player, 60-second market game. The stake lives on Solana devnet. The frantic part of the round runs on a MagicBlock ephemeral rollup. MagicBlock VRF decides what the round is about, so neither player can choose the asset or the twist.

Play tokens are an SPL mint this program creates. They have no real value.

## Who does what

| Step | Where it runs | Why |
| --- | --- | --- |
| `initialize`, `faucet` | Solana devnet | Creates the mint (authority is the config PDA) and drips play tokens, capped per player. |
| `create_duel`, `join_duel` | Solana devnet | Each player transfers the same stake into a token account owned by the duel PDA. |
| `request_randomness` | Solana devnet | CPI into MagicBlock VRF (`Vrf1RNUjXmQGjmQrQLvJHs9SNkvDJEsRVFPkfSQUwGz`) using the base-layer queue `Cuj97ggrhhidhbu39TijNVqE74xvKJ69gDervRUXAxGh`. |
| `consume_randomness` | Solana devnet | VRF callback. Only this program's scoped VRF identity can sign it. Writes the asset, the twist, and a 13-point recorded price tape into the duel. |
| `delegate` | Solana devnet | Transfers ownership of the duel PDA to the delegation program and pins the Asia devnet validator (`MAS1Dt9qreoRMQ14YQuhg8UTZMMzDdKhmkZMECCzk57`), which runs validator 1.1.1. That matches `ephemeral-rollups-sdk` 0.18. |
| `arm`, `make_move` | Ephemeral rollup `https://devnet-as.magicblock.app` | Zero-fee clicks. The clock starts at `arm`. Each move marks the open position to the current price, then stores long, short, or flat. |
| `settle` | Ephemeral rollup | Final mark, then `MagicIntentBundleBuilder.commit_and_undelegate`. It does not write the duel from a base-layer action, because the delegation program still owns it until undelegation finishes. |
| `recall` | Ephemeral rollup | Clears the handoff flag, then commit and undelegate a round that is still `Ready`, so the stake can be refunded on Solana and `arm` cannot start it on the base layer. |
| `claim` | Solana devnet | After this program owns the account again, pays the pot and posts the leaderboard. |
| `cancel` | Solana devnet | Refunds a duel that never went live. Timers start at the draw request or the reveal, not at table creation. |

VRF runs before delegation on purpose. The callback has to write the duel while this program still owns it. After that, the rollup is the right place for a burst of moves. The public Asia validator is used because `devnet-us` runs validator 2.0, and SDK 0.20 (the 2.0 line) is a different program stack. SDK 0.18 reads commit logs from the 1.1.1 validators.

## Randomness

`request_randomness` builds the instruction with `create_request_randomness_ix_const` and the compile-time identity from `program_identity_pubkey(&crate::ID)`. The callback account list is just the duel. The `#[vrf_callback]` macro adds the scoped identity signer and checks it.

The 32-byte output picks:

- asset: SOL, BTC, ETH, or JUP
- twist: clean 60 seconds, double score, reverse (lower P&L wins), or sudden death (30 seconds)

The same bytes also seed the recorded tape, a deterministic walk stored on the duel. Neither player can choose it, and both can see it once the callback lands.

## Prices

MagicBlock publishes Pyth Lazer prices inside the rollup, owned by `PriCems5tHihc6UDXDjzjeawomAwBduWMGAi8ZUjppd`. The feeds used here were read live from `devnet-as`:

| Asset | Lazer id | Account |
| --- | --- | --- |
| SOL/USD | 6 | `ENYwebBThHzmzwPLAQvCucUTsjyfBSZdD9ViXksS4jPu` |
| BTC/USD | 1 | `71wtTRDY8Gxgw56bXFt2oc6qeAbTxzStdNiC425Z51sr` |
| ETH/USD | 2 | `5vaYr1hpv8yrSpu8w3K95x22byYxUJCCNCSYJtqVWPvG` |
| JUP/USD | 92 | `G2kZYbT2e2qig54RH8FY6G5ihq1QsxTZsNVuAZMV7AW2` |

The raw i64 price sits at byte 73 and the publish time at byte 93. The account's own exponent field is not the scale; these four feeds use exponent -8. A feed is accepted only when the oracle program owns it, the address matches the drawn asset, the price is positive, and the publish time is within 30 seconds (15 seconds of future skew is allowed).

`arm` locks the source for the whole round:

- fresh feed: later moves and the settle read that feed, and a stale read falls back to the last good print (not the tape, which uses a different scale)
- missing or stale feed: the round uses the recorded tape

The base-layer copies of these feeds are not updated. That is why moves are sent to the rollup endpoint, not to `api.devnet.solana.com`.

## Settlement and the leaderboard

P&L is an integer. While a seat is long, it gains the price change. While short, it gains the opposite. Flat earns nothing. A double twist multiplies both scores by two after the last mark. A reverse twist gives the pot to the lower score. Equal scores refund both stakes.

`settle` writes that result, exits the account so the commit sees the new bytes, and schedules commit-and-undelegate only. A post-commit action that writes the duel fails, because the delegation program still owns the account until undelegation finishes (`ExternalAccountDataModified`). `claim` pays the pot and posts the score once this program owns the account again. The duel PDA signs the transfer. The winner receives both stakes. A tie sends each stake home.

The leaderboard is one account with eight seats, ordered by wins and then by net score.

## What the local tests cover

`./scripts/test.sh` is the test command. It builds an sBPF v0 binary with `--features testing` and runs `cargo test`. `anchor test` is not supported. That feature adds `testing_open_round`, `testing_recall`, and `testing_settle`, which apply the same scoring and handoff code without the VRF oracle or the delegation program. The devnet build does not pass `--features testing`, so those instructions are absent from the deployed binary. The LiteSVM test still uses the real SPL token program and checks the stake, the tape P&L, the payout, the leaderboard, that `claim` rejects a mint other than the play mint, and that `arm` fails after the handoff flag is cleared. The test sets that flag because LiteSVM does not load the delegation program.

## Limits

- New devnet deploys must be sBPFv3. `cargo-build-sbf` 4.6 with `--arch v3` is what `scripts/deploy-devnet.sh` uses. A v0 binary from Solana CLI 3.1.9 is rejected.
- The rollup clock and the Pyth publish time are both unix time, but a slow commit can land a second or two after the UI hits zero. A live JUP round on 16 December 2026 did lock the Pyth feed and commit back. See `docs/DEVNET_RUN.md`.
- A round that is armed and then abandoned can be settled by either player after the clock. A round that never goes live can be cancelled: immediately if nobody has joined, 3 minutes after the second player joins if the draw is never requested, 3 minutes after the draw is requested if randomness never arrives, and 10 minutes after the reveal if it is never armed. `recall` clears the handoff flag, so `arm` cannot start that round on the base layer.
- Token accounts have no Metaplex metadata. Wallets show the mint address.
- Ephemeral transactions are free in the current public release. Delegation still needs a small SOL deposit, taken as session and commit fees when the account undelegates.
