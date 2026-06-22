#[cfg(feature = "async")]
use catscope_zerohop::store::SolanaAccount;
use solana_sdk::pubkey::Pubkey;

use crate::common::read_pk;

pub const RAYDIUM_CPMM_PROGRAM_ID: Pubkey =
    Pubkey::from_str_const("CPMMoo8L3F4NbTegBCKVNunggL7H1ZpdTHKxQB5qKP1C");

pub const DISC_POOL_STATE: [u8; 8] = [247, 237, 227, 245, 215, 195, 222, 70];

// Absolute offsets from byte 0 (including 8-byte discriminator)
const OFF_AMM_CONFIG: usize = 8;
const OFF_VAULT_0: usize = 72;
const OFF_VAULT_1: usize = 104;
const OFF_MINT_0: usize = 168;
const OFF_MINT_1: usize = 200;
const OFF_TOKEN_0_PROGRAM: usize = 232;
const OFF_TOKEN_1_PROGRAM: usize = 264;
const OFF_OBSERVATION_KEY: usize = 296;
const OFF_DECIMALS_0: usize = 331;
const OFF_DECIMALS_1: usize = 332;
const MIN_POOL_LEN: usize = OFF_DECIMALS_1 + 1;

#[derive(Copy, Clone)]
pub struct RaydiumCpmmPool<'a> {
    data: &'a [u8],
}

impl<'a> RaydiumCpmmPool<'a> {
    #[inline]
    pub fn amm_config(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_AMM_CONFIG)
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
    pub fn token_mint_0(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_MINT_0)
    }
    #[inline]
    pub fn token_mint_1(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_MINT_1)
    }
    #[inline]
    pub fn token_0_program(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_TOKEN_0_PROGRAM)
    }
    #[inline]
    pub fn token_1_program(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_TOKEN_1_PROGRAM)
    }
    #[inline]
    pub fn observation_key(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_OBSERVATION_KEY)
    }

    #[inline]
    pub fn mint_0_decimals(&self) -> u8 {
        self.data[OFF_DECIMALS_0]
    }
    #[inline]
    pub fn mint_1_decimals(&self) -> u8 {
        self.data[OFF_DECIMALS_1]
    }
}

pub enum RaydiumCpmmUpdate<'a> {
    Pool(RaydiumCpmmPool<'a>),
}

pub fn parse_pool(data: &[u8]) -> Option<RaydiumCpmmPool<'_>> {
    if data.len() < MIN_POOL_LEN || data[..8] != DISC_POOL_STATE {
        return None;
    }
    Some(RaydiumCpmmPool { data })
}

#[cfg(feature = "async")]
pub fn translate_raydium_cpmm(
    account: &SolanaAccount,
) -> Result<Option<RaydiumCpmmUpdate<'_>>, Box<dyn std::error::Error + Send + Sync>> {
    let data = match account.data() {
        Some(d) => d,
        None => return Ok(None),
    };
    Ok(parse_pool(data).map(RaydiumCpmmUpdate::Pool))
}
