#[cfg(feature = "async")]
use catscope_zerohop::store::SolanaAccount;
use solana_sdk::pubkey::Pubkey;

use crate::common::read_pk;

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

// ── Agent (129 bytes) ────────────────────────────────────────────────────────
// bump(1) + controller(32) + authorizer(32) + index(8) + extra1(8)
// + extra2(8) + extra3(8) + vault(32) = 129
const MIN_AGENT_LEN: usize = 129;

#[derive(Copy, Clone)]
pub struct Agent<'a> {
    data: &'a [u8],
}

impl<'a> Agent<'a> {
    #[inline] pub fn bump(&self) -> u8 { self.data[0] }
    #[inline] pub fn controller(&self) -> &'a Pubkey { read_pk(self.data, 1) }
    #[inline] pub fn authorizer(&self) -> &'a Pubkey { read_pk(self.data, 33) }
    #[inline] pub fn index(&self) -> u64 { u64::from_le_bytes(self.data[65..73].try_into().unwrap()) }
    #[inline] pub fn extra1(&self) -> u64 { u64::from_le_bytes(self.data[73..81].try_into().unwrap()) }
    #[inline] pub fn extra2(&self) -> u64 { u64::from_le_bytes(self.data[81..89].try_into().unwrap()) }
    #[inline] pub fn extra3(&self) -> u64 { u64::from_le_bytes(self.data[89..97].try_into().unwrap()) }
    #[inline] pub fn vault(&self) -> &'a Pubkey { read_pk(self.data, 97) }
}

// ── Bid (41 bytes per entry) ─────────────────────────────────────────────────
// is_blank(1) + bidder(32) + deposit(8) = 41
const BID_SIZE: usize = 41;

#[derive(Copy, Clone)]
pub struct Bid<'a> {
    data: &'a [u8],
}

impl<'a> Bid<'a> {
    #[inline] pub fn is_blank(&self) -> bool { self.data[0] != 0 }
    #[inline] pub fn bidder(&self) -> &'a Pubkey { read_pk(self.data, 1) }
    #[inline] pub fn deposit(&self) -> u64 { u64::from_le_bytes(self.data[33..41].try_into().unwrap()) }
}

// ── BidList (variable) ───────────────────────────────────────────────────────
// bidding_finished(1) + payout(32) + book(4+n*41) + total_deposits(8)
// Minimum (empty book): 45
const MIN_BID_LIST_LEN: usize = 45;

#[derive(Copy, Clone)]
pub struct BidList<'a> {
    data: &'a [u8],
}

impl<'a> BidList<'a> {
    #[inline] pub fn bidding_finished(&self) -> bool { self.data[0] != 0 }
    #[inline] pub fn payout(&self) -> &'a Pubkey { read_pk(self.data, 1) }
    #[inline] pub fn book_len(&self) -> usize {
        u32::from_le_bytes(self.data[33..37].try_into().unwrap()) as usize
    }
    #[inline] pub fn book_get(&self, i: usize) -> Option<Bid<'a>> {
        if i >= self.book_len() { return None; }
        let off = 37 + i * BID_SIZE;
        Some(Bid { data: &self.data[off..off + BID_SIZE] })
    }
    #[inline] pub fn book_iter(&self) -> impl Iterator<Item = Bid<'a>> + 'a {
        let data = self.data;
        let n = u32::from_le_bytes(data[33..37].try_into().unwrap()) as usize;
        (0..n).map(move |i| {
            let off = 37 + i * BID_SIZE;
            Bid { data: &data[off..off + BID_SIZE] }
        })
    }
    #[inline] pub fn total_deposits(&self) -> u64 {
        let off = 37 + self.book_len() * BID_SIZE;
        u64::from_le_bytes(self.data[off..off + 8].try_into().unwrap())
    }
}

// ── BidReceipt (141 bytes) ───────────────────────────────────────────────────
// bidder(32) + payout(32) + msg_count(4) + bidder_signed(4) + bump(1)
// + last_tx(32) + tx_sent_merkleroot(32) + tx_sent(4) = 141
const MIN_BID_RECEIPT_LEN: usize = 141;

