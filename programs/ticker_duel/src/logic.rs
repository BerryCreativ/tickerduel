use anchor_lang::prelude::*;
use ephemeral_rollups_sdk::vrf::rnd::random_u8_with_range;

use crate::error::DuelError;
use crate::state::*;

pub fn duration_for_twist(twist: u8) -> i64 {
    if twist == TWIST_SUDDEN {
        SUDDEN_SECS
    } else {
        ROUND_SECS
    }
}

/// Asset in the low bytes, twist from a rotated view, so the two draws differ.
pub fn choose_round(randomness: &[u8; 32]) -> (u8, u8) {
    let asset = random_u8_with_range(randomness, 0, 3);
    let mut rotated = *randomness;
    rotated.rotate_left(8);
    let twist = random_u8_with_range(&rotated, 0, 3);
    (asset, twist)
}

/// A 13-point walk seeded by the VRF output. This is the recorded series
/// committed with the round. Pyth replaces it only when a fresh feed is locked.
pub fn build_tape(randomness: &[u8; 32]) -> [i64; TAPE_LEN] {
    let mut price: i64 = 100_000;
    let mut tape = [0i64; TAPE_LEN];
    tape[0] = price;
    for i in 1..TAPE_LEN {
        let byte = randomness[i % 32] as i64;
        let delta = (byte - 128) * 20;
        price = price.saturating_add(delta).max(1_000);
        tape[i] = price;
    }
    tape
}

pub fn tape_price(tape: &[i64; TAPE_LEN], start: i64, now: i64, duration: i64) -> i64 {
    if duration <= 0 {
        return tape[0];
    }
    let elapsed = (now - start).clamp(0, duration);
    let idx = ((elapsed as i128) * 12 / (duration as i128)) as usize;
    tape[idx.min(TAPE_LEN - 1)]
}

pub fn side_sign(side: u8) -> Result<i64> {
    match side {
        SIDE_FLAT => Ok(0),
        SIDE_LONG => Ok(1),
        SIDE_SHORT => Ok(-1),
        _ => err!(DuelError::BadSide),
    }
}

/// Mark the open position to `price`, then store the new side.
pub fn apply_side(duel: &mut Duel, is_a: bool, side: u8, price: i64) -> Result<()> {
    if is_a {
        apply_move(
            &mut duel.pnl_a,
            &mut duel.pos_a,
            &mut duel.entry_a,
            &mut duel.moves_a,
            side,
            price,
        )
    } else {
        apply_move(
            &mut duel.pnl_b,
            &mut duel.pos_b,
            &mut duel.entry_b,
            &mut duel.moves_b,
            side,
            price,
        )
    }
}

pub fn apply_move(
    pnl: &mut i64,
    pos: &mut u8,
    entry: &mut i64,
    moves: &mut u32,
    side: u8,
    price: i64,
) -> Result<()> {
    let sign = side_sign(*pos)?;
    if sign != 0 && *entry > 0 {
        let delta = price.checked_sub(*entry).ok_or(DuelError::Math)?;
        let signed = delta.checked_mul(sign).ok_or(DuelError::Math)?;
        *pnl = pnl.checked_add(signed).ok_or(DuelError::Math)?;
    }
    let _ = side_sign(side)?;
    *pos = side;
    *entry = if side == SIDE_FLAT { 0 } else { price };
    *moves = moves.saturating_add(1);
    Ok(())
}

pub fn mark_to(pnl: &mut i64, pos: u8, entry: i64, price: i64) -> Result<()> {
    let sign = side_sign(pos)?;
    if sign == 0 || entry <= 0 {
        return Ok(());
    }
    let delta = price.checked_sub(entry).ok_or(DuelError::Math)?;
    let signed = delta.checked_mul(sign).ok_or(DuelError::Math)?;
    *pnl = pnl.checked_add(signed).ok_or(DuelError::Math)?;
    Ok(())
}

