use catscope_zerohop::store::SolanaAccount;
use solana_sdk::pubkey::Pubkey;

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

#[derive(Debug, Clone)]
pub struct KaminoReserve {
    pub lending_market: Pubkey,
    pub token_mint: Pubkey,
    pub supply_vault: Pubkey,
    pub fee_vault: Pubkey,
    pub available_amount: u64,
    pub price_usd: f64,
    pub mint_decimals: u64,
}

pub enum KaminoUpdate {
    Reserve(KaminoReserve),
}

pub fn parse_reserve(data: &[u8]) -> Option<KaminoReserve> {
    if data.len() < MIN_RESERVE_LEN {
        return None;
    }
    let read_u64 = |off: usize| u64::from_le_bytes(data[off..off + 8].try_into().unwrap());
    let read_u128 = |off: usize| u128::from_le_bytes(data[off..off + 16].try_into().unwrap());
    let read_pk = |off: usize| Pubkey::new_from_array(data[off..off + 32].try_into().unwrap());

    Some(KaminoReserve {
        lending_market: read_pk(OFF_LENDING_MARKET),
        token_mint: read_pk(OFF_MINT),
        supply_vault: read_pk(OFF_SUPPLY_VAULT),
        fee_vault: read_pk(OFF_FEE_VAULT),
        available_amount: read_u64(OFF_AVAILABLE_AMOUNT),
        price_usd: read_u128(OFF_MARKET_PRICE_SF) as f64 / SF_SCALE,
        mint_decimals: read_u64(OFF_MINT_DECIMALS),
    })
}

// Kamino Reserve has no well-known discriminator in this source; caller should
// dispatch by owner == KAMINO_LENDING_PROGRAM_ID before calling this.
pub fn translate_kamino(
    account: &SolanaAccount,
) -> Result<Option<KaminoUpdate>, Box<dyn std::error::Error + Send + Sync>> {
    let data = match account.data() {
        Some(d) => d,
        None => return Ok(None),
    };
    Ok(parse_reserve(data).map(KaminoUpdate::Reserve))
}
