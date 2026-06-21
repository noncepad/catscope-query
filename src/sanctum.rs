use catscope_zerohop::store::SolanaAccount;
use solana_sdk::pubkey::Pubkey;

pub const S_CONTROLLER_PROGRAM_ID: Pubkey =
    Pubkey::from_str_const("5ocnV1qiCgaQR8Jb8xWnVbApfaygJ8tNoZfgPwsgx9kx");

// Pool state account (discriminator-less; identified by PDA)
const POOL_STATE_SIZE: usize = 176;
const OFF_PS_TRADING_FEE_BPS: usize = 8;
const OFF_PS_LP_FEE_BPS: usize = 10;

// LST state list (discriminator-less; each entry is 80 bytes)
const LST_STATE_SIZE: usize = 80;
const OFF_LS_SOL_VALUE: usize = 8;
const OFF_LS_MINT: usize = 16;

#[derive(Debug, Clone)]
pub struct SanctumPoolState {
    pub trading_fee_bps: u16,
    pub lp_fee_bps: u16,
}

#[derive(Debug, Clone)]
pub struct SanctumLstEntry {
    pub mint: Pubkey,
    pub sol_value: u64,
}

pub enum SanctumUpdate {
    PoolState(SanctumPoolState),
    LstStateList(Vec<SanctumLstEntry>),
}

pub fn parse_pool_state(data: &[u8]) -> Option<SanctumPoolState> {
    if data.len() < POOL_STATE_SIZE {
        return None;
    }
    let read_u16 = |off: usize| u16::from_le_bytes(data[off..off + 2].try_into().unwrap());
    Some(SanctumPoolState {
        trading_fee_bps: read_u16(OFF_PS_TRADING_FEE_BPS),
        lp_fee_bps: read_u16(OFF_PS_LP_FEE_BPS),
    })
}

pub fn parse_lst_state_list(data: &[u8]) -> Option<Vec<SanctumLstEntry>> {
    if data.is_empty() || data.len() % LST_STATE_SIZE != 0 {
        return None;
    }
    let n = data.len() / LST_STATE_SIZE;
    let mut entries = Vec::with_capacity(n);
    for i in 0..n {
        let base = i * LST_STATE_SIZE;
        let sol_value =
            u64::from_le_bytes(data[base + OFF_LS_SOL_VALUE..base + OFF_LS_SOL_VALUE + 8]
                .try_into()
                .unwrap());
        let mint = Pubkey::new_from_array(
            data[base + OFF_LS_MINT..base + OFF_LS_MINT + 32]
                .try_into()
                .unwrap(),
        );
        entries.push(SanctumLstEntry { mint, sol_value });
    }
    Some(entries)
}

// Sanctum accounts have no Anchor discriminator; they are identified by PDA.
// This heuristic dispatches by data length: pool state is exactly POOL_STATE_SIZE
// bytes; lst_state_list is a non-zero multiple of LST_STATE_SIZE bytes.
// 176 is not a multiple of 80, so the two cases are disjoint.
// Caller should still dispatch by owner == S_CONTROLLER_PROGRAM_ID first.
pub fn translate_sanctum(
    account: &SolanaAccount,
) -> Result<Option<SanctumUpdate>, Box<dyn std::error::Error + Send + Sync>> {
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
