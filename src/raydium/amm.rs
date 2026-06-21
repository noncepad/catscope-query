use catscope_zerohop::store::SolanaAccount;
use solana_sdk::pubkey::Pubkey;

pub const RAYDIUM_AMM_PROGRAM_ID: Pubkey =
    Pubkey::from_str_const("675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8");

// Pool state offsets (no Anchor discriminator)
const OFF_SWAP_FEE_NUM: usize = 176;
const OFF_SWAP_FEE_DEN: usize = 184;
const OFF_COIN_VAULT: usize = 336;
const OFF_PC_VAULT: usize = 368;
const OFF_COIN_MINT: usize = 400;
const OFF_PC_MINT: usize = 432;
const OFF_OPEN_ORDERS: usize = 496;
const OFF_MARKET_ID: usize = 528;
const OFF_MARKET_PROGRAM: usize = 560;
const OFF_TARGET_ORDERS: usize = 592;
const MIN_POOL_STATE_LEN: usize = OFF_TARGET_ORDERS + 32;

#[derive(Debug, Clone)]
pub struct RaydiumAmmPool {
    pub coin_mint: Pubkey,
    pub pc_mint: Pubkey,
    pub coin_vault: Pubkey,
    pub pc_vault: Pubkey,
    pub open_orders: Pubkey,
    pub target_orders: Pubkey,
    pub market_id: Pubkey,
    pub market_program: Pubkey,
    pub swap_fee_numerator: u64,
    pub swap_fee_denominator: u64,
}

impl RaydiumAmmPool {
    pub fn fee_bps(&self) -> u16 {
        if self.swap_fee_denominator == 0 {
            return 0;
        }
        ((self.swap_fee_numerator * 10_000 / self.swap_fee_denominator) as u16).min(10_000)
    }
}

pub enum RaydiumAmmUpdate {
    Pool(RaydiumAmmPool),
}

pub fn parse_pool(data: &[u8]) -> Option<RaydiumAmmPool> {
    if data.len() < MIN_POOL_STATE_LEN {
        return None;
    }
    let read_u64 = |off: usize| u64::from_le_bytes(data[off..off + 8].try_into().unwrap());
    let read_pk = |off: usize| Pubkey::new_from_array(data[off..off + 32].try_into().unwrap());

    Some(RaydiumAmmPool {
        coin_mint: read_pk(OFF_COIN_MINT),
        pc_mint: read_pk(OFF_PC_MINT),
        coin_vault: read_pk(OFF_COIN_VAULT),
        pc_vault: read_pk(OFF_PC_VAULT),
        open_orders: read_pk(OFF_OPEN_ORDERS),
        target_orders: read_pk(OFF_TARGET_ORDERS),
        market_id: read_pk(OFF_MARKET_ID),
        market_program: read_pk(OFF_MARKET_PROGRAM),
        swap_fee_numerator: read_u64(OFF_SWAP_FEE_NUM),
        swap_fee_denominator: read_u64(OFF_SWAP_FEE_DEN),
    })
}

// Raydium AMM v4 has no Anchor discriminator; caller should dispatch by
// owner == RAYDIUM_AMM_PROGRAM_ID and known pool pubkeys.
pub fn translate_raydium_amm(
    account: &SolanaAccount,
) -> Result<Option<RaydiumAmmUpdate>, Box<dyn std::error::Error + Send + Sync>> {
    let data = match account.data() {
        Some(d) => d,
        None => return Ok(None),
    };
    Ok(parse_pool(data).map(RaydiumAmmUpdate::Pool))
}
