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
| Undelegate callback | `ykn8YohvkWYna4zBAAmnLkZ7MRrNJnHPsnwat1gCzjS4NZEgGiHMjopBe3WYq2puNZEiafgczsBLUaFFkFFjao8` |
| Claim (pays the pot and posts the board) | `2AGvhNcmGg1DaRmEdGnrdFx87YvG7jnVNPkBFAzLTbTeZQzhNhefsJfym28kwrQ5GptZq2J1EK6qDajA5eQoUhMc` |

The season board was posted by `claim`, not by a settle action. The delegation program submitted `25xg4WGagW6xetg8e8chLgS3fevSuDKA3rCX4ZRRkJBmyEacSJ1wEzRu8LTTUpSAzwpdM3MwsAbvT83thS6W8Vfr` as a post-commit leaderboard write. It failed: `instruction modified data of an account it does not own` (the duel was still owned by the delegation program). That action is gone in the v0.1.0 program.

Two VRF program transactions on this duel failed with `custom program error: 0x1` on `Vrf1RNUjXmQGjmQrQLvJHs9SNkvDJEsRVFPkfSQUwGz` before the callback above succeeded:

- `2DSPEg8Tjn2k7rc7nmqvwwR53MKd7VybucMnG6QU7XZXdWHrJeXQd3f7Q1WsaboQ4Dg7rJayzxfixaUgqN3tK1Gb`
- `229UKVS34WHpFnMwNjF9C8S92rDmFgg3iBvHriC1NNiBSBcKbeLGE9geqMEVU8okkz2qny3TZD3aKSh8DckaXnwS`

Base-layer signatures: https://explorer.solana.com/tx/SIGNATURE?cluster=devnet

Rollup signatures (arm, moves, settle) are on `https://devnet-as.magicblock.app`, not the Solana explorer.

## v0.1.0 upgrade

Upgraded in place on 16 December 2026 with the same authority. The new binary is sBPFv3 (`e_flags` 0x3), 517184 bytes. `solana program dump` matches the local `target/deploy/ticker_duel.so` byte for byte (`sha256` `2c11da7e14c9ef2d89c5aee3601d7498d3ebbf8795cd87b06ae027951327aa02`).

Upgrade: `5vPAaqWJH3fLovq6NrsG3zt9o3KQR6iWZCba3XL42zkCWBrRofgDTxMw6SvKNY17GeYcsvTVzMgFacnZBPV2EQtX`

`settle` no longer schedules a leaderboard write. `claim` posts the board. `arm` requires the handoff flag `delegate` writes. `recall` commits and undelegates a round that is still Ready, and `cancel` can refund it after the ready timer (10 minutes from the reveal).

### Scoring duel

Duel `7RWVcuCUZavBbLhibshpkkCesNv846KeFWt16Bc5e7To`, nonce `1797440865625`.

| Seat | Wallet |
| --- | --- |
| A | `2FRamHwobXyNKFRk35XcMRHHKN4FzVKv8kmUbGwPK9WN` |
| B | `E8EBK4gJeR3KcivMxci72YZQEX19tbAaScEBe2nzFy7y` |

VRF drew BTC (asset 1) and sudden death (twist 3, 30 seconds). `arm` used the BTC/USD feed and locked Pyth (`price_source` 1). A went long, B went short. A's score was 5339268883 and B's was -5016056720, so A took the pot. Last print 4288963942500 (about 42889.64 USD at exponent -8).

