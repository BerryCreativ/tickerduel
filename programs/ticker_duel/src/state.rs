use anchor_lang::prelude::*;

pub const CONFIG_SEED: &[u8] = b"config";
pub const MINT_SEED: &[u8] = b"mint";
pub const DUEL_SEED: &[u8] = b"duel";
pub const PLAYER_SEED: &[u8] = b"player";
pub const BOARD_SEED: &[u8] = b"board";

/// 6 decimal play tokens. 1 token = 1_000_000 base units.
pub const DECIMALS: u8 = 6;
pub const TOKEN_UNIT: u64 = 1_000_000;
pub const MIN_STAKE: u64 = TOKEN_UNIT;
pub const MAX_STAKE: u64 = 100_000 * TOKEN_UNIT;
pub const FAUCET_CHUNK: u64 = 100 * TOKEN_UNIT;
pub const FAUCET_CAP: u64 = 1_000 * TOKEN_UNIT;

pub const ROUND_SECS: i64 = 60;
pub const SUDDEN_SECS: i64 = 30;
/// Joined duels can be refunded if randomness never arrives.
pub const RANDOM_TIMEOUT_SECS: i64 = 180;
/// A revealed round that nobody arms can be refunded after this.
pub const READY_TIMEOUT_SECS: i64 = 600;

pub const STATUS_WAITING: u8 = 0;
pub const STATUS_JOINED: u8 = 1;
pub const STATUS_PENDING_RANDOM: u8 = 2;
pub const STATUS_READY: u8 = 3;
pub const STATUS_LIVE: u8 = 4;
pub const STATUS_SETTLED: u8 = 5;
pub const STATUS_CANCELLED: u8 = 6;

pub const ASSET_SOL: u8 = 0;
pub const ASSET_BTC: u8 = 1;
pub const ASSET_ETH: u8 = 2;
pub const ASSET_JUP: u8 = 3;

pub const TWIST_NORMAL: u8 = 0;
pub const TWIST_DOUBLE: u8 = 1;
pub const TWIST_REVERSE: u8 = 2;
pub const TWIST_SUDDEN: u8 = 3;

pub const SIDE_FLAT: u8 = 0;
pub const SIDE_LONG: u8 = 1;
pub const SIDE_SHORT: u8 = 2;

pub const SRC_UNSET: u8 = 0;
pub const SRC_PYTH: u8 = 1;
pub const SRC_TAPE: u8 = 2;

pub const TAPE_LEN: usize = 13;
pub const BOARD_LEN: usize = 8;

/// MagicBlock devnet-as (validator 1.1.1). SDK 0.18 reads this validator's commits.
pub const ER_VALIDATOR_ASIA: Pubkey =
    pubkey!("MAS1Dt9qreoRMQ14YQuhg8UTZMMzDdKhmkZMECCzk57");

#[account]
pub struct Config {
    pub mint: Pubkey,
    /// 1 only for local tests. The devnet initialize call sets this to 0.
    pub allow_testing: u8,
    pub bump: u8,
    pub mint_bump: u8,
}

impl Config {
    pub const SPACE: usize = 32 + 1 + 1 + 1;
}

#[account]
pub struct PlayerStats {
    pub player: Pubkey,
    pub faucet_minted: u64,
    pub duels: u32,
    pub wins: u32,
    pub losses: u32,
    pub ties: u32,
    pub net_pnl: i64,
}

impl PlayerStats {
    pub const SPACE: usize = 32 + 8 + 4 + 4 + 4 + 4 + 8;
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Default)]
pub struct BoardEntry {
    pub player: Pubkey,
    pub wins: u32,
    pub duels: u32,
    pub net_pnl: i64,
}

#[account]
pub struct Leaderboard {
    pub entries: [BoardEntry; BOARD_LEN],
}

impl Leaderboard {
    pub const SPACE: usize = BOARD_LEN * (32 + 4 + 4 + 8);
}

#[account]
pub struct Duel {
    pub nonce: u64,
    pub player_a: Pubkey,
    pub player_b: Pubkey,
    pub stake: u64,
    pub status: u8,
    pub asset: u8,
    pub twist: u8,
    pub price_source: u8,
    pub pos_a: u8,
    pub pos_b: u8,
    pub bump: u8,
    pub posted: u8,
    pub paid: u8,
    pub moves_a: u32,
    pub moves_b: u32,
    pub created_ts: i64,
    pub start_ts: i64,
    pub end_ts: i64,
    pub duration: i64,
    pub entry_a: i64,
    pub entry_b: i64,
    pub pnl_a: i64,
    pub pnl_b: i64,
    pub last_price: i64,
    pub winner: Pubkey,
    pub tape: [i64; TAPE_LEN],
    pub randomness: [u8; 32],
    /// Set when randomness is requested. Refunds for a pending draw use this.
    pub pending_ts: i64,
    /// Set when the VRF callback reveals the round.
    pub ready_ts: i64,
    /// Set when the second player joins. The joined-seat refund timer uses this.
    pub joined_ts: i64,
    /// 1 after `delegate` writes the account, before ownership moves.
    /// `recall` clears it before the account comes home.
    pub handed_off: u8,
}

impl Duel {
    pub const SPACE: usize = 8
        + 32
        + 32
        + 8
        + 9
        + 4
        + 4
        + (8 * 9)
        + 32
        + (8 * TAPE_LEN)
        + 32
        + 8
        + 8
        + 8
        + 1;
}
