#[cfg(feature = "async")]
use catscope_zerohop::store::SolanaAccount;
use solana_sdk::pubkey::Pubkey;

use crate::common::read_pk;

pub const ORCA_WHIRLPOOL_PROGRAM_ID: Pubkey =
    Pubkey::from_str_const("whirLbMiicVdio4qvUfM5KAg6Ct8VwpYzGff3uctyCc");

#[cfg(feature = "async")]
const DISC_WHIRLPOOL: [u8; 8] = [63, 149, 209, 12, 225, 128, 99, 9];
#[cfg(feature = "async")]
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

#[derive(Copy, Clone)]
pub struct OrcaWhirlpool<'a> {
    data: &'a [u8],
}

impl<'a> OrcaWhirlpool<'a> {
    #[inline]
    pub fn token_mint_a(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_MINT_A)
    }
    #[inline]
    pub fn token_mint_b(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_MINT_B)
    }
    #[inline]
    pub fn vault_a(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_VAULT_A)
    }
    #[inline]
    pub fn vault_b(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_VAULT_B)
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
    pub fn tick_current_index(&self) -> i32 {
        i32::from_le_bytes(
            self.data[OFF_TICK_CURRENT..OFF_TICK_CURRENT + 4]
                .try_into()
                .unwrap(),
        )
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
    pub fn fee_rate(&self) -> u16 {
        u16::from_le_bytes(
            self.data[OFF_FEE_RATE..OFF_FEE_RATE + 2]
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

#[derive(Copy, Clone)]
pub struct OrcaTick<'a> {
    data: &'a [u8],
}

impl<'a> OrcaTick<'a> {
    #[inline]
    pub fn initialized(&self) -> bool {
        self.data[0] != 0
    }
    #[inline]
    pub fn liquidity_net(&self) -> i128 {
        i128::from_le_bytes(self.data[1..17].try_into().unwrap())
    }
    #[inline]
    pub fn liquidity_gross(&self) -> u128 {
        u128::from_le_bytes(self.data[17..33].try_into().unwrap())
    }
}

#[derive(Copy, Clone)]
pub struct OrcaTickArray<'a> {
    data: &'a [u8],
}

impl<'a> OrcaTickArray<'a> {
    #[inline]
    pub fn start_tick_index(&self) -> i32 {
        i32::from_le_bytes(
            self.data[OFF_TA_START_INDEX..OFF_TA_START_INDEX + 4]
                .try_into()
                .unwrap(),
        )
    }
    #[inline]
    pub fn whirlpool(&self) -> &'a Pubkey {
        read_pk(self.data, OFF_TA_WHIRLPOOL)
    }

    #[inline]
    pub fn ticks(&self) -> impl Iterator<Item = OrcaTick<'a>> + 'a {
        let data = self.data;
        (0..TICK_ARRAY_SIZE).filter_map(move |i| {
            let o = TICKS_OFFSET + i * TICK_BYTE_SIZE;
            if o + TICK_BYTE_SIZE > data.len() {
                return None;
            }
            Some(OrcaTick {
                data: &data[o..o + TICK_BYTE_SIZE],
            })
        })
    }
}

pub enum OrcaUpdate<'a> {
    Whirlpool(OrcaWhirlpool<'a>),
    TickArray(OrcaTickArray<'a>),
}

pub fn parse_whirlpool(data: &[u8]) -> Option<OrcaWhirlpool<'_>> {
    if data.len() < MIN_WHIRLPOOL_LEN {
        return None;
    }
    Some(OrcaWhirlpool { data })
}

pub fn parse_tick_array(data: &[u8]) -> Option<OrcaTickArray<'_>> {
    if data.len() < MIN_TICK_ARRAY_LEN {
        return None;
    }
    Some(OrcaTickArray { data })
}

#[cfg(feature = "async")]
pub fn translate_orca(
    account: &SolanaAccount,
) -> Result<Option<OrcaUpdate<'_>>, Box<dyn std::error::Error + Send + Sync>> {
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