| Step | Signature |
| --- | --- |
| Fund seat A | `2hFUkEwkPrX7z4WdfSY8XVNZrwM9kmitEGdK1S1p36onq2FoMhSB286BExMLVtwSjRCzV6rPyapWUAnL3pDNQDd1` |
| Fund seat B | `3NwsHSEbCLRcWbLB3MvF1WHhubCmyXA2un32TRwvxXyo7tj2iKWKvV7zsj1rxVUF5GEfbLLLtMPrGLsKoKDUGFPB` |
| Faucet A | `vyTAjFEdpooJ6rZCGCQ4fBJ8B8HG4DNQjYoyPPsUZoHiXjUiwQevAkkkXnZyoDTf3hWFEss8xP79v6YAgnSbyuS` |
| Faucet B | `3hQfTXANX51UAaZsiGcTFKprysqusVyjJRP9UfzF1JvStYYoStvdiQhYNb7kCAwGvuUzgyQZbaiZZnsbw96moEKF` |
| Create | `385dsHrNa42LioQcrvxeYbQt1czRnM5JVaPuTVhTh4CQJwwucRAeWobwCAsUzVizqkhLaYDhn8e5ofsy38NUpQpz` |
| Join | `2rFWVSBHSZMifoxJFb5i9JGTP9fjoK4z2nu3YQJa2Trp9JmNKMoDmjAAFq4xyXxBz52Gs7SDNVngyQd5yQAmjQQ` |
| Request randomness | `2xn3AzkQ6wNsRXUFAN6oDmQr38SmcY1zv2RWgqAvLQRdzNzr8Tte6kmgzUxkSuYMb61bH7qACQz2i5RGppVHjqqX` |
| VRF callback (`client_seed=9 asset=1 twist=3 duration=30`) | `ppa6eUnMGcjnnPRpPsUtydAhxu2e5CQjfQB5QTZisgjjqqKM8uxTJcsU1Jr646ZVyhRqyt3fWEJUoLGwYkkMBYh` |
| Delegate | `2uNGR2Ad68UpEhhyPjcjeKaJMiiKm2mgr8RDJjmZPyqvWdmpabVNwp9wZaAjZfisWgRd1XGeWoVJRiPKTMMGgx4J` |
| Arm on the rollup | `3qq3vQvjgyUcQ7uGPsxo5WPwKTHw5CGfJQjc68ECq2Mg67ZNEv414Eu5D5bNdRsgmvwFajbMpxGwsyBAcAFCzVt` |
| Move A long | `39jhrJqD3mAK9eJS5hghaLhQ6ERCJZYBXdk7oM4wfTnpUgkgov6YyxaPZ6HFH4fPHvDjZMVt6esYgjvNM7inSfDT` |
| Move B short | `5gqheLkfbGGNE76DbVrA4Vjv5z1FDQ3xBhFj54ucJTPXV36yFRGdw9qkZjXL6shTXjRAdGg93ySFbTo7fbDMk6Qj` |
| Settle | `Ld4eNM6DwVMGPdAQdMKhzuRuQW6RRgj9D49AFwEvMnyyoJrDBXS6FjtGmTSFNKwsnKk769XHWxqV8pvPX7YUXiY` |
| Undelegate callback | `3zUNP9Vampp2gcvM8HVFVciUePxV1EAxGx6HthMA6tFEuTEyBtfuw2WPfVhP6fcLR1MRXhNUcdKf1NERfbx213fp` |
| Claim | `64tEmFa8fpNQcdYJqwmCwJWNa2j2KaMTvkBUAKvfL6DTvTZphN68wfLAcCTgznH7iUo2ubQVLqwxpzrvuTkowy7P` |

Two VRF transactions on this duel failed with `custom program error: 0x1` before the callback succeeded:

- `24hHK4jcKTYb7odAQf3r8gR1y3Ca62psLifnXTBcSvUYWDh8gzCV3Wd4aJBjEfc3Z6gesj3mHsiEcySJqu4QGHrD`
- `Hw2ybhh9eUQeFJXxkzJ9njWvisp51EHzKCKwnip2pdgLXooR2MYArDNL6SXyn8cYoVTnny9GdaeEf1eXftdTK95`

### Refunds

Unjoined table `9XYxKZWdFAbeVZwcEwLStKkszkmDnpdmNFktJssn6Cb4`, nonce `1797440865626`. Create `5zELib4SUsoZhXNY9fWvcffva3uA965XwD2paokARdS5igS9pfyMYiPwo3mkGDyrTz4khfnod6k7rr43fB5TTumL`, then cancel `5E6gXP4tap2dWvbiW3QhyUPskYDsQ4TeJZeBUbWsLAjt6v8VUwEZ2m2uCXL2QyjJGvoJ6xvefsKBMXQ3Xh7jaoJg`. Status is Cancelled (6). The creator's stake came back immediately.