#[derive(Copy, Clone)]
pub struct BidReceipt<'a> {
    data: &'a [u8],
}

impl<'a> BidReceipt<'a> {
    #[inline] pub fn bidder(&self) -> &'a Pubkey { read_pk(self.data, 0) }
    #[inline] pub fn payout(&self) -> &'a Pubkey { read_pk(self.data, 32) }
    #[inline] pub fn msg_count(&self) -> u32 { u32::from_le_bytes(self.data[64..68].try_into().unwrap()) }
    #[inline] pub fn bidder_signed(&self) -> u32 { u32::from_le_bytes(self.data[68..72].try_into().unwrap()) }
    #[inline] pub fn bump(&self) -> u8 { self.data[72] }
    #[inline] pub fn last_tx(&self) -> &'a Pubkey { read_pk(self.data, 73) }
    #[inline] pub fn tx_sent_merkleroot(&self) -> &'a Pubkey { read_pk(self.data, 105) }
    #[inline] pub fn tx_sent(&self) -> u32 { u32::from_le_bytes(self.data[137..141].try_into().unwrap()) }
}

// ── Controller (185 bytes) ───────────────────────────────────────────────────
// controller_bump(1) + admin(32) + crank_authority(32) + api_hash(32)
// + controller_fee([u64;2]=16) + pc_vault(32) + pc_mint(32) + index(8) = 185
const MIN_CONTROLLER_LEN: usize = 185;

#[derive(Copy, Clone)]
pub struct Controller<'a> {
    data: &'a [u8],
}

impl<'a> Controller<'a> {
    #[inline] pub fn controller_bump(&self) -> u8 { self.data[0] }
    #[inline] pub fn admin(&self) -> &'a Pubkey { read_pk(self.data, 1) }
    #[inline] pub fn crank_authority(&self) -> &'a Pubkey { read_pk(self.data, 33) }
    #[inline] pub fn api_hash(&self) -> &'a Pubkey { read_pk(self.data, 65) }
    #[inline] pub fn controller_fee(&self) -> (u64, u64) {
        (
            u64::from_le_bytes(self.data[97..105].try_into().unwrap()),
            u64::from_le_bytes(self.data[105..113].try_into().unwrap()),
        )
    }
    #[inline] pub fn pc_vault(&self) -> &'a Pubkey { read_pk(self.data, 113) }
    #[inline] pub fn pc_mint(&self) -> &'a Pubkey { read_pk(self.data, 145) }
    #[inline] pub fn index(&self) -> u64 { u64::from_le_bytes(self.data[177..185].try_into().unwrap()) }
}

// ── ControllerApi (variable) ─────────────────────────────────────────────────
// bump(1) + controller(32) + data_hash(32) + data_size(2) + data(4+n) = 71+n
// Minimum (empty data): 71
const MIN_CONTROLLER_API_LEN: usize = 71;

#[derive(Copy, Clone)]
pub struct ControllerApi<'a> {
    data: &'a [u8],
}

impl<'a> ControllerApi<'a> {
    #[inline] pub fn bump(&self) -> u8 { self.data[0] }
    #[inline] pub fn controller(&self) -> &'a Pubkey { read_pk(self.data, 1) }
    #[inline] pub fn data_hash(&self) -> &'a Pubkey { read_pk(self.data, 33) }
    #[inline] pub fn data_size(&self) -> u16 { u16::from_le_bytes(self.data[65..67].try_into().unwrap()) }
    #[inline] pub fn data(&self) -> &'a [u8] {
        let len = u32::from_le_bytes(self.data[67..71].try_into().unwrap()) as usize;
        &self.data[71..71 + len]
    }
}

// ── Period (21 bytes, embedded) ──────────────────────────────────────────────
// is_blank(1) + bandwidth_allotment(2) + withhold(2) + start(8) + length(8) = 21
pub const PERIOD_SIZE: usize = 21;

