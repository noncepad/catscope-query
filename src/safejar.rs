use std::sync::Arc;

use borsh::BorshDeserialize;
use catscope_zerohop::{
    err::CatscopeZerohopError,
    store::{AccountHeader, SolanaAccount},
};
use log::info;
use solana_sdk::pubkey::Pubkey;

use crate::{
    edge::EdgeManager,
    hook::{AccountHook, Graph},
    PROGRAM_SAFEJAR,
};

pub const DISC_CONTROLLER: [u8; 8] = [184, 79, 171, 0, 183, 43, 113, 110];
pub const DISC_DELEGATION: [u8; 8] = [237, 90, 140, 159, 124, 255, 243, 80];
pub const DISC_RULE_ACCUMULATOR: [u8; 8] = [127, 132, 189, 170, 68, 38, 206, 135];
pub const DISC_SPEND_REQUEST: [u8; 8] = [71, 251, 215, 71, 98, 153, 90, 25];

pub const CPU_CREATE_CONTROLLER: u32 = 20_000;
pub const CPU_CONTROLLER_CLOSE: u32 = 16_000;
pub const CPU_DELEGATION_CREATE: u32 = 30_000;
pub const CPU_DELEGATION_CLOSE: u32 = 30_000;
pub const PRIORITY_DELEGATION_CREATE: u64 = 15_000;

#[derive(BorshDeserialize, Debug, Clone)]
pub struct Controller {
    pub bump: u8,
    pub owner: [u8; 32],
    pub rules: [u8; 32],
    pub delegation_count: u32,
}

#[derive(BorshDeserialize, Debug, Clone)]
pub struct SpendStateSlot {
    pub mint: [u8; 32],
    pub index: u64,
    pub last_spend: u64,
    pub last_slot: u64,
    pub generic_score: u8,
}

#[derive(BorshDeserialize, Debug, Clone)]
pub struct SpendState {
    pub list: Vec<SpendStateSlot>,
}

#[derive(BorshDeserialize, Debug, Clone)]
pub struct Delegation {
    pub bump: u8,
    pub controller: [u8; 32],
    pub rule_set_count: u8,
    pub rule_set_hash: [u8; 32],
    pub state: SpendState,
    pub requested_slot: u64,
}

#[derive(BorshDeserialize, Debug, Clone)]
pub struct RuleAccumulator {
    pub controller: [u8; 32],
    pub linker: [u8; 32],
    pub index: u8,
    pub count: u8,
    pub hash: [u8; 32],
}

#[derive(BorshDeserialize, Debug, Clone)]
pub struct TransferContext {
    pub program_id: [u8; 32],
    pub linker: [u8; 32],
    pub source_vault: [u8; 32],
    pub destination_vault: [u8; 32],
    pub mint: [u8; 32],
    pub amount: u64,
    pub slot: u64,
    pub is_sweep: bool,
}

#[derive(BorshDeserialize, Debug, Clone)]
pub struct SpendRequest {
    pub delegation: [u8; 32],
    pub state: SpendState,
    pub context: TransferContext,
    pub result: u64,
    pub index: u8,
    pub count: u8,
    pub tree: Vec<u8>,
    pub hash: [u8; 32],
}

pub enum SafejarUpdate {
    Jar(Controller),
    Delegation(Delegation),
    SpendRequest(SpendRequest),
}

pub fn translate_safejar(
    account: &SolanaAccount,
) -> Result<Option<SafejarUpdate>, Box<dyn std::error::Error + Send + Sync>> {
    let _ = account.header();
    let data = match account.data() {
        Some(d) => d,
        None => return Ok(None),
    };
    if data.len() < 8 {
        return Ok(None);
    }
    let disc: [u8; 8] = data[..8].try_into().unwrap();
    let body = &data[8..];
    match disc {
        DISC_CONTROLLER => {
            info!("parse controller {}", body.len());
            // size_of::<Controller>() adds 3 bytes of alignment padding before
            // delegation_count (u32), so the on-chain body is 72 bytes but Borsh
            // only writes 69. Use deserialize instead of try_from_slice to allow
            // the trailing bytes.
            let d = Controller::deserialize(&mut &*body)?;
            Ok(Some(SafejarUpdate::Jar(d)))
        }
        DISC_DELEGATION => {
            info!("parse delegation {}", body.len());
            let d = Delegation::try_from_slice(body)?;
            Ok(Some(SafejarUpdate::Delegation(d)))
        }
        DISC_SPEND_REQUEST => {
            info!("parse spend request");
            let d = SpendRequest::try_from_slice(body)?;
            Ok(Some(SafejarUpdate::SpendRequest(d)))
        }
        _ => Ok(None),
    }
}

pub fn jar_id(owner: Pubkey) -> Pubkey {
    let (key, _bump) =
        Pubkey::find_program_address(&[b"controller", owner.as_ref()], &crate::PROGRAM_SAFEJAR);
    key
}

pub fn delegation_id_with_bump(jar_id: Pubkey, rule_set_hash: [u8; 32]) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"delegation", jar_id.as_ref(), &rule_set_hash],
        &crate::PROGRAM_SAFEJAR,
    )
}

pub fn delegation_id(jar_id: Pubkey, rule_set_hash: [u8; 32]) -> Pubkey {
    delegation_id_with_bump(jar_id, rule_set_hash).0
}
