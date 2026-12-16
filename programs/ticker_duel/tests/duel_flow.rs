#![cfg(feature = "testing")]

use anchor_lang::prelude::*;
use anchor_lang::{
    solana_program::instruction::Instruction, AccountDeserialize, InstructionData, ToAccountMetas,
};
use litesvm::LiteSVM;
use solana_keypair::Keypair;
use solana_message::{Message, VersionedMessage};
use solana_signer::Signer;
use solana_transaction::versioned::VersionedTransaction;
use ticker_duel::logic::build_tape;
use ticker_duel::state::{
    Config, Duel, Leaderboard, BOARD_SEED, CONFIG_SEED, DUEL_SEED, FAUCET_CHUNK, MINT_SEED,
    PLAYER_SEED, SIDE_LONG, STATUS_SETTLED, TOKEN_UNIT,
};

const TOKEN_PROGRAM: Pubkey = pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
const ATA_PROGRAM: Pubkey = pubkey!("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL");
const SYSTEM_PROGRAM: Pubkey = pubkey!("11111111111111111111111111111111");

fn pda(seeds: &[&[u8]]) -> Pubkey {
    Pubkey::find_program_address(seeds, &ticker_duel::ID).0
}

fn ata(owner: &Pubkey, mint: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(
        &[owner.as_ref(), TOKEN_PROGRAM.as_ref(), mint.as_ref()],
        &ATA_PROGRAM,
    )
    .0
}

fn key_of(kp: &Keypair) -> Pubkey {
    Pubkey::new_from_array(kp.pubkey().to_bytes())
}

fn send(svm: &mut LiteSVM, payer: &Keypair, ix: Instruction) {
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&payer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[payer])
        .expect("sign");
    match svm.send_transaction(tx) {
        Ok(_) => {}
        Err(err) => panic!("transaction failed: {err:?}"),
    }
}

fn token_amount(svm: &LiteSVM, account: &Pubkey) -> u64 {
    let acc = svm
        .get_account(account)
        .unwrap_or_else(|| panic!("missing token account {account}"));
    u64::from_le_bytes(acc.data[64..72].try_into().unwrap())
}

