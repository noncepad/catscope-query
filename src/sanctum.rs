#[cfg(feature = "async")]
use catscope_zerohop::store::SolanaAccount;
use solana_sdk::pubkey::Pubkey;

use crate::common::read_pk;

pub const S_CONTROLLER_PROGRAM_ID: Pubkey =
    Pubkey::from_str_const("5ocnV1qiCgaQR8Jb8xWnVbApfaygJ8tNoZfgPwsgx9kx");

const POOL_STATE_SIZE: usize = 176;
const OFF_PS_TRADING_FEE_BPS: usize = 8;
const OFF_PS_LP_FEE_BPS: usize = 10;

const LST_STATE_SIZE: usize = 80;
const OFF_LS_SOL_VALUE: usize = 8;
const OFF_LS_MINT: usize = 16;

#[derive(Copy, Clone)]
pub struct SanctumPoolState<'a> {
    data: &'a [u8],
}

impl<'a> SanctumPoolState<'a> {
    #[inline]
    pub fn trading_fee_bps(&self) -> u16 {
        u16::from_le_bytes(
            self.data[OFF_PS_TRADING_FEE_BPS..OFF_PS_TRADING_FEE_BPS + 2]
                .try_into()
                .unwrap(),
        )
    }
    #[inline]
    pub fn lp_fee_bps(&self) -> u16 {
        u16::from_le_bytes(
            self.data[OFF_PS_LP_FEE_BPS..OFF_PS_LP_FEE_BPS + 2]
                .try_into()
                .unwrap(),
        )
    }
}

#[derive(Copy, Clone)]
pub struct SanctumLstEntry<'a> {
    data: &'a [u8],
}

impl<'a> SanctumLstEntry<'a> {
    #[inline]
    pub fn mint(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_LS_MINT)
    }
    #[inline]
    pub fn sol_value(&self) -> u64 {
        u64::from_le_bytes(
            self.data[OFF_LS_SOL_VALUE..OFF_LS_SOL_VALUE + 8]
                .try_into()
                .unwrap(),
        )
    }
}

#[derive(Copy, Clone)]
pub struct SanctumLstStateList<'a> {
    data: &'a [u8],
}

impl<'a> SanctumLstStateList<'a> {
    #[inline]
    pub fn len(&self) -> usize {
        self.data.len() / LST_STATE_SIZE
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    #[inline]
    pub fn get(&self, i: usize) -> Option<SanctumLstEntry<'a>> {
        if i >= self.len() {
            return None;
        }
        let base = i * LST_STATE_SIZE;
        Some(SanctumLstEntry {
            data: &self.data[base..base + LST_STATE_SIZE],
        })
    }

    #[inline]
    pub fn iter(&self) -> impl Iterator<Item = SanctumLstEntry<'a>> + 'a {
        let data = self.data;
        let n = data.len() / LST_STATE_SIZE;
        (0..n).map(move |i| {
            let base = i * LST_STATE_SIZE;
            SanctumLstEntry {
                data: &data[base..base + LST_STATE_SIZE],
            }
        })
    }
}

pub enum SanctumUpdate<'a> {
    PoolState(SanctumPoolState<'a>),
    LstStateList(SanctumLstStateList<'a>),
}

pub fn parse_pool_state(data: &[u8]) -> Option<SanctumPoolState<'_>> {
    if data.len() < POOL_STATE_SIZE {
        return None;
    }
    Some(SanctumPoolState { data })
}

pub fn parse_lst_state_list(data: &[u8]) -> Option<SanctumLstStateList<'_>> {
    if data.is_empty() || data.len() % LST_STATE_SIZE != 0 {
        return None;
    }
    Some(SanctumLstStateList { data })
}

// Sanctum accounts have no Anchor discriminator; they are identified by PDA.
// Dispatches by data length: pool state is exactly POOL_STATE_SIZE (176) bytes;
// lst_state_list is a non-zero multiple of LST_STATE_SIZE (80) bytes.
// 176 is not a multiple of 80, so the two cases are disjoint.
// Caller should dispatch by owner == S_CONTROLLER_PROGRAM_ID first.
#[cfg(feature = "async")]
pub fn translate_sanctum(
    account: &SolanaAccount,
) -> Result<Option<SanctumUpdate<'_>>, Box<dyn std::error::Error + Send + Sync>> {
    let data = match account.data() {
        Some(d) => d,
        None => return Ok(None),
    };
    if data.len() == POOL_STATE_SIZE {
        return Ok(parse_pool_state(data).map(SanctumUpdate::PoolState));
    }
    if !data.is_empty() && data.len() % LST_STATE_SIZE == 0 {
        return Ok(parse_lst_state_list(data).map(SanctumUpdate::LstStateList));
    }
    Ok(None)
}
