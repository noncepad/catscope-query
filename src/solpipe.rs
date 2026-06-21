use borsh::BorshDeserialize;
use catscope_zerohop::store::{AccountHeader, SolanaAccount};
use solana_sdk::pubkey::Pubkey;

use crate::{hook::AccountHook, PROGRAM_SOLPIPE};

pub const DISC_AGENT: [u8; 8] = [47, 166, 112, 147, 155, 197, 86, 7];
pub const DISC_BID_LIST: [u8; 8] = [233, 127, 13, 29, 123, 209, 192, 79];
pub const DISC_BID_RECEIPT: [u8; 8] = [186, 150, 141, 135, 59, 122, 39, 99];
pub const DISC_CONTROLLER: [u8; 8] = [184, 79, 171, 0, 183, 43, 113, 110];
pub const DISC_CONTROLLER_API: [u8; 8] = [224, 136, 168, 42, 53, 0, 84, 163];
pub const DISC_PAYOUT: [u8; 8] = [69, 45, 245, 131, 218, 101, 158, 228];
pub const DISC_PERIOD_RING: [u8; 8] = [61, 191, 59, 143, 226, 235, 104, 26];
pub const DISC_PIPELINE: [u8; 8] = [30, 82, 16, 218, 196, 77, 115, 224];
pub const DISC_PROTOCOL: [u8; 8] = [45, 39, 101, 43, 115, 72, 131, 40];
pub const DISC_REFUNDS: [u8; 8] = [169, 83, 174, 99, 135, 161, 12, 150];

#[derive(BorshDeserialize, Debug, Clone)]
pub struct Agent {
    pub bump: u8,
    pub controller: [u8; 32],
    pub authorizer: [u8; 32],
    pub index: u64,
    pub extra1: u64,
    pub extra2: u64,
    pub extra3: u64,
    pub vault: [u8; 32],
}

#[derive(BorshDeserialize, Debug, Clone)]
pub struct Bid {
    pub is_blank: bool,
    pub bidder: [u8; 32],
    pub deposit: u64,
}

#[derive(BorshDeserialize, Debug, Clone)]
pub struct BidList {
    pub bidding_finished: bool,
    pub payout: [u8; 32],
    pub book: Vec<Bid>,
    pub total_deposits: u64,
}

#[derive(BorshDeserialize, Debug, Clone)]
pub struct BidReceipt {
    pub bidder: [u8; 32],
    pub payout: [u8; 32],
    pub msg_count: u32,
    pub bidder_signed: u32,
    pub bump: u8,
    pub last_tx: [u8; 32],
    pub tx_sent_merkleroot: [u8; 32],
    pub tx_sent: u32,
}

#[derive(BorshDeserialize, Debug, Clone)]
pub struct Controller {
    pub controller_bump: u8,
    pub admin: [u8; 32],
    pub crank_authority: [u8; 32],
    pub api_hash: [u8; 32],
    pub controller_fee: [u64; 2],
    pub pc_vault: [u8; 32],
    pub pc_mint: [u8; 32],
    pub index: u64,
}

#[derive(BorshDeserialize, Debug, Clone)]
pub struct ControllerApi {
    pub bump: u8,
    pub controller: [u8; 32],
    pub data_hash: [u8; 32],
    pub data_size: u16,
    pub data: Vec<u8>,
}

#[derive(BorshDeserialize, Debug, Clone)]
pub struct Period {
    pub is_blank: bool,
    pub bandwidth_allotment: u16,
    pub withhold: u16,
    pub start: u64,
    pub length: u64,
}

#[derive(BorshDeserialize, Debug, Clone)]
pub struct Payout {
    pub tick_size: u16,
    pub bids: [u8; 32],
    pub pipeline: [u8; 32],
    pub period: Period,
    pub controller_fee: [u64; 2],
    pub crank_fee: [u64; 2],
    pub validator_payout_share: [u64; 2],
    pub controller_revenue: u64,
    pub validator_revenue: u64,
    pub validator_withdrawn: u64,
    pub staker_revenue: u64,
    pub staker_withdrawn: u64,
    pub staker_count: u32,
    pub total_tx_count: u32,
    pub total_stake: u64,
    pub validator_count: u32,
    pub bid_receipt_count: u32,
}

#[derive(BorshDeserialize, Debug, Clone)]
pub struct PeriodWithPayout {
    pub period: Period,
    pub payout: [u8; 32],
}

#[derive(BorshDeserialize, Debug, Clone)]
pub struct PeriodRing {
    pub pipeline: [u8; 32],
    pub ring: Vec<PeriodWithPayout>,
    pub start: u16,
    pub length: u16,
}