#[derive(Copy, Clone)]
pub struct Period<'a> {
    data: &'a [u8],
}

impl<'a> Period<'a> {
    #[inline] pub fn is_blank(&self) -> bool { self.data[0] != 0 }
    #[inline] pub fn bandwidth_allotment(&self) -> u16 { u16::from_le_bytes(self.data[1..3].try_into().unwrap()) }
    #[inline] pub fn withhold(&self) -> u16 { u16::from_le_bytes(self.data[3..5].try_into().unwrap()) }
    #[inline] pub fn start(&self) -> u64 { u64::from_le_bytes(self.data[5..13].try_into().unwrap()) }
    #[inline] pub fn length(&self) -> u64 { u64::from_le_bytes(self.data[13..21].try_into().unwrap()) }
}

// ── Payout (199 bytes) ───────────────────────────────────────────────────────
// tick_size(2) + bids(32) + pipeline(32) + period(21)
// + controller_fee(16) + crank_fee(16) + validator_payout_share(16)
// + controller_revenue(8) + validator_revenue(8) + validator_withdrawn(8)
// + staker_revenue(8) + staker_withdrawn(8)
// + staker_count(4) + total_tx_count(4) + total_stake(8)
// + validator_count(4) + bid_receipt_count(4) = 199
const MIN_PAYOUT_LEN: usize = 199;

#[derive(Copy, Clone)]
pub struct Payout<'a> {
    data: &'a [u8],
}

impl<'a> Payout<'a> {
    #[inline] pub fn tick_size(&self) -> u16 { u16::from_le_bytes(self.data[0..2].try_into().unwrap()) }
    #[inline] pub fn bids(&self) -> &'a Pubkey { read_pk(self.data, 2) }
    #[inline] pub fn pipeline(&self) -> &'a Pubkey { read_pk(self.data, 34) }
    #[inline] pub fn period(&self) -> Period<'a> { Period { data: &self.data[66..87] } }
    #[inline] pub fn controller_fee(&self) -> (u64, u64) {
        (
            u64::from_le_bytes(self.data[87..95].try_into().unwrap()),
            u64::from_le_bytes(self.data[95..103].try_into().unwrap()),
        )
    }
    #[inline] pub fn crank_fee(&self) -> (u64, u64) {
        (
            u64::from_le_bytes(self.data[103..111].try_into().unwrap()),
            u64::from_le_bytes(self.data[111..119].try_into().unwrap()),
        )
    }
    #[inline] pub fn validator_payout_share(&self) -> (u64, u64) {
        (
            u64::from_le_bytes(self.data[119..127].try_into().unwrap()),
            u64::from_le_bytes(self.data[127..135].try_into().unwrap()),
        )
    }
    #[inline] pub fn controller_revenue(&self) -> u64 { u64::from_le_bytes(self.data[135..143].try_into().unwrap()) }
    #[inline] pub fn validator_revenue(&self) -> u64 { u64::from_le_bytes(self.data[143..151].try_into().unwrap()) }
    #[inline] pub fn validator_withdrawn(&self) -> u64 { u64::from_le_bytes(self.data[151..159].try_into().unwrap()) }
    #[inline] pub fn staker_revenue(&self) -> u64 { u64::from_le_bytes(self.data[159..167].try_into().unwrap()) }
    #[inline] pub fn staker_withdrawn(&self) -> u64 { u64::from_le_bytes(self.data[167..175].try_into().unwrap()) }
    #[inline] pub fn staker_count(&self) -> u32 { u32::from_le_bytes(self.data[175..179].try_into().unwrap()) }
    #[inline] pub fn total_tx_count(&self) -> u32 { u32::from_le_bytes(self.data[179..183].try_into().unwrap()) }
    #[inline] pub fn total_stake(&self) -> u64 { u64::from_le_bytes(self.data[183..191].try_into().unwrap()) }
    #[inline] pub fn validator_count(&self) -> u32 { u32::from_le_bytes(self.data[191..195].try_into().unwrap()) }
    #[inline] pub fn bid_receipt_count(&self) -> u32 { u32::from_le_bytes(self.data[195..199].try_into().unwrap()) }
}

