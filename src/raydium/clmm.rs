use catscope_zerohop::store::SolanaAccount;
use solana_sdk::pubkey::Pubkey;

pub const RAYDIUM_CLMM_PROGRAM_ID: Pubkey =
    Pubkey::from_str_const("CAMMCzo5YL8w4VFF8KVHrK22GGUsp5VTaW7grrKgrWqK");

pub const DISC_POOL_STATE: [u8; 8] = [247, 237, 227, 245, 215, 195, 222, 70];

// Absolute offsets from byte 0 (including 8-byte discriminator)
const OFF_AMM_CONFIG: usize = 9;
const OFF_MINT_0: usize = 73;
const OFF_MINT_1: usize = 105;
const OFF_VAULT_0: usize = 137;
const OFF_VAULT_1: usize = 169;
const OFF_OBSERVATION_KEY: usize = 201;
const OFF_DECIMALS_0: usize = 233;
const OFF_DECIMALS_1: usize = 234;
const OFF_TICK_SPACING: usize = 235;
const OFF_LIQUIDITY: usize = 237;
const OFF_SQRT_PRICE: usize = 253;
const OFF_TICK_CURRENT: usize = 269;
const MIN_POOL_LEN: usize = OFF_TICK_CURRENT + 4;

#[derive(Debug, Clone)]
pub struct RaydiumClmmPool {
    pub token_mint_0: Pubkey,
    pub token_mint_1: Pubkey,
    pub token_vault_0: Pubkey,
    pub token_vault_1: Pubkey,
    pub amm_config: Pubkey,
    pub observation_key: Pubkey,
    pub mint_decimals_0: u8,
    pub mint_decimals_1: u8,
    pub tick_spacing: u16,
    pub liquidity: u128,
    pub sqrt_price_x64: u128,
    pub tick_current: i32,
}

impl RaydiumClmmPool {
    pub fn spot_price(&self) -> f64 {
        let sqrt = self.sqrt_price_x64 as f64 / (1u128 << 64) as f64;
        sqrt * sqrt
    }
}

pub enum RaydiumClmmUpdate {
    Pool(RaydiumClmmPool),
}

pub fn parse_pool(data: &[u8]) -> Option<RaydiumClmmPool> {
    if data.len() < MIN_POOL_LEN {
        return None;
    }
    if data[..8] != DISC_POOL_STATE {
        return None;
    }
    let read_u8 = |off: usize| data[off];
    let read_u16 = |off: usize| u16::from_le_bytes(data[off..off + 2].try_into().unwrap());
    let read_i32 = |off: usize| i32::from_le_bytes(data[off..off + 4].try_into().unwrap());
    let read_u128 = |off: usize| u128::from_le_bytes(data[off..off + 16].try_into().unwrap());
    let read_pk = |off: usize| Pubkey::new_from_array(data[off..off + 32].try_into().unwrap());

    Some(RaydiumClmmPool {
        amm_config: read_pk(OFF_AMM_CONFIG),
        token_mint_0: read_pk(OFF_MINT_0),
        token_mint_1: read_pk(OFF_MINT_1),
        token_vault_0: read_pk(OFF_VAULT_0),
        token_vault_1: read_pk(OFF_VAULT_1),
        observation_key: read_pk(OFF_OBSERVATION_KEY),
        mint_decimals_0: read_u8(OFF_DECIMALS_0),
        mint_decimals_1: read_u8(OFF_DECIMALS_1),
        tick_spacing: read_u16(OFF_TICK_SPACING),
        liquidity: read_u128(OFF_LIQUIDITY),
        sqrt_price_x64: read_u128(OFF_SQRT_PRICE),
        tick_current: read_i32(OFF_TICK_CURRENT),
    })
}

pub fn translate_raydium_clmm(
    account: &SolanaAccount,
) -> Result<Option<RaydiumClmmUpdate>, Box<dyn std::error::Error + Send + Sync>> {
    let data = match account.data() {
        Some(d) => d,
        None => return Ok(None),
    };
    Ok(parse_pool(data).map(RaydiumClmmUpdate::Pool))
}