#[test]
fn full_duel_locks_stake_scores_tape_and_pays_winner() {
    let mut svm = LiteSVM::new();
    let program_id = ticker_duel::ID;
    svm.add_program(program_id, include_bytes!("../../../target/deploy/ticker_duel.so"))
        .unwrap();
    svm.add_program(TOKEN_PROGRAM, include_bytes!("fixtures/spl_token.so"))
        .unwrap();
    svm.add_program(ATA_PROGRAM, include_bytes!("fixtures/associated_token.so"))
        .unwrap();

    let player_a = Keypair::new();
    let player_b = Keypair::new();
    svm.airdrop(&player_a.pubkey(), 2_000_000_000).unwrap();
    svm.airdrop(&player_b.pubkey(), 2_000_000_000).unwrap();
    let a = key_of(&player_a);
    let b = key_of(&player_b);

    let config = pda(&[CONFIG_SEED]);
    let mint = pda(&[MINT_SEED]);
    let board = pda(&[BOARD_SEED]);

    send(
        &mut svm,
        &player_a,
        Instruction::new_with_bytes(
            program_id,
            &ticker_duel::instruction::Initialize { allow_testing: 1 }.data(),
            ticker_duel::accounts::Initialize {
                payer: a,
                config,
                mint,
                leaderboard: board,
                token_program: TOKEN_PROGRAM,
                system_program: SYSTEM_PROGRAM,
            }
            .to_account_metas(None),
        ),
    );

    let stored = svm.get_account(&config).expect("config");
    let cfg = Config::try_deserialize(&mut stored.data.as_slice()).unwrap();
    assert_eq!(cfg.allow_testing, 1);
    assert_eq!(cfg.mint, mint);

    for (kp, owner) in [(&player_a, a), (&player_b, b)] {
        let stats = pda(&[PLAYER_SEED, owner.as_ref()]);
        send(
            &mut svm,
            kp,
            Instruction::new_with_bytes(
                program_id,
                &ticker_duel::instruction::Faucet {}.data(),
                ticker_duel::accounts::Faucet {
                    player: owner,
                    config,
                    mint,
                    stats,
                    player_ata: ata(&owner, &mint),
                    token_program: TOKEN_PROGRAM,
                    associated_token_program: ATA_PROGRAM,
                    system_program: SYSTEM_PROGRAM,
                }
                .to_account_metas(None),
            ),
        );
        assert_eq!(token_amount(&svm, &ata(&owner, &mint)), FAUCET_CHUNK);
    }

    let nonce: u64 = 42;
    let stake = 10 * TOKEN_UNIT;
    let duel = pda(&[DUEL_SEED, &nonce.to_le_bytes()]);
    let vault = ata(&duel, &mint);

    send(
        &mut svm,
        &player_a,
        Instruction::new_with_bytes(
            program_id,
            &ticker_duel::instruction::CreateDuel { nonce, stake }.data(),
            ticker_duel::accounts::CreateDuel {
                player_a: a,
                config,
                mint,
                duel,
                vault,
                player_ata: ata(&a, &mint),
                token_program: TOKEN_PROGRAM,
                associated_token_program: ATA_PROGRAM,
                system_program: SYSTEM_PROGRAM,
            }
            .to_account_metas(None),
        ),
    );
    assert_eq!(token_amount(&svm, &vault), stake);

    send(
        &mut svm,
        &player_b,
        Instruction::new_with_bytes(
            program_id,
            &ticker_duel::instruction::JoinDuel { nonce }.data(),
            ticker_duel::accounts::JoinDuel {
                player_b: b,
                config,
                mint,
                duel,
                vault,
                player_ata: ata(&b, &mint),
                token_program: TOKEN_PROGRAM,
                associated_token_program: ATA_PROGRAM,
                system_program: SYSTEM_PROGRAM,
            }
            .to_account_metas(None),
        ),
    );
    assert_eq!(token_amount(&svm, &vault), stake * 2);

    let randomness = [7u8; 32];
    send(
        &mut svm,
        &player_a,
        Instruction::new_with_bytes(
            program_id,
            &ticker_duel::instruction::TestingOpenRound { randomness }.data(),
            ticker_duel::accounts::TestingRound {
                player: a,
                config,
                duel,
            }
            .to_account_metas(None),
        ),
    );

    let arm = Instruction::new_with_bytes(
        program_id,
        &ticker_duel::instruction::Arm {}.data(),
        ticker_duel::accounts::Arm { player: a, duel }.to_account_metas(None),
    );
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[arm.clone()], Some(&player_a.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&player_a]).unwrap();
    assert!(
        svm.send_transaction(tx).is_err(),
        "arm must refuse a round that has not been delegated"
    );

    // `delegate` sets this byte before ownership moves. LiteSVM has no
    // delegation program, so the test writes the same flag the instruction writes.
    let mut stored = svm.get_account(&duel).expect("duel");
    assert_eq!(stored.data.len(), 8 + Duel::SPACE);
    let flag = stored.data.len() - 1;
    assert_eq!(stored.data[flag], 0);
    stored.data[flag] = 1;
    svm.set_account(duel, stored).unwrap();
    svm.expire_blockhash();

    send(
        &mut svm,
        &player_a,
        Instruction::new_with_bytes(
            program_id,
            &ticker_duel::instruction::TestingRecall {}.data(),
            ticker_duel::accounts::TestingRound {
                player: a,
                config,
                duel,
            }
            .to_account_metas(None),
        ),
    );
    let recalled = svm.get_account(&duel).expect("duel");
    assert_eq!(recalled.data[flag], 0, "recall clears the handoff flag");
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[arm.clone()], Some(&player_a.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&player_a]).unwrap();
    assert!(
        svm.send_transaction(tx).is_err(),
        "arm must refuse a round after recall"
    );

    let mut stored = svm.get_account(&duel).expect("duel");
    stored.data[flag] = 1;
    svm.set_account(duel, stored).unwrap();
    svm.expire_blockhash();

    send(&mut svm, &player_a, arm);

    send(
        &mut svm,
        &player_a,
        Instruction::new_with_bytes(
            program_id,
            &ticker_duel::instruction::MakeMove { side: SIDE_LONG }.data(),
            ticker_duel::accounts::MakeMove { player: a, duel }.to_account_metas(None),
        ),
    );

    send(
        &mut svm,
        &player_a,
        Instruction::new_with_bytes(
            program_id,
            &ticker_duel::instruction::TestingSettle {}.data(),
            ticker_duel::accounts::TestingRound {
                player: a,
                config,
                duel,
            }
            .to_account_metas(None),
        ),
    );

    let stored = svm.get_account(&duel).expect("duel");
    let settled = Duel::try_deserialize(&mut stored.data.as_slice()).unwrap();
    let tape = build_tape(&randomness);
    let expected_pnl = tape[tape.len() - 1] - tape[0];
    assert_eq!(settled.status, STATUS_SETTLED);
    assert_eq!(settled.pnl_a, expected_pnl);
    assert_eq!(settled.pnl_b, 0);
    assert_eq!(settled.moves_a, 1);
    let expected_winner = if expected_pnl > 0 {
        a
    } else if expected_pnl < 0 {
        b
    } else {
        Pubkey::default()
    };
    assert_eq!(settled.winner, expected_winner);

    send(
        &mut svm,
        &player_a,
        Instruction::new_with_bytes(
            program_id,
            &ticker_duel::instruction::Claim {}.data(),
            ticker_duel::accounts::Claim {
                payer: a,
                config,
                leaderboard: board,
                duel,
                vault,
                ata_a: ata(&a, &mint),
                ata_b: ata(&b, &mint),
                stats_a: pda(&[PLAYER_SEED, a.as_ref()]),
                stats_b: pda(&[PLAYER_SEED, b.as_ref()]),
                mint,
                token_program: TOKEN_PROGRAM,
                system_program: SYSTEM_PROGRAM,
            }
            .to_account_metas(None),
        ),
    );

    let a_bal = token_amount(&svm, &ata(&a, &mint));
    let b_bal = token_amount(&svm, &ata(&b, &mint));
    if expected_pnl > 0 {
        assert_eq!(a_bal, FAUCET_CHUNK + stake);
        assert_eq!(b_bal, FAUCET_CHUNK - stake);
    } else if expected_pnl < 0 {
        assert_eq!(b_bal, FAUCET_CHUNK + stake);
        assert_eq!(a_bal, FAUCET_CHUNK - stake);
    } else {
        assert_eq!(a_bal, FAUCET_CHUNK);
        assert_eq!(b_bal, FAUCET_CHUNK);
    }
    assert_eq!(token_amount(&svm, &vault), 0);

    let stored = svm.get_account(&board).expect("board");
    let leaderboard = Leaderboard::try_deserialize(&mut stored.data.as_slice()).unwrap();
    assert_eq!(leaderboard.entries[0].duels, 1);
    if expected_winner != Pubkey::default() {
        assert_eq!(leaderboard.entries[0].player, expected_winner);
        assert_eq!(leaderboard.entries[0].wins, 1);
    }

    let bogus = Instruction::new_with_bytes(
        program_id,
        &ticker_duel::instruction::Claim {}.data(),
        ticker_duel::accounts::Claim {
            payer: a,
            config,
            leaderboard: board,
            duel,
            vault,
            ata_a: ata(&a, &mint),
            ata_b: ata(&b, &mint),
            stats_a: pda(&[PLAYER_SEED, a.as_ref()]),
            stats_b: pda(&[PLAYER_SEED, b.as_ref()]),
            mint: a,
            token_program: TOKEN_PROGRAM,
            system_program: SYSTEM_PROGRAM,
        }
        .to_account_metas(None),
    );
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[bogus], Some(&player_a.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&player_a]).unwrap();
    assert!(
        svm.send_transaction(tx).is_err(),
        "claim must reject a mint that is not the play mint"
    );
}
