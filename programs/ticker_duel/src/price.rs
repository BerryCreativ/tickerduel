use anchor_lang::prelude::*;

use crate::state::{ASSET_BTC, ASSET_ETH, ASSET_JUP, ASSET_SOL};

/// MagicBlock pricing oracle. Feed accounts are owned by this program and
/// updated inside the ephemeral rollup, not on the base layer.
pub const ORACLE_PROGRAM_ID: Pubkey = pubkey!("PriCems5tHihc6UDXDjzjeawomAwBduWMGAi8ZUjppd");

/// SOL/USD, Pyth Lazer id 6. Confirmed live on devnet-as.
pub const SOL_USD_FEED: Pubkey = pubkey!("ENYwebBThHzmzwPLAQvCucUTsjyfBSZdD9ViXksS4jPu");
/// BTC/USD, Pyth Lazer id 1.
pub const BTC_USD_FEED: Pubkey = pubkey!("71wtTRDY8Gxgw56bXFt2oc6qeAbTxzStdNiC425Z51sr");
/// ETH/USD, Pyth Lazer id 2.
pub const ETH_USD_FEED: Pubkey = pubkey!("5vaYr1hpv8yrSpu8w3K95x22byYxUJCCNCSYJtqVWPvG");
/// JUP/USD, Pyth Lazer id 92. PDA ["price_feed", "pyth-lazer", "92"].
pub const JUP_USD_FEED: Pubkey = pubkey!("G2kZYbT2e2qig54RH8FY6G5ihq1QsxTZsNVuAZMV7AW2");

/// Byte offset of the i64 price. Checked against a live devnet-as account.
pub const PRICE_OFFSET: usize = 73;
/// Byte offset of the i64 publish timestamp.
pub const PUBLISH_OFFSET: usize = 93;
pub const MAX_PRICE_AGE_SECS: i64 = 30;
pub const MAX_FUTURE_SKEW_SECS: i64 = 15;

pub fn feed_for_asset(asset: u8) -> Option<Pubkey> {
    match asset {
        ASSET_SOL => Some(SOL_USD_FEED),
        ASSET_BTC => Some(BTC_USD_FEED),
        ASSET_ETH => Some(ETH_USD_FEED),
        ASSET_JUP => Some(JUP_USD_FEED),
        _ => None,
    }
}

/// Read a MagicBlock Pyth Lazer price. Returns the raw i64 (exponent -8 on these feeds).
/// Stale, empty, or non-positive prices return None so the caller can use the tape.
pub fn read_pyth_price(data: &[u8], now: i64) -> Option<i64> {
    if data.len() < PUBLISH_OFFSET + 8 {
        return None;
    }
    let price = i64::from_le_bytes(data[PRICE_OFFSET..PRICE_OFFSET + 8].try_into().ok()?);
    let publish = i64::from_le_bytes(data[PUBLISH_OFFSET..PUBLISH_OFFSET + 8].try_into().ok()?);
    if price <= 0 {
        return None;
    }
    if publish > now.saturating_add(MAX_FUTURE_SKEW_SECS) {
        return None;
    }
    if now.saturating_sub(publish) > MAX_PRICE_AGE_SECS {
        return None;
    }
    Some(price)
}

pub fn read_feed_account(info: &AccountInfo, expected: Pubkey, now: i64) -> Option<i64> {
    if info.key() != expected {
        return None;
    }
    if *info.owner != ORACLE_PROGRAM_ID {
        return None;
    }
    let data = info.try_borrow_data().ok()?;
    read_pyth_price(&data, now)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parser_reads_price_and_rejects_stale() {
        let mut data = vec![0u8; 134];
        data[PRICE_OFFSET..PRICE_OFFSET + 8].copy_from_slice(&5_500_000_000i64.to_le_bytes());
        let now = 1_700_000_000i64;
        data[PUBLISH_OFFSET..PUBLISH_OFFSET + 8].copy_from_slice(&now.to_le_bytes());
        assert_eq!(read_pyth_price(&data, now), Some(5_500_000_000));
        assert_eq!(read_pyth_price(&data, now + 31), None);
        data[PRICE_OFFSET..PRICE_OFFSET + 8].copy_from_slice(&0i64.to_le_bytes());
        assert_eq!(read_pyth_price(&data, now), None);
    }

    #[test]
    fn feeds_are_the_derived_lazer_accounts() {
        assert_eq!(feed_for_asset(ASSET_SOL), Some(SOL_USD_FEED));
        assert_eq!(feed_for_asset(ASSET_BTC), Some(BTC_USD_FEED));
        assert_eq!(feed_for_asset(ASSET_ETH), Some(ETH_USD_FEED));
        assert_eq!(feed_for_asset(ASSET_JUP), Some(JUP_USD_FEED));
        assert_eq!(feed_for_asset(9), None);
    }
}
