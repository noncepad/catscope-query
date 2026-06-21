use catscope_zerohop::store::SolanaAccount;
use solana_sdk::pubkey::Pubkey;

pub const ORCA_WHIRLPOOL_PROGRAM_ID: Pubkey =
    Pubkey::from_str_const("whirLbMiicVdio4qvUfM5KAg6Ct8VwpYzGff3uctyCc");

const DISC_WHIRLPOOL: [u8; 8] = [63, 149, 209, 12, 225, 128, 99, 9];
const DISC_TICK_ARRAY: [u8; 8] = [69, 97, 189, 190, 110, 7, 66, 187];

// Absolute offsets from byte 0 (including 8-byte discriminator)
const OFF_TICK_SPACING: usize = 41;
const OFF_FEE_RATE: usize = 45;
const OFF_LIQUIDITY: usize = 49;
const OFF_SQRT_PRICE: usize = 65;
const OFF_TICK_CURRENT: usize = 81;
const OFF_MINT_A: usize = 101;
const OFF_VAULT_A: usize = 133;
const OFF_MINT_B: usize = 181;
const OFF_VAULT_B: usize = 213;
const MIN_WHIRLPOOL_LEN: usize = OFF_VAULT_B + 32;

const OFF_TA_START_INDEX: usize = 8;
const OFF_TA_WHIRLPOOL: usize = 8 + 4 + 88 * 113; // = 9956
const MIN_TICK_ARRAY_LEN: usize = OFF_TA_WHIRLPOOL + 32;

const TICK_BYTE_SIZE: usize = 113;
const TICKS_OFFSET: usize = 12;
pub const TICK_ARRAY_SIZE: usize = 88;

#[derive(Debug, Clone)]
pub struct OrcaWhirlpool {
    pub token_mint_a: Pubkey,
    pub token_mint_b: Pubkey,
    pub vault_a: Pubkey,
    pub vault_b: Pubkey,
    pub liquidity: u128,
    pub sqrt_price_x64: u128,
    pub tick_current_index: i32,
    pub tick_spacing: u16,
    pub fee_rate: u16,
}

impl OrcaWhirlpool {
    pub fn spot_price(&self) -> f64 {
        let sqrt = self.sqrt_price_x64 as f64 / (1u128 << 64) as f64;
        sqrt * sqrt
    }
}

#[derive(Debug, Clone)]
pub struct OrcaTick {
    pub initialized: bool,
    pub liquidity_net: i128,
    pub liquidity_gross: u128,
}

#[derive(Debug, Clone)]
pub struct OrcaTickArray {
    pub start_tick_index: i32,
    pub whirlpool: Pubkey,
    pub ticks: Vec<OrcaTick>,
}

pub enum OrcaUpdate {
    Whirlpool(OrcaWhirlpool),
    TickArray(OrcaTickArray),
}

pub fn parse_whirlpool(data: &[u8]) -> Option<OrcaWhirlpool> {
    if data.len() < MIN_WHIRLPOOL_LEN {
        return None;
    }
    let read_u16 = |off: usize| u16::from_le_bytes(data[off..off + 2].try_into().unwrap());
    let read_u128 = |off: usize| u128::from_le_bytes(data[off..off + 16].try_into().unwrap());
    let read_i32 = |off: usize| i32::from_le_bytes(data[off..off + 4].try_into().unwrap());
    let read_pk = |off: usize| Pubkey::new_from_array(data[off..off + 32].try_into().unwrap());

    Some(OrcaWhirlpool {
        token_mint_a: read_pk(OFF_MINT_A),
        token_mint_b: read_pk(OFF_MINT_B),
        vault_a: read_pk(OFF_VAULT_A),
        vault_b: read_pk(OFF_VAULT_B),
        liquidity: read_u128(OFF_LIQUIDITY),
        sqrt_price_x64: read_u128(OFF_SQRT_PRICE),
        tick_current_index: read_i32(OFF_TICK_CURRENT),
        tick_spacing: read_u16(OFF_TICK_SPACING),
        fee_rate: read_u16(OFF_FEE_RATE),
    })
}

pub fn parse_tick_array(data: &[u8]) -> Option<OrcaTickArray> {
    if data.len() < MIN_TICK_ARRAY_LEN {
        return None;
    }
    let start_tick_index = i32::from_le_bytes(
        data[OFF_TA_START_INDEX..OFF_TA_START_INDEX + 4]
            .try_into()
            .unwrap(),
    );
    let whirlpool = Pubkey::new_from_array(
        data[OFF_TA_WHIRLPOOL..OFF_TA_WHIRLPOOL + 32]
            .try_into()
            .unwrap(),
    );
    let mut ticks = Vec::with_capacity(TICK_ARRAY_SIZE);
    for i in 0..TICK_ARRAY_SIZE {
        let o = TICKS_OFFSET + i * TICK_BYTE_SIZE;
        if o + TICK_BYTE_SIZE > data.len() {
            break;
        }
        ticks.push(OrcaTick {
            initialized: data[o] != 0,
            liquidity_net: i128::from_le_bytes(data[o + 1..o + 17].try_into().unwrap()),
            liquidity_gross: u128::from_le_bytes(data[o + 17..o + 33].try_into().unwrap()),
        });
    }
    Some(OrcaTickArray {
        start_tick_index,
        whirlpool,
        ticks,
    })
}

pub fn translate_orca(
    account: &SolanaAccount,
) -> Result<Option<OrcaUpdate>, Box<dyn std::error::Error + Send + Sync>> {
    let data = match account.data() {
        Some(d) => d,
        None => return Ok(None),
    };
    if data.len() < 8 {
        return Ok(None);
    }
    let disc: [u8; 8] = data[..8].try_into().unwrap();
    match disc {
        DISC_WHIRLPOOL => Ok(parse_whirlpool(data).map(OrcaUpdate::Whirlpool)),
        DISC_TICK_ARRAY => Ok(parse_tick_array(data).map(OrcaUpdate::TickArray)),
        _ => Ok(None),
    }
}