// ── PeriodWithPayout (53 bytes per entry) ────────────────────────────────────
// period(21) + payout(32) = 53
const PERIOD_WITH_PAYOUT_SIZE: usize = 53;

#[derive(Copy, Clone)]
pub struct PeriodWithPayout<'a> {
    data: &'a [u8],
}

impl<'a> PeriodWithPayout<'a> {
    #[inline] pub fn period(&self) -> Period<'a> { Period { data: &self.data[0..PERIOD_SIZE] } }
    #[inline] pub fn payout(&self) -> &'a Pubkey { read_pk(self.data, PERIOD_SIZE) }
}

// ── PeriodRing (variable) ─────────────────────────────────────────────────────
// pipeline(32) + ring(4+n*53) + start(2) + length(2)
// Minimum (empty ring): 40
const MIN_PERIOD_RING_LEN: usize = 40;

#[derive(Copy, Clone)]
pub struct PeriodRing<'a> {
    data: &'a [u8],
}

impl<'a> PeriodRing<'a> {
    #[inline] pub fn pipeline(&self) -> &'a Pubkey { read_pk(self.data, 0) }
    #[inline] pub fn ring_len(&self) -> usize {
        u32::from_le_bytes(self.data[32..36].try_into().unwrap()) as usize
    }
    #[inline] pub fn ring_get(&self, i: usize) -> Option<PeriodWithPayout<'a>> {
        if i >= self.ring_len() { return None; }
        let off = 36 + i * PERIOD_WITH_PAYOUT_SIZE;
        Some(PeriodWithPayout { data: &self.data[off..off + PERIOD_WITH_PAYOUT_SIZE] })
    }
    #[inline] pub fn ring_iter(&self) -> impl Iterator<Item = PeriodWithPayout<'a>> + 'a {
        let data = self.data;
        let n = u32::from_le_bytes(data[32..36].try_into().unwrap()) as usize;
        (0..n).map(move |i| {
            let off = 36 + i * PERIOD_WITH_PAYOUT_SIZE;
            PeriodWithPayout { data: &data[off..off + PERIOD_WITH_PAYOUT_SIZE] }
        })
    }
    fn post_ring_off(&self) -> usize { 36 + self.ring_len() * PERIOD_WITH_PAYOUT_SIZE }
    #[inline] pub fn start(&self) -> u16 {
        let off = self.post_ring_off();
        u16::from_le_bytes(self.data[off..off + 2].try_into().unwrap())
    }
    #[inline] pub fn length(&self) -> u16 {
        let off = self.post_ring_off() + 2;
        u16::from_le_bytes(self.data[off..off + 2].try_into().unwrap())
    }
}

// ── Pipeline (206 bytes) ─────────────────────────────────────────────────────
// controller(32) + pc_vault(32) + tick_size(2) + admin(32) + crank_fee_rate(16)
// + periods(32) + validator_payout_share(16) + receipt_scoop_delay(1)
// + bandwidth_allotment(2) + withdraw_balance(8) + refunds(32) + bump(1) = 206
const MIN_PIPELINE_LEN: usize = 206;

#[derive(Copy, Clone)]
pub struct Pipeline<'a> {
    data: &'a [u8],
}