Delegated, never armed: duel `DH6HJqajuNPSPt7zGRCAa2qxZj5iyAHerKj1f461bJX4`, nonce `1797440865624`. Revealed as BTC sudden death (`client_seed=3`).

| Step | Signature |
| --- | --- |
| Create | `5qXrUCV61oq3DGRKvKPw6kFDExXxW5iPtGHdMNhNddMobem8EsWJgWZKiBfai8hKfaDZr5qDELs9smmMZ2QtLHTZ` |
| Join | `5Gy6BqYAQvh4bqg3fZsWub7qURs29w4ocW9jK84BG9MsCb5MdFbgJ2tW4zg1kv8LPQWQrT6rxz49HuGpqdrpdVqG` |
| Request randomness | `66aMLFvw3wTb4pPnVHirWJErocPwjtew4g3M2Xk3rv5XaSxksFdQmQia4MzCFGf4KVZNqMYBwztDeLjWGMpnrwzm` |
| VRF callback | `2Q6yrkymmAEM5Aah8Tgv4vgy4D9dUBAJXkkXWazJTBiUC3pT6mh4hCkH7tG34u49ZhAipuhseANyYWC9QZEss9BQ` |
| Delegate | `2bYXaaN14RDDrx6Nw27XSBzTPw3FKVE36po6vWqo9dDPALYCC2tZXEyi8cteHsx9oit9kKPG26ELEPD7oR4Wq7Xz` |
| Recall on the rollup | `4jCnKaSQyLy4sfrV6F6x2LnCktHBkgysD7xraQFhWLkvLyqrbiuBkKyYYbXufG62fp1n83CSoGMfcsuyJyPiSH1M` |
| Undelegate callback | `L54uJeSvgnwTKiuMw2vcV4biKbUDcBcqgxaLADkLhZnecSfo2tiGX1pK2e6oN5rsi51NNH1skPMCU7DrnUD9Wdq` |
| Cancel after the ready timer | `3KfU5yJwycfYfTvXsE9Zs6Uory6sP1oimuBNN7CR6C9oNSG2Hn8Hgqo6R3TufRYNyrL2cYTksV7y3FaHkpvhPShi` |

Two VRF transactions on this duel failed with `custom program error: 0x1` before the callback succeeded:

- `HybXd2HF7yTLg24ZtnivNU3uvqEh3dcXx49VY2Yta4VAC7hXK7N8jtzZKRPHSxgfK5XFUEEddmd863C453f34rK`
- `2u4QVFTCgLiyhraW5ecs9Zakq5AvK9BANPJWWiYRv1Jrs2zhr89m9zLZYVih9eBSrQ9kXGNGbuXWkbdBkUPzpYpY`

After the refund, status is Cancelled and both stakes are home. Seat A holds 110 DUEL and seat B holds 90 DUEL (A won the scoring duel; the unarmed duel was refunded in full). The build still warns `Invalid syscall code 131074` from `cargo-build-sbf` 4.6. The upgraded program executed the duel, the claim, and both refunds.

## v0.1.1 upgrade

Upgraded in place on 16 December 2026 with the same authority. The binary is sBPFv3 (`e_flags` 0x3), 518856 bytes. `solana program dump` matches the local `target/deploy/ticker_duel.so` (`sha256` `618c039047eababeeda6b6871bde48a082074115fd991c561760c7ee36059f9f`).

Upgrade: `4abdeN65vaSYocrYUwXGufokAp2SMQV6UDtvtm959og4bPf3x54Mgbq7GzFdDAd1zuNxNeZXdL5cCPyDoaYSLkHv`

`recall` now clears the handoff flag before the account comes home. `arm` still requires that flag, so a recalled round stays `Ready` on Solana and cannot go live there.

### Recall, then arm

