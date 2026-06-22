#[cfg(feature = "async")]
use catscope_zerohop::store::SolanaAccount;
use solana_sdk::pubkey::Pubkey;

use crate::common::read_pk;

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

#[derive(Copy, Clone)]
pub struct RaydiumAmmPool<'a> {
    data: &'a [u8],
}

impl<'a> RaydiumAmmPool<'a> {
    #[inline]
    pub fn coin_mint(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_COIN_MINT)
    }
    #[inline]
    pub fn pc_mint(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_PC_MINT)
    }
    #[inline]
    pub fn coin_vault(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_COIN_VAULT)
    }
    #[inline]
    pub fn pc_vault(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_PC_VAULT)
    }
    #[inline]
    pub fn open_orders(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_OPEN_ORDERS)
    }
    #[inline]
    pub fn target_orders(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_TARGET_ORDERS)
    }
    #[inline]
    pub fn market_id(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_MARKET_ID)
    }
    #[inline]
    pub fn market_program(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_MARKET_PROGRAM)
    }

    #[inline]
    pub fn swap_fee_numerator(&self) -> u64 {
        u64::from_le_bytes(
            self.data[OFF_SWAP_FEE_NUM..OFF_SWAP_FEE_NUM + 8]
                .try_into()
                .unwrap(),
        )
    }
    #[inline]
    pub fn swap_fee_denominator(&self) -> u64 {
        u64::from_le_bytes(
            self.data[OFF_SWAP_FEE_DEN..OFF_SWAP_FEE_DEN + 8]
                .try_into()
                .unwrap(),
        )
    }
    #[inline]
    pub fn fee_bps(&self) -> u16 {
        let den = self.swap_fee_denominator();
        if den == 0 {
            return 0;
        }
        ((self.swap_fee_numerator() * 10_000 / den) as u16).min(10_000)
    }
}

pub enum RaydiumAmmUpdate<'a> {
    Pool(RaydiumAmmPool<'a>),
}

pub fn parse_pool(data: &[u8]) -> Option<RaydiumAmmPool<'_>> {
    if data.len() < MIN_POOL_STATE_LEN {
        return None;
    }
    Some(RaydiumAmmPool { data })
}

// Raydium AMM v4 has no Anchor discriminator; caller should dispatch by
// owner == RAYDIUM_AMM_PROGRAM_ID and known pool pubkeys.
#[cfg(feature = "async")]
pub fn translate_raydium_amm(
    account: &SolanaAccount,
) -> Result<Option<RaydiumAmmUpdate<'_>>, Box<dyn std::error::Error + Send + Sync>> {
    let data = match account.data() {
        Some(d) => d,
        None => return Ok(None),
    };
    Ok(parse_pool(data).map(RaydiumAmmUpdate::Pool))
}
