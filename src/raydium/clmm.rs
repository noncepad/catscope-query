#[cfg(feature = "async")]
use catscope_zerohop::store::SolanaAccount;
use solana_sdk::pubkey::Pubkey;

use crate::common::read_pk;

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

#[derive(Copy, Clone)]
pub struct RaydiumClmmPool<'a> {
    data: &'a [u8],
}

impl<'a> RaydiumClmmPool<'a> {
    #[inline]
    pub fn amm_config(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_AMM_CONFIG)
    }
    #[inline]
    pub fn token_mint_0(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_MINT_0)
    }
    #[inline]
    pub fn token_mint_1(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_MINT_1)
    }
    #[inline]
    pub fn token_vault_0(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_VAULT_0)
    }
    #[inline]
    pub fn token_vault_1(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_VAULT_1)
    }
    #[inline]
    pub fn observation_key(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_OBSERVATION_KEY)
    }

    #[inline]
    pub fn mint_decimals_0(&self) -> u8 {
        self.data[OFF_DECIMALS_0]
    }
    #[inline]
    pub fn mint_decimals_1(&self) -> u8 {
        self.data[OFF_DECIMALS_1]
    }
    #[inline]
    pub fn tick_spacing(&self) -> u16 {
        u16::from_le_bytes(
            self.data[OFF_TICK_SPACING..OFF_TICK_SPACING + 2]
                .try_into()
                .unwrap(),
        )
    }
    #[inline]
    pub fn liquidity(&self) -> u128 {
        u128::from_le_bytes(
            self.data[OFF_LIQUIDITY..OFF_LIQUIDITY + 16]
                .try_into()
                .unwrap(),
        )
    }
    #[inline]
    pub fn sqrt_price_x64(&self) -> u128 {
        u128::from_le_bytes(
            self.data[OFF_SQRT_PRICE..OFF_SQRT_PRICE + 16]
                .try_into()
                .unwrap(),
        )
    }
    #[inline]
    pub fn tick_current(&self) -> i32 {
        i32::from_le_bytes(
            self.data[OFF_TICK_CURRENT..OFF_TICK_CURRENT + 4]
                .try_into()
                .unwrap(),
        )
    }
    #[inline]
    pub fn spot_price(&self) -> f64 {
        let sqrt = self.sqrt_price_x64() as f64 / (1u128 << 64) as f64;
        sqrt * sqrt
    }
}

pub enum RaydiumClmmUpdate<'a> {
    Pool(RaydiumClmmPool<'a>),
}

pub fn parse_pool(data: &[u8]) -> Option<RaydiumClmmPool<'_>> {
    if data.len() < MIN_POOL_LEN || data[..8] != DISC_POOL_STATE {
        return None;
    }
    Some(RaydiumClmmPool { data })
}

#[cfg(feature = "async")]
pub fn translate_raydium_clmm(
    account: &SolanaAccount,
) -> Result<Option<RaydiumClmmUpdate<'_>>, Box<dyn std::error::Error + Send + Sync>> {
    let data = match account.data() {
        Some(d) => d,
        None => return Ok(None),
    };
    Ok(parse_pool(data).map(RaydiumClmmUpdate::Pool))
}