impl<'a> Pipeline<'a> {
    #[inline] pub fn controller(&self) -> &'a Pubkey { read_pk(self.data, 0) }
    #[inline] pub fn pc_vault(&self) -> &'a Pubkey { read_pk(self.data, 32) }
    #[inline] pub fn tick_size(&self) -> u16 { u16::from_le_bytes(self.data[64..66].try_into().unwrap()) }
    #[inline] pub fn admin(&self) -> &'a Pubkey { read_pk(self.data, 66) }
    #[inline] pub fn crank_fee_rate(&self) -> (u64, u64) {
        (
            u64::from_le_bytes(self.data[98..106].try_into().unwrap()),
            u64::from_le_bytes(self.data[106..114].try_into().unwrap()),
        )
    }
    #[inline] pub fn periods(&self) -> &'a Pubkey { read_pk(self.data, 114) }
    #[inline] pub fn validator_payout_share(&self) -> (u64, u64) {
        (
            u64::from_le_bytes(self.data[146..154].try_into().unwrap()),
            u64::from_le_bytes(self.data[154..162].try_into().unwrap()),
        )
    }
    #[inline] pub fn receipt_scoop_delay(&self) -> u8 { self.data[162] }
    #[inline] pub fn bandwidth_allotment(&self) -> u16 { u16::from_le_bytes(self.data[163..165].try_into().unwrap()) }
    #[inline] pub fn withdraw_balance(&self) -> u64 { u64::from_le_bytes(self.data[165..173].try_into().unwrap()) }
    #[inline] pub fn refunds(&self) -> &'a Pubkey { read_pk(self.data, 173) }
    #[inline] pub fn bump(&self) -> u8 { self.data[205] }
}

// ── Protocol (49 bytes) ──────────────────────────────────────────────────────
// bump(1) + admin(32) + fee([u64;2]=16) = 49
const MIN_PROTOCOL_LEN: usize = 49;

#[derive(Copy, Clone)]
pub struct Protocol<'a> {
    data: &'a [u8],
}

impl<'a> Protocol<'a> {
    #[inline] pub fn bump(&self) -> u8 { self.data[0] }
    #[inline] pub fn admin(&self) -> &'a Pubkey { read_pk(self.data, 1) }
    #[inline] pub fn fee(&self) -> (u64, u64) {
        (
            u64::from_le_bytes(self.data[33..41].try_into().unwrap()),
            u64::from_le_bytes(self.data[41..49].try_into().unwrap()),
        )
    }
}

// ── Claim (40 bytes per entry) ───────────────────────────────────────────────
// bidder(32) + balance(8) = 40
const CLAIM_SIZE: usize = 40;

#[derive(Copy, Clone)]
pub struct Claim<'a> {
    data: &'a [u8],
}

impl<'a> Claim<'a> {
    #[inline] pub fn bidder(&self) -> &'a Pubkey { read_pk(self.data, 0) }
    #[inline] pub fn balance(&self) -> u64 { u64::from_le_bytes(self.data[32..40].try_into().unwrap()) }
}

// ── Refunds (variable) ───────────────────────────────────────────────────────
// pipeline(32) + refunds(4+n*40)
// Minimum (empty refunds): 36
const MIN_REFUNDS_LEN: usize = 36;

#[derive(Copy, Clone)]
pub struct Refunds<'a> {
    data: &'a [u8],
}

impl<'a> Refunds<'a> {
    #[inline] pub fn pipeline(&self) -> &'a Pubkey { read_pk(self.data, 0) }
    #[inline] pub fn refunds_len(&self) -> usize {
        u32::from_le_bytes(self.data[32..36].try_into().unwrap()) as usize
    }
    #[inline] pub fn refunds_get(&self, i: usize) -> Option<Claim<'a>> {
        if i >= self.refunds_len() { return None; }
        let off = 36 + i * CLAIM_SIZE;
        Some(Claim { data: &self.data[off..off + CLAIM_SIZE] })
    }
    #[inline] pub fn refunds_iter(&self) -> impl Iterator<Item = Claim<'a>> + 'a {
        let data = self.data;
        let n = u32::from_le_bytes(data[32..36].try_into().unwrap()) as usize;
        (0..n).map(move |i| {
            let off = 36 + i * CLAIM_SIZE;
            Claim { data: &data[off..off + CLAIM_SIZE] }
        })
    }
}

// ── Update enum ──────────────────────────────────────────────────────────────

