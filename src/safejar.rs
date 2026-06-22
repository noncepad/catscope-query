#[cfg(feature = "async")]
use catscope_zerohop::store::SolanaAccount;
#[cfg(feature = "async")]
use log::info;
use solana_sdk::pubkey::Pubkey;

use crate::common::read_pk;

pub const DISC_CONTROLLER: [u8; 8] = [184, 79, 171, 0, 183, 43, 113, 110];
pub const DISC_DELEGATION: [u8; 8] = [237, 90, 140, 159, 124, 255, 243, 80];
pub const DISC_RULE_ACCUMULATOR: [u8; 8] = [127, 132, 189, 170, 68, 38, 206, 135];
pub const DISC_SPEND_REQUEST: [u8; 8] = [71, 251, 215, 71, 98, 153, 90, 25];

pub const CPU_CREATE_CONTROLLER: u32 = 20_000;
pub const CPU_CONTROLLER_CLOSE: u32 = 16_000;
pub const CPU_DELEGATION_CREATE: u32 = 30_000;
pub const CPU_DELEGATION_CLOSE: u32 = 30_000;
pub const PRIORITY_DELEGATION_CREATE: u64 = 15_000;

// Controller body: bump(1) + owner(32) + rules(32) + delegation_count(4) = 69 bytes
const MIN_CONTROLLER_LEN: usize = 69;

#[derive(Copy, Clone)]
pub struct Controller<'a> {
    data: &'a [u8],
}

impl<'a> Controller<'a> {
    #[inline] pub fn bump(&self) -> u8 { self.data[0] }
    #[inline] pub fn owner(&self) -> &'a Pubkey { read_pk(self.data, 1) }
    #[inline] pub fn rules(&self) -> &'a Pubkey { read_pk(self.data, 33) }
    #[inline] pub fn delegation_count(&self) -> u32 {
        u32::from_le_bytes(self.data[65..69].try_into().unwrap())
    }
}

// SpendStateSlot: mint(32) + index(8) + last_spend(8) + last_slot(8) + generic_score(1) = 57 bytes
const SPEND_STATE_SLOT_SIZE: usize = 57;

#[derive(Copy, Clone)]
pub struct SpendStateSlot<'a> {
    data: &'a [u8],
}

impl<'a> SpendStateSlot<'a> {
    #[inline] pub fn mint(&self) -> &'a Pubkey { read_pk(self.data, 0) }
    #[inline] pub fn index(&self) -> u64 { u64::from_le_bytes(self.data[32..40].try_into().unwrap()) }
    #[inline] pub fn last_spend(&self) -> u64 { u64::from_le_bytes(self.data[40..48].try_into().unwrap()) }
    #[inline] pub fn last_slot(&self) -> u64 { u64::from_le_bytes(self.data[48..56].try_into().unwrap()) }
    #[inline] pub fn generic_score(&self) -> u8 { self.data[56] }
}

// SpendState: Borsh Vec prefix (4 bytes LE) + n * SpendStateSlot
#[derive(Copy, Clone)]
pub struct SpendState<'a> {
    data: &'a [u8],
}

impl<'a> SpendState<'a> {
    #[inline]
    pub fn len(&self) -> usize {
        u32::from_le_bytes(self.data[..4].try_into().unwrap()) as usize
    }
    #[inline] pub fn is_empty(&self) -> bool { self.len() == 0 }
    #[inline]
    pub fn get(&self, i: usize) -> Option<SpendStateSlot<'a>> {
        if i >= self.len() { return None; }
        let off = 4 + i * SPEND_STATE_SLOT_SIZE;
        Some(SpendStateSlot { data: &self.data[off..off + SPEND_STATE_SLOT_SIZE] })
    }
    #[inline]
    pub fn iter(&self) -> impl Iterator<Item = SpendStateSlot<'a>> + 'a {
        let data = self.data;
        let n = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
        (0..n).map(move |i| {
            let off = 4 + i * SPEND_STATE_SLOT_SIZE;
            SpendStateSlot { data: &data[off..off + SPEND_STATE_SLOT_SIZE] }
        })
    }
    fn wire_size(&self) -> usize { 4 + self.len() * SPEND_STATE_SLOT_SIZE }
}

// Delegation body: bump(1) + controller(32) + rule_set_count(1) + rule_set_hash(32)
//                  + state(4+n*57) + requested_slot(8)
// Minimum (empty state): 1+32+1+32+4+8 = 78 bytes
const MIN_DELEGATION_LEN: usize = 78;

#[derive(Copy, Clone)]
pub struct Delegation<'a> {
    data: &'a [u8],
}

impl<'a> Delegation<'a> {
    #[inline] pub fn bump(&self) -> u8 { self.data[0] }
    #[inline] pub fn controller(&self) -> &'a Pubkey { read_pk(self.data, 1) }
    #[inline] pub fn rule_set_count(&self) -> u8 { self.data[33] }
    #[inline] pub fn rule_set_hash(&self) -> &'a Pubkey { read_pk(self.data, 34) }
    #[inline] pub fn state(&self) -> SpendState<'a> { SpendState { data: &self.data[66..] } }
    #[inline] pub fn requested_slot(&self) -> u64 {
        let off = 66 + self.state().wire_size();
        u64::from_le_bytes(self.data[off..off + 8].try_into().unwrap())
    }
}

// RuleAccumulator body: controller(32) + linker(32) + index(1) + count(1) + hash(32) = 98 bytes
const MIN_RULE_ACCUMULATOR_LEN: usize = 98;

#[derive(Copy, Clone)]
pub struct RuleAccumulator<'a> {
    data: &'a [u8],
}