Duel `2BCx2uRUM7hGiV2xQPLgS561NjBVmDbponro92SxLRJW`, nonce `1797443288712`. Seats `Enwf1E6fr3zvwiJRHUc57AcSUAJ7jzNM4SmmpELyi63Z` and `Fr7tvKBZV1sc9PhncecETdfvEXZrX16ujwWUBytbM9Uq`. VRF drew JUP (asset 3) and a 2× round (twist 1, 60 seconds).

| Step | Signature |
| --- | --- |
| Fund seat A | `5nkvzVTBxJHghRRPyj719DeKCueS8tLkJ1XVcpNtviD6EbEyVnhrH71fB1cwucxr199Y8UnXSnHVvqDk5v3x3zk7` |
| Fund seat B | `mpkFoL2cRzshiLwZxvyvtkfaebFWGfzE9m5YM8i2RMbD6jySjewQ4eqZNsMsC6AGrBiMarCJqu4LRj3UXawKBNH` |
| Faucet A | `5FYCaA9BWmHJopyDxuNMqqETYu1bV8PHjyKyTPwZi95Qc9zk3irvFkhy182vnLqZr7AwyFTEsxWz3h77LpquXAoa` |
| Faucet B | `5DFbZsVWxLbT6KWXTxaj7D3rPRV1eWYpiYAuuRzk6SJjxMAvVekrnyxH8xzeBiHKqCXxKX6w7G2MRzwgHPkqgxpm` |
| Create | `bqWdLKsZsuCnZguRm61U2TwDgau6LY9GW7AvttYZXRKa9jdpMLxsL8tckRqWJ4QoyK1as3f1jcqLRq8Hx8xhxLq` |
| Join | `4wZvv3rF6VGwdTUbsvsXth7SswAA57G4ci6FMh3L3kZmEZwugxE6Yie6wjRZYZ8kiniqy1RatBWCTvQvSvqaGUgz` |
| Request randomness | `uPHjccH3voxw5U4cZcQmd8uZ2JhcSFPZw36X9MbZV2Xr47kYcVdfNrmHruJMnawYozXF64SUXqJnEgMAQTiUDcf` |
| VRF callback (`client_seed=4 asset=3 twist=1 duration=60`) | `5FpogVvxpZE3PtLJZAMx3C9asTr84X7SK6L7nidt3aXjBweHGRmvpCTA7mNzAutgX7wyoy8quFoC558ztBQ1sw21` |
| Delegate | `4f35mECaj19o2bMDAYRTSXWfUgfQNeHefcfs4zwDH6kegn9zfXEGuHhYASgFBsnZCfPsoviSZWNDWjMHuE8U3UtG` |
| Recall on the rollup | `3ha3Z5YLJjZNSdgxdcZsKYvW6YfWk3VRdV38kxMpkd9noBMHv9X9ihSVp1287hx6jKe5zKxKGHAnJvvMW3Mq4TLW` |
| Undelegate callback | `8RE8hRuJp4mGzfusy1KFiZYrHtdyxzdwRVXkEoL1DZGXofrYqjEjmngKzTrxJw7VbjfKQPsDYzaTEXPwhXxnz4S` |
| Arm on Solana after recall | `TeHYQX3ACbfN4DX1PRx8q56FTcgMRnD42LkpMdytu3Knbn4XTJWHvMxBgJ936LuWu42H3YqaDBZGBWemEhTdCNv` |

The arm transaction failed: `NotDelegated` (6010, `custom program error: 0x177a`). After it, the account is still owned by this program, status is still Ready, and the handoff flag is 0.

Two VRF transactions on this duel failed with `custom program error: 0x1` before the callback succeeded:

- `4FeKcrrWJpjKk4MeLt2eRKU7uhdVHo4sDeyeXrLxrc7vPvaP4eKidCSxpYBVAP1ymhyh9XJM3Uyu8t9kco9n3UYG`
- `3DusvkSBocdHWMn4Kyuh1M8U5WTDeEYvJUSynRiCVC28VEFHYGK7oYndxQkr9Ji1de5VuUzcC4XEwDuEohZ1WYYV`

The ready timer had not elapsed, so this check was not refunded. `cancel` can return both stakes once 10 minutes have passed since the reveal.