pub enum SolpipeUpdate<'a> {
    Market(Controller<'a>),
    Pipeline(Pipeline<'a>),
    Payout(Payout<'a>),
    Agent(Agent<'a>),
    Refunds(Refunds<'a>),
    ControllerApi(ControllerApi<'a>),
    PeriodRing(PeriodRing<'a>),
    BidList(BidList<'a>),
}

// ── parse functions ───────────────────────────────────────────────────────────

pub fn parse_agent(body: &[u8]) -> Option<Agent<'_>> {
    if body.len() < MIN_AGENT_LEN { return None; }
    Some(Agent { data: body })
}

pub fn parse_bid_list(body: &[u8]) -> Option<BidList<'_>> {
    if body.len() < MIN_BID_LIST_LEN { return None; }
    Some(BidList { data: body })
}

pub fn parse_bid_receipt(body: &[u8]) -> Option<BidReceipt<'_>> {
    if body.len() < MIN_BID_RECEIPT_LEN { return None; }
    Some(BidReceipt { data: body })
}

pub fn parse_controller(body: &[u8]) -> Option<Controller<'_>> {
    if body.len() < MIN_CONTROLLER_LEN { return None; }
    Some(Controller { data: body })
}

pub fn parse_controller_api(body: &[u8]) -> Option<ControllerApi<'_>> {
    if body.len() < MIN_CONTROLLER_API_LEN { return None; }
    Some(ControllerApi { data: body })
}

pub fn parse_payout(body: &[u8]) -> Option<Payout<'_>> {
    if body.len() < MIN_PAYOUT_LEN { return None; }
    Some(Payout { data: body })
}

pub fn parse_period_ring(body: &[u8]) -> Option<PeriodRing<'_>> {
    if body.len() < MIN_PERIOD_RING_LEN { return None; }
    Some(PeriodRing { data: body })
}

pub fn parse_pipeline(body: &[u8]) -> Option<Pipeline<'_>> {
    if body.len() < MIN_PIPELINE_LEN { return None; }
    Some(Pipeline { data: body })
}

pub fn parse_protocol(body: &[u8]) -> Option<Protocol<'_>> {
    if body.len() < MIN_PROTOCOL_LEN { return None; }
    Some(Protocol { data: body })
}

pub fn parse_refunds(body: &[u8]) -> Option<Refunds<'_>> {
    if body.len() < MIN_REFUNDS_LEN { return None; }
    Some(Refunds { data: body })
}

// ── translate ─────────────────────────────────────────────────────────────────

#[cfg(feature = "async")]
pub fn translate_solpipe(
    account: &SolanaAccount,
) -> Result<Option<SolpipeUpdate<'_>>, Box<dyn std::error::Error + Send + Sync>> {
    let data = match account.data() {
        Some(d) => d,
        None => return Ok(None),
    };
    if data.len() < 8 { return Ok(None); }
    let disc: [u8; 8] = data[..8].try_into().unwrap();
    let body = &data[8..];
    match disc {
        DISC_AGENT => Ok(parse_agent(body).map(SolpipeUpdate::Agent)),
        DISC_BID_LIST => Ok(parse_bid_list(body).map(SolpipeUpdate::BidList)),
        DISC_CONTROLLER => Ok(parse_controller(body).map(SolpipeUpdate::Market)),
        DISC_CONTROLLER_API => Ok(parse_controller_api(body).map(SolpipeUpdate::ControllerApi)),
        DISC_PAYOUT => Ok(parse_payout(body).map(SolpipeUpdate::Payout)),
        DISC_PERIOD_RING => Ok(parse_period_ring(body).map(SolpipeUpdate::PeriodRing)),
        DISC_PIPELINE => Ok(parse_pipeline(body).map(SolpipeUpdate::Pipeline)),
        DISC_REFUNDS => Ok(parse_refunds(body).map(SolpipeUpdate::Refunds)),
        _ => Ok(None),
    }
}

// ── PDA helpers ───────────────────────────────────────────────────────────────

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