impl<'a> RuleAccumulator<'a> {
    #[inline] pub fn controller(&self) -> &'a Pubkey { read_pk(self.data, 0) }
    #[inline] pub fn linker(&self) -> &'a Pubkey { read_pk(self.data, 32) }
    #[inline] pub fn index(&self) -> u8 { self.data[64] }
    #[inline] pub fn count(&self) -> u8 { self.data[65] }
    #[inline] pub fn hash(&self) -> &'a Pubkey { read_pk(self.data, 66) }
}

// TransferContext: program_id(32) + linker(32) + source_vault(32) + destination_vault(32)
//                 + mint(32) + amount(8) + slot(8) + is_sweep(1) = 177 bytes
const TRANSFER_CONTEXT_SIZE: usize = 177;

#[derive(Copy, Clone)]
pub struct TransferContext<'a> {
    data: &'a [u8],
}

impl<'a> TransferContext<'a> {
    #[inline] pub fn program_id(&self) -> &'a Pubkey { read_pk(self.data, 0) }
    #[inline] pub fn linker(&self) -> &'a Pubkey { read_pk(self.data, 32) }
    #[inline] pub fn source_vault(&self) -> &'a Pubkey { read_pk(self.data, 64) }
    #[inline] pub fn destination_vault(&self) -> &'a Pubkey { read_pk(self.data, 96) }
    #[inline] pub fn mint(&self) -> &'a Pubkey { read_pk(self.data, 128) }
    #[inline] pub fn amount(&self) -> u64 { u64::from_le_bytes(self.data[160..168].try_into().unwrap()) }
    #[inline] pub fn slot(&self) -> u64 { u64::from_le_bytes(self.data[168..176].try_into().unwrap()) }
    #[inline] pub fn is_sweep(&self) -> bool { self.data[176] != 0 }
}

// SpendRequest body: delegation(32) + state(4+n*57) + context(177)
//                    + result(8) + index(1) + count(1) + tree(4+m) + hash(32)
#[derive(Copy, Clone)]
pub struct SpendRequest<'a> {
    data: &'a [u8],
}

impl<'a> SpendRequest<'a> {
    #[inline] pub fn delegation(&self) -> &'a Pubkey { read_pk(self.data, 0) }
    #[inline] pub fn state(&self) -> SpendState<'a> { SpendState { data: &self.data[32..] } }
    fn post_state_off(&self) -> usize { 32 + self.state().wire_size() }
    #[inline] pub fn context(&self) -> TransferContext<'a> {
        let off = self.post_state_off();
        TransferContext { data: &self.data[off..off + TRANSFER_CONTEXT_SIZE] }
    }
    #[inline] pub fn result(&self) -> u64 {
        let off = self.post_state_off() + TRANSFER_CONTEXT_SIZE;
        u64::from_le_bytes(self.data[off..off + 8].try_into().unwrap())
    }
    #[inline] pub fn index(&self) -> u8 { self.data[self.post_state_off() + TRANSFER_CONTEXT_SIZE + 8] }
    #[inline] pub fn count(&self) -> u8 { self.data[self.post_state_off() + TRANSFER_CONTEXT_SIZE + 9] }
    fn tree_off(&self) -> usize { self.post_state_off() + TRANSFER_CONTEXT_SIZE + 10 }
    #[inline] pub fn tree(&self) -> &'a [u8] {
        let off = self.tree_off();
        let len = u32::from_le_bytes(self.data[off..off + 4].try_into().unwrap()) as usize;
        &self.data[off + 4..off + 4 + len]
    }
    #[inline] pub fn hash(&self) -> &'a Pubkey {
        let off = self.tree_off();
        let tree_len = u32::from_le_bytes(self.data[off..off + 4].try_into().unwrap()) as usize;
        read_pk(self.data, off + 4 + tree_len)
    }
}

pub enum SafejarUpdate<'a> {
    Jar(Controller<'a>),
    Delegation(Delegation<'a>),
    SpendRequest(SpendRequest<'a>),
}

pub fn parse_controller(body: &[u8]) -> Option<Controller<'_>> {
    if body.len() < MIN_CONTROLLER_LEN { return None; }
    Some(Controller { data: body })
}

pub fn parse_delegation(body: &[u8]) -> Option<Delegation<'_>> {
    if body.len() < MIN_DELEGATION_LEN { return None; }
    Some(Delegation { data: body })
}

pub fn parse_rule_accumulator(body: &[u8]) -> Option<RuleAccumulator<'_>> {
    if body.len() < MIN_RULE_ACCUMULATOR_LEN { return None; }
    Some(RuleAccumulator { data: body })
}

pub fn parse_spend_request(body: &[u8]) -> Option<SpendRequest<'_>> {
    // minimum: delegation(32) + state_len prefix(4)
    if body.len() < 36 { return None; }
    Some(SpendRequest { data: body })
}

#[cfg(feature = "async")]
pub fn translate_safejar(
    account: &SolanaAccount,
) -> Result<Option<SafejarUpdate<'_>>, Box<dyn std::error::Error + Send + Sync>> {
    let data = match account.data() {
        Some(d) => d,
        None => return Ok(None),
    };
    if data.len() < 8 { return Ok(None); }
    let disc: [u8; 8] = data[..8].try_into().unwrap();
    let body = &data[8..];
    match disc {
        DISC_CONTROLLER => {
            info!("parse controller {}", body.len());
            Ok(parse_controller(body).map(SafejarUpdate::Jar))
        }
        DISC_DELEGATION => {
            info!("parse delegation {}", body.len());
            Ok(parse_delegation(body).map(SafejarUpdate::Delegation))
        }
        DISC_SPEND_REQUEST => {
            info!("parse spend request {}", body.len());
            Ok(parse_spend_request(body).map(SafejarUpdate::SpendRequest))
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
