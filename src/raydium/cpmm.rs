use catscope_zerohop::store::SolanaAccount;
use solana_sdk::pubkey::Pubkey;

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

#[derive(Debug, Clone)]
pub struct RaydiumCpmmPool {
    pub token_mint_0: Pubkey,
    pub token_mint_1: Pubkey,
    pub token_vault_0: Pubkey,
    pub token_vault_1: Pubkey,
    pub amm_config: Pubkey,
    pub observation_key: Pubkey,
    pub token_0_program: Pubkey,
    pub token_1_program: Pubkey,
    pub mint_0_decimals: u8,
    pub mint_1_decimals: u8,
}

pub enum RaydiumCpmmUpdate {
    Pool(RaydiumCpmmPool),
}

pub fn parse_pool(data: &[u8]) -> Option<RaydiumCpmmPool> {
    if data.len() < MIN_POOL_LEN {
        return None;
    }
    if data[..8] != DISC_POOL_STATE {
        return None;
    }
    let read_u8 = |off: usize| data[off];
    let read_pk = |off: usize| Pubkey::new_from_array(data[off..off + 32].try_into().unwrap());

    Some(RaydiumCpmmPool {
        amm_config: read_pk(OFF_AMM_CONFIG),
        token_vault_0: read_pk(OFF_VAULT_0),
        token_vault_1: read_pk(OFF_VAULT_1),
        token_mint_0: read_pk(OFF_MINT_0),
        token_mint_1: read_pk(OFF_MINT_1),
        token_0_program: read_pk(OFF_TOKEN_0_PROGRAM),
        token_1_program: read_pk(OFF_TOKEN_1_PROGRAM),
        observation_key: read_pk(OFF_OBSERVATION_KEY),
        mint_0_decimals: read_u8(OFF_DECIMALS_0),
        mint_1_decimals: read_u8(OFF_DECIMALS_1),
    })
}

pub fn translate_raydium_cpmm(
    account: &SolanaAccount,
) -> Result<Option<RaydiumCpmmUpdate>, Box<dyn std::error::Error + Send + Sync>> {
    let data = match account.data() {
        Some(d) => d,
        None => return Ok(None),
    };
    Ok(parse_pool(data).map(RaydiumCpmmUpdate::Pool))
}
