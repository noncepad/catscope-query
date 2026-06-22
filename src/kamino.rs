#[cfg(feature = "async")]
use catscope_zerohop::store::SolanaAccount;
use solana_sdk::pubkey::Pubkey;

use crate::common::read_pk;

pub const KAMINO_LENDING_PROGRAM_ID: Pubkey =
    Pubkey::from_str_const("KLend2g3cP87fffoy8q1mQqGKjrxjC8boSyAYavgmjD");

// Absolute offsets from byte 0 (including 8-byte Anchor discriminator)
const OFF_LENDING_MARKET: usize = 32;
const OFF_MINT: usize = 128;
const OFF_SUPPLY_VAULT: usize = 160;
const OFF_FEE_VAULT: usize = 192;
const OFF_AVAILABLE_AMOUNT: usize = 256;
const OFF_MARKET_PRICE_SF: usize = 280;
const OFF_MINT_DECIMALS: usize = 304;
const MIN_RESERVE_LEN: usize = OFF_MINT_DECIMALS + 8; // 312

// actual_price_usd = market_price_sf / 2^60
const SF_SCALE: f64 = (1u128 << 60) as f64;

#[derive(Copy, Clone)]
pub struct KaminoReserve<'a> {
    data: &'a [u8],
}

impl<'a> KaminoReserve<'a> {
    #[inline]
    pub fn lending_market(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_LENDING_MARKET)
    }
    #[inline]
    pub fn token_mint(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_MINT)
    }
    #[inline]
    pub fn supply_vault(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_SUPPLY_VAULT)
    }
    #[inline]
    pub fn fee_vault(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_FEE_VAULT)
    }

    #[inline]
    pub fn available_amount(&self) -> u64 {
        u64::from_le_bytes(
            self.data[OFF_AVAILABLE_AMOUNT..OFF_AVAILABLE_AMOUNT + 8]
                .try_into()
                .unwrap(),
        )
    }
    #[inline]
    pub fn price_usd(&self) -> f64 {
        let sf = u128::from_le_bytes(
            self.data[OFF_MARKET_PRICE_SF..OFF_MARKET_PRICE_SF + 16]
                .try_into()
                .unwrap(),
        );
        sf as f64 / SF_SCALE
    }
    #[inline]
    pub fn mint_decimals(&self) -> u64 {
        u64::from_le_bytes(
            self.data[OFF_MINT_DECIMALS..OFF_MINT_DECIMALS + 8]
                .try_into()
                .unwrap(),
        )
    }
}

pub enum KaminoUpdate<'a> {
    Reserve(KaminoReserve<'a>),
}

pub fn parse_reserve(data: &[u8]) -> Option<KaminoReserve<'_>> {
    if data.len() < MIN_RESERVE_LEN {
        return None;
    }
    Some(KaminoReserve { data })
}

// Kamino Reserve has no well-known discriminator in this source; caller should
// dispatch by owner == KAMINO_LENDING_PROGRAM_ID before calling this.
#[cfg(feature = "async")]
pub fn translate_kamino(
    account: &SolanaAccount,
) -> Result<Option<KaminoUpdate<'_>>, Box<dyn std::error::Error + Send + Sync>> {
    let data = match account.data() {
        Some(d) => d,
        None => return Ok(None),
    };
    Ok(parse_reserve(data).map(KaminoUpdate::Reserve))
}
