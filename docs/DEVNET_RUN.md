# Devnet run

Deployed 16 December 2026. Devnet only. The stake is the play mint, not real value.

Devnet now refuses new programs built for sBPF v0, v1, or v2 (SIMD-0500, active on devnet since 2 December 2026). The binary on chain was built with `cargo-build-sbf` 4.6.0 and platform-tools v1.58 as sBPFv3 (`e_flags` 0x3). `scripts/deploy-devnet.sh` does that build.

## Program

| | |
| --- | --- |
| Program | `G238HbjUaDVSTtHumZK4KsK97LgHha3fq1h62mmdzXVz` |
| Program data | `ETGk35NNfber4q1dXpdoTRpyCVPRFfPdHocEfpksrwEJ` |
| Upgrade authority | `H4gv2dZ4N8vP6bxrEvY9myK76TZ6wpznxaFeN5drYpFp` |
| Play mint | `EJyjPouejGTTQB7bKv3cD5TiMAYH5d78TqRagFDKrs5g` |
| Explorer | https://explorer.solana.com/address/G238HbjUaDVSTtHumZK4KsK97LgHha3fq1h62mmdzXVz?cluster=devnet |

Deploy transaction: `58LFUZmoQwjTB2G3cBf6rSTMPVTmEuPFeq6cCBn158ZhqK7rdbdyW2unYomwa5GrnAJEQZRorA7eJ1fs58htZG9f`

Initialize (mint and leaderboard, testing locked off): `2S4cmb8MKpi1S9y84XgF8uWMrAdadLStYE5wbKLAUb6SaU7Xm3MP3UXHidxinDzqF9rf7aB6z6Qhmt499BdnWpAF`

## One full duel

Duel account `YLkumNv7GyvWkr58HaM63VYpcbdimLDZC9Nt9HcXEUW`, nonce `1797438074415`.

| Seat | Wallet |
| --- | --- |
| A | `AAaVZQ8yDGPPy4Y9NuYMfo1svwcYHbe3NzQWauDU95M2` |
| B | `EhS4c9skvHGCz52jhbm5VVJw8aFNXKVy7YQZjTLQgJ3v` |

VRF drew JUP (asset 3) and a 2× round (twist 1, 60 seconds). `arm` locked the MagicBlock Pyth Lazer JUP/USD feed (`price_source` 1). Seat A went long, flat, then long. Seat B went short. After the commit, A's score was 46992 and B's was -54014, so A took the pot. The vault is empty. A holds 110 DUEL and B holds 90 DUEL (each started from a 100 DUEL faucet drip and staked 10). The season board's first row is A, with 1 win.

| Step | Signature |
| --- | --- |
| Fund seat A (devnet SOL for fees) | `58TmtcKPna1TKAs7tRkiX9AWJKfxnvdt6S4nWESma1yofG5snoj8eURFJfCWrdAnp7QoTFaMZn7YHi7jB9fxRADT` |
| Fund seat B | `2gJK8t76R7U7tGVFfRM7SstUB1G6WDWGtYaiPgnJYfAFYtwhstswTRqRASGX87oUpRZM9fN8pfVQEni9t5gsGcjy` |
| Faucet A | `aGGyQjWfXy3DvLmLyyG1S16EfxfAhtiWdRkcE859HFY7VyL2eQ2NU6YLGtooFQTh6gMq8UjFNy5bHDpt4oMMPCQ` |
| Faucet B | `CRduTPqX6PeZXnqbKdHPq62M2WiUha52N4gCMh38RRAMdsAzwoMBKmfzWcbf6xpzQWZP8qyYiuqYdoCZTrNSsRu` |
| Create duel | `4kHb2xNdYxDuKHqWBDnGkEUeUGj9z45udbSKxoas7F8VnMtFg5n7pjYxmgAvLwpvQfMBWiriL84fjoSP97qQVpmb` |
| Join duel | `2DugctJvG6rK8MzVLRDNxMcML1RySpWU9Dt9uzMbYC77UrA5hUdpukZT6MaWWcq6XtsBViQtWo1fNHPz4LtVgntr` |
| Request randomness | `2BMTr2sk4CaShzWSdmEs2peAe59voJwvjBo5tWp6Ara3mcw7cPxj4EusF2BVHwDgkbrV4iGYoh598q6eApBSGRQD` |
| VRF callback (`client_seed=7 asset=3 twist=1 duration=60`) | `5n32hjLc3Qidmed5jimB6aLy26XPuQgGZnJLYQusWUNGF2fz7CioEK86PgU2V3Fqr2LbSdvt9DvDULpTSbxpg6qH` |
| Delegate to Asia ephemeral rollup | `2DXxNy9tPwVpdxyRjqEHFWKYNi17iwMQzd6m4waPC1dnXSoNxVPh1uawjeCA1GB2pGrV1D7axNM85whQjTeRAssi` |
| Arm on the rollup | `5AJA6yABhhU9ZDm79qbjkjpHVgcGkLnKW1owbtksAY35JG956Q8nX8kwgnf2bpSvLwCr75oph6uEoG8o3ndv9GWH` |
| Move A long | `2MkhMgs5UwTynhxPEANhaAxh1jRKu3LurFeBkS6mf8DpTGwRFLHnKH5x2VHCscnCqbYFWNYqsMGGoxAeeCNv9awx` |
| Move B short | `PskmEzkbdHpLpoR4WXQChcziHy4zvzDDAcFnymPNp6xxQNtnB58HsyBABinEGSxb98KUgdSyr1bHtyeFgh6wpgL` |
| Move A flat | `67hetFfsBht2Lqix8FWUFAZzrBAcgQD5CPVvt9XyzzPRQGvnkBS6UFoFqfK7myZEMZL2QokifCknvSu7TDRT2WKK` |
| Move A long again | `5c4oRp1jSrDBYk9aEiYvpHkWQ7L821BYQ2bH91iG7LyG7VCQa14yPeFAVpaU3R5mGjHmTVo3iTckQm1QCSR7EyTR` |
| Settle (commit and undelegate) | `2C8rWtvrx5y1NweBoaoyzXkbEVgaQUT9JJFifEKY3NmGUQnz7TDM7ZrcAU1TaBN8VnLgEx7XE8sWw4a2pDynV8iM` |
| Leaderboard action on Solana | `25xg4WGagW6xetg8e8chLgS3fevSuDKA3rCX4ZRRkJBmyEacSJ1wEzRu8LTTUpSAzwpdM3MwsAbvT83thS6W8Vfr` |
| Undelegate callback | `ykn8YohvkWYna4zBAAmnLkZ7MRrNJnHPsnwat1gCzjS4NZEgGiHMjopBe3WYq2puNZEiafgczsBLUaFFkFFjao8` |
| Claim | `2AGvhNcmGg1DaRmEdGnrdFx87YvG7jnVNPkBFAzLTbTeZQzhNhefsJfym28kwrQ5GptZq2J1EK6qDajA5eQoUhMc` |

Base-layer signatures: https://explorer.solana.com/tx/SIGNATURE?cluster=devnet

Rollup signatures (arm, moves, settle) are on `https://devnet-as.magicblock.app`, not the Solana explorer.