#[derive(BorshDeserialize, Debug, Clone)]
pub struct Pipeline {
    pub controller: [u8; 32],
    pub pc_vault: [u8; 32],
    pub tick_size: u16,
    pub admin: [u8; 32],
    pub crank_fee_rate: [u64; 2],
    pub periods: [u8; 32],
    pub validator_payout_share: [u64; 2],
    pub receipt_scoop_delay: u8,
    pub bandwidth_allotment: u16,
    pub withdraw_balance: u64,
    pub refunds: [u8; 32],
    pub bump: u8,
}

#[derive(BorshDeserialize, Debug, Clone)]
pub struct Protocol {
    pub bump: u8,
    pub admin: [u8; 32],
    pub fee: [u64; 2],
}

#[derive(BorshDeserialize, Debug, Clone)]
pub struct Claim {
    pub bidder: [u8; 32],
    pub balance: u64,
}

#[derive(BorshDeserialize, Debug, Clone)]
pub struct Refunds {
    pub pipeline: [u8; 32],
    pub refunds: Vec<Claim>,
}

pub trait SolpipeHook {
    fn on_market(&mut self, header: &AccountHeader, data: Controller);
    fn on_pipeline(&mut self, header: &AccountHeader, data: Pipeline);
    fn on_payout(&mut self, header: &AccountHeader, data: Payout);
    fn on_agent(&mut self, header: &AccountHeader, data: Agent);
    fn on_refund(&mut self, header: &AccountHeader, data: Refunds);
    fn on_controller_api(&mut self, header: &AccountHeader, data: ControllerApi);
    fn on_period_ring(&mut self, header: &AccountHeader, data: PeriodRing);
    fn on_bid_list(&mut self, header: &AccountHeader, data: BidList);
}

pub enum SolpipeUpdate {
    Market(Controller),
    Pipeline(Pipeline),
    Payout(Payout),
    Agent(Agent),
    Refunds(Refunds),
    ControllerApi(ControllerApi),
    PeriodRing(PeriodRing),
    BidList(BidList),
}

pub fn translate_solpipe(
    account: &SolanaAccount,
) -> Result<Option<SolpipeUpdate>, Box<dyn std::error::Error + Send + Sync>> {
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
        DISC_AGENT => {
            let d = Agent::try_from_slice(body)?;
            Ok(Some(SolpipeUpdate::Agent(d)))
        }
        DISC_BID_LIST => {
            let d = BidList::try_from_slice(body)?;
            Ok(Some(SolpipeUpdate::BidList(d)))
        }
        DISC_CONTROLLER => {
            let d = Controller::try_from_slice(body)?;
            Ok(Some(SolpipeUpdate::Market(d)))
        }
        DISC_CONTROLLER_API => {
            let d = ControllerApi::try_from_slice(body)?;
            Ok(Some(SolpipeUpdate::ControllerApi(d)))
        }
        DISC_PAYOUT => {
            let d = Payout::try_from_slice(body)?;
            Ok(Some(SolpipeUpdate::Payout(d)))
        }
        DISC_PERIOD_RING => {
            let d = PeriodRing::try_from_slice(body)?;
            Ok(Some(SolpipeUpdate::PeriodRing(d)))
        }
        DISC_PIPELINE => {
            let d = Pipeline::try_from_slice(body)?;
            Ok(Some(SolpipeUpdate::Pipeline(d)))
        }
        DISC_REFUNDS => {
            let d = Refunds::try_from_slice(body)?;
            Ok(Some(SolpipeUpdate::Refunds(d)))
        }
        _ => Ok(None),
    }
}

pub fn market_id(api_hash: [u8; 32]) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"controller", &api_hash], &crate::PROGRAM_SOLPIPE)
}

pub fn market_api_id(controller_id: Pubkey) -> Pubkey {
    let (key, _bump) =
        Pubkey::find_program_address(&[b"api", controller_id.as_ref()], &crate::PROGRAM_SOLPIPE);
    key
}

pub fn agent_id(authorizer: Pubkey) -> Pubkey {
    let (key, _bump) =
        Pubkey::find_program_address(&[b"agent", authorizer.as_ref()], &crate::PROGRAM_SOLPIPE);
    key
}

pub fn pipeline_id(controller_id: Pubkey, admin: Pubkey) -> Pubkey {
    let (key, _bump) = Pubkey::find_program_address(
        &[b"pipeline", controller_id.as_ref(), admin.as_ref()],
        &crate::PROGRAM_SOLPIPE,
    );
    key
}

pub fn bidder_holder_id(agent_id: Pubkey) -> Pubkey {
    let (key, _bump) =
        Pubkey::find_program_address(&[b"bidv2", agent_id.as_ref()], &crate::PROGRAM_SOLPIPE_UTIL);
    key
}