pub fn finish(duel: &mut Duel, final_price: i64) -> Result<()> {
    require!(duel.status == STATUS_LIVE, DuelError::BadStatus);
    mark_to(&mut duel.pnl_a, duel.pos_a, duel.entry_a, final_price)?;
    mark_to(&mut duel.pnl_b, duel.pos_b, duel.entry_b, final_price)?;
    duel.entry_a = if duel.pos_a == SIDE_FLAT { 0 } else { final_price };
    duel.entry_b = if duel.pos_b == SIDE_FLAT { 0 } else { final_price };
    duel.last_price = final_price;
    if duel.twist == TWIST_DOUBLE {
        duel.pnl_a = duel.pnl_a.saturating_mul(2);
        duel.pnl_b = duel.pnl_b.saturating_mul(2);
    }
    let reverse = duel.twist == TWIST_REVERSE;
    duel.winner = if duel.pnl_a == duel.pnl_b {
        Pubkey::default()
    } else if reverse ^ (duel.pnl_a > duel.pnl_b) {
        duel.player_a
    } else {
        duel.player_b
    };
    // reverse ^ (a > b):
    // normal, a greater -> true -> A
    // normal, a smaller -> false -> B
    // reverse, a greater -> false -> B (the worse score loses, so B wins)
    // reverse, a smaller -> true -> A
    duel.status = STATUS_SETTLED;
    Ok(())
}

pub fn open_from_randomness(duel: &mut Duel, randomness: [u8; 32], now: i64) -> Result<()> {
    require!(
        duel.status == STATUS_PENDING_RANDOM,
        DuelError::BadStatus
    );
    let (asset, twist) = choose_round(&randomness);
    duel.asset = asset;
    duel.twist = twist;
    duel.duration = duration_for_twist(twist);
    duel.tape = build_tape(&randomness);
    duel.randomness = randomness;
    duel.last_price = duel.tape[0];
    duel.price_source = SRC_UNSET;
    duel.ready_ts = now;
    duel.status = STATUS_READY;
    Ok(())
}

fn empty_entry(entry: &BoardEntry) -> bool {
    entry.player == Pubkey::default()
}

pub fn record_result(board: &mut Leaderboard, player: Pubkey, won: bool, pnl: i64) {
    if player == Pubkey::default() {
        return;
    }
    if let Some(slot) = board.entries.iter_mut().find(|e| e.player == player) {
        slot.duels = slot.duels.saturating_add(1);
        if won {
            slot.wins = slot.wins.saturating_add(1);
        }
        slot.net_pnl = slot.net_pnl.saturating_add(pnl);
    } else {
        let fresh = BoardEntry {
            player,
            wins: if won { 1 } else { 0 },
            duels: 1,
            net_pnl: pnl,
        };
        if let Some(slot) = board.entries.iter_mut().find(|e| empty_entry(e)) {
            *slot = fresh;
        } else if let Some((idx, _)) = board.entries.iter().enumerate().min_by_key(|(_, e)| {
            (e.wins, e.net_pnl)
        }) {
            let worst = board.entries[idx];
            if (fresh.wins, fresh.net_pnl) > (worst.wins, worst.net_pnl) {
                board.entries[idx] = fresh;
            }
        }
    }
    board.entries.sort_by(|a, b| {
        rank_key(b).cmp(&rank_key(a))
    });
}

fn rank_key(entry: &BoardEntry) -> (u8, u32, i64) {
    if empty_entry(entry) {
        (0, 0, i64::MIN)
    } else {
        (1, entry.wins, entry.net_pnl)
    }
}

pub fn bump_stats(stats: &mut PlayerStats, player: Pubkey, won: bool, tie: bool, pnl: i64) {
    if stats.player == Pubkey::default() {
        stats.player = player;
    }
    stats.duels = stats.duels.saturating_add(1);
    if tie {
        stats.ties = stats.ties.saturating_add(1);
    } else if won {
        stats.wins = stats.wins.saturating_add(1);
    } else {
        stats.losses = stats.losses.saturating_add(1);
    }
    stats.net_pnl = stats.net_pnl.saturating_add(pnl);
}

pub fn post_result(duel: &Duel, board: &mut Leaderboard, stats_a: &mut PlayerStats, stats_b: &mut PlayerStats) {
    let tie = duel.winner == Pubkey::default();
    let a_won = duel.winner == duel.player_a;
    let b_won = duel.winner == duel.player_b;
    bump_stats(stats_a, duel.player_a, a_won, tie, duel.pnl_a);
    bump_stats(stats_b, duel.player_b, b_won, tie, duel.pnl_b);
    record_result(board, duel.player_a, a_won, duel.pnl_a);
    record_result(board, duel.player_b, b_won, duel.pnl_b);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bare_duel() -> Duel {
        Duel {
            nonce: 1,
            player_a: Pubkey::new_unique(),
            player_b: Pubkey::new_unique(),
            stake: MIN_STAKE,
            status: STATUS_LIVE,
            asset: ASSET_SOL,
            twist: TWIST_NORMAL,
            price_source: SRC_TAPE,
            pos_a: SIDE_FLAT,
            pos_b: SIDE_FLAT,
            bump: 255,
            posted: 0,
            paid: 0,
            moves_a: 0,
            moves_b: 0,
            created_ts: 0,
            start_ts: 1_000,
            end_ts: 1_060,
            duration: 60,
            entry_a: 0,
            entry_b: 0,
            pnl_a: 0,
            pnl_b: 0,
            last_price: 100_000,
            winner: Pubkey::default(),
            tape: [100_000; TAPE_LEN],
            randomness: [0; 32],
            pending_ts: 0,
            ready_ts: 0,
            joined_ts: 0,
            handed_off: 0,
        }
    }

    #[test]
    fn tape_is_deterministic_and_starts_at_base() {
        let seed = [9u8; 32];
        let tape = build_tape(&seed);
        assert_eq!(tape, build_tape(&seed));
        assert_eq!(tape[0], 100_000);
        assert!(tape.iter().all(|p| *p >= 1_000));
    }

    #[test]
    fn tape_price_walks_the_window() {
        let mut tape = [0i64; TAPE_LEN];
        for (i, slot) in tape.iter_mut().enumerate() {
            *slot = i as i64;
        }
        assert_eq!(tape_price(&tape, 1_000, 1_000, 60), 0);
        assert_eq!(tape_price(&tape, 1_000, 1_060, 60), 12);
        assert_eq!(tape_price(&tape, 1_000, 1_030, 60), 6);
        assert_eq!(tape_price(&tape, 1_000, 9_000, 60), 12);
    }

    #[test]
    fn long_beats_flat_when_price_rises() {
        let mut duel = bare_duel();
        apply_move(
            &mut duel.pnl_a,
            &mut duel.pos_a,
            &mut duel.entry_a,
            &mut duel.moves_a,
            SIDE_LONG,
            100_000,
        )
        .unwrap();
        finish(&mut duel, 110_000).unwrap();
        assert_eq!(duel.pnl_a, 10_000);
        assert_eq!(duel.pnl_b, 0);
        assert_eq!(duel.winner, duel.player_a);
        assert_eq!(duel.status, STATUS_SETTLED);
    }

    #[test]
    fn short_wins_when_price_falls() {
        let mut duel = bare_duel();
        apply_move(
            &mut duel.pnl_b,
            &mut duel.pos_b,
            &mut duel.entry_b,
            &mut duel.moves_b,
            SIDE_SHORT,
            100_000,
        )
        .unwrap();
        finish(&mut duel, 90_000).unwrap();
        assert_eq!(duel.pnl_b, 10_000);
        assert_eq!(duel.winner, duel.player_b);
    }

    #[test]
    fn double_twist_scales_both_scores() {
        let mut duel = bare_duel();
        duel.twist = TWIST_DOUBLE;
        apply_move(
            &mut duel.pnl_a,
            &mut duel.pos_a,
            &mut duel.entry_a,
            &mut duel.moves_a,
            SIDE_LONG,
            50,
        )
        .unwrap();
        finish(&mut duel, 80).unwrap();
        assert_eq!(duel.pnl_a, 60);
        assert_eq!(duel.winner, duel.player_a);
    }

    #[test]
    fn reverse_twist_pays_the_worse_tape() {
        let mut duel = bare_duel();
        duel.twist = TWIST_REVERSE;
        apply_move(
            &mut duel.pnl_a,
            &mut duel.pos_a,
            &mut duel.entry_a,
            &mut duel.moves_a,
            SIDE_LONG,
            100,
        )
        .unwrap();
        apply_move(
            &mut duel.pnl_b,
            &mut duel.pos_b,
            &mut duel.entry_b,
            &mut duel.moves_b,
            SIDE_SHORT,
            100,
        )
        .unwrap();
        finish(&mut duel, 140).unwrap();
        assert!(duel.pnl_a > duel.pnl_b);
        assert_eq!(duel.winner, duel.player_b);
    }

    #[test]
    fn tie_when_both_stay_flat() {
        let mut duel = bare_duel();
        finish(&mut duel, 123_456).unwrap();
        assert_eq!(duel.winner, Pubkey::default());
        assert_eq!(duel.pnl_a, 0);
        assert_eq!(duel.pnl_b, 0);
    }

    #[test]
    fn sudden_death_is_thirty_seconds() {
        assert_eq!(duration_for_twist(TWIST_SUDDEN), 30);
        assert_eq!(duration_for_twist(TWIST_NORMAL), 60);
    }

    #[test]
    fn choose_round_stays_in_range() {
        for salt in 0u8..32 {
            let mut seed = [salt; 32];
            seed[3] = salt.wrapping_mul(7);
            let (asset, twist) = choose_round(&seed);
            assert!(asset <= 3);
            assert!(twist <= 3);
        }
    }

    #[test]
    fn open_round_stores_the_tape() {
        let mut duel = bare_duel();
        duel.status = STATUS_PENDING_RANDOM;
        let seed = [4u8; 32];
        open_from_randomness(&mut duel, seed, 50).unwrap();
        assert_eq!(duel.status, STATUS_READY);
        assert_eq!(duel.tape, build_tape(&seed));
        assert_eq!(duel.randomness, seed);
        assert_eq!(duel.duration, duration_for_twist(duel.twist));
    }

    #[test]
    fn leaderboard_keeps_eight_and_sorts_by_wins() {
        let mut board = Leaderboard {
            entries: [BoardEntry::default(); BOARD_LEN],
        };
        for i in 0..10u8 {
            let mut raw = [0u8; 32];
            raw[0] = i + 1;
            let player = Pubkey::new_from_array(raw);
            let wins = i % 3 == 0;
            record_result(&mut board, player, wins, i as i64);
        }
        let filled = board
            .entries
            .iter()
            .filter(|e| e.player != Pubkey::default())
            .count();
        assert_eq!(filled, BOARD_LEN);
        for pair in board.entries.windows(2) {
            let left = (pair[0].player != Pubkey::default(), pair[0].wins, pair[0].net_pnl);
            let right = (pair[1].player != Pubkey::default(), pair[1].wins, pair[1].net_pnl);
            assert!(left >= right);
        }
    }

    #[test]
    fn mark_to_market_across_two_moves() {
        let mut pnl = 0;
        let mut pos = SIDE_FLAT;
        let mut entry = 0;
        let mut moves = 0;
        apply_move(&mut pnl, &mut pos, &mut entry, &mut moves, SIDE_LONG, 100).unwrap();
        apply_move(&mut pnl, &mut pos, &mut entry, &mut moves, SIDE_SHORT, 130).unwrap();
        assert_eq!(pnl, 30);
        assert_eq!(pos, SIDE_SHORT);
        mark_to(&mut pnl, pos, entry, 110).unwrap();
        assert_eq!(pnl, 50);
        assert_eq!(moves, 2);
    }

    #[test]
    fn bad_side_is_rejected() {
        let mut pnl = 0;
        let mut pos = SIDE_FLAT;
        let mut entry = 0;
        let mut moves = 0;
        let err = apply_move(&mut pnl, &mut pos, &mut entry, &mut moves, 9, 100).unwrap_err();
        assert_eq!(err, error!(DuelError::BadSide));
    }
}
