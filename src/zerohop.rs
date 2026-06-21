use crate::edge::EdgeManager;
use crate::hook::{Graph, Hook};
use crate::proto::catscope::subscription_request::Request;
use crate::proto::catscope::Subscription as ProtoSubscription;
use crate::proto::catscope::{
    account_id::Id as ProtoId, graph_client::GraphClient as ProtoGraphClient,
    Account as ProtoAccount, AccountId as ProtoAccountId, SubscriptionRequest,
};
use catscope_zerohop::err::CatscopeZerohopError;
use catscope_zerohop::read::{Commit, Event, SubscriptionDetail, SubscriptionId};
use catscope_zerohop::store::{
    AccountHeader, BlobInterface, BlobView, BlobWrite, Depth, SolanaAccount, Weight,
};
use log::info;
use solana_sdk::{clock::Slot, pubkey::Pubkey};
use std::sync::atomic::AtomicU32;
use std::{collections::VecDeque, sync::Arc};
use tokio::{runtime::Runtime, sync::mpsc, task::JoinHandle};
use tokio_stream::wrappers::ReceiverStream;
use tonic::transport::Channel;

#[derive(Debug)]
pub struct ZerohopWrapper {
    sub_index: Arc<AtomicU32>,
    connect_sx: flume::Sender<ConnectRequest>,
    runtime: Runtime,
    jc_run: Option<JoinHandle<Result<(), Box<dyn std::error::Error + Send + Sync>>>>,
}

impl ZerohopWrapper {
    pub fn new(url: Option<&str>) -> Result<Arc<Self>, Box<dyn std::error::Error + Send + Sync>> {
        info!("new - 1 - url {url:?}");
        let addr = match url.filter(|s| !s.is_empty()) {
            Some(s) => crate::addr::parse_address(s)?,
            None => {
                let home =
                    std::env::var("HOME").map_err(|_| "HOME environment variable not set")?;
                crate::addr::parse_address(&format!("unix://{}/.solpipe.bidder.proxy.sock", home))?
            }
        };
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()?;
        info!("new - 2 - url {url:?}");
        let channel = runtime.block_on(addr.connect())?;
        let (connect_sx, connect_rx) = flume::bounded(100);
        let sub_index = Arc::new(AtomicU32::new(1));
        let jc_run = { runtime.spawn(async move { run(channel, connect_rx).await }) };
        info!("new - 3 - url {url:?}");
        Ok(Arc::new(Self {
            sub_index,
            runtime,
            jc_run: Some(jc_run),
            connect_sx,
        }))
    }
    pub fn connect(&self) -> Result<Reader, Box<dyn std::error::Error + Send + Sync>> {
        let (event_sx, event_rx) = flume::bounded(1_000);
        let (sub_sx, sub_rx) = flume::bounded(1_000);
        let (cancel_sx, cancel_rx) = flume::bounded(1_000);
        let edgemgr = Arc::new(std::sync::RwLock::new(EdgeManager::default()));
        self.connect_sx.send_timeout(
            ConnectRequest::Connect(edgemgr.clone(), event_sx, sub_rx, cancel_rx),
            std::time::Duration::from_secs(30),
        )?;
        Ok(Reader {
            sub_index: self.sub_index.clone(),
            cancel_sx,
            edge: edgemgr,
            event_rx,
            sub_sx,
        })
    }

    pub fn run<H: Hook>(
        &self,
        mut hook: H,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let reader = self.connect()?;
        info!("run - 1");
        self.runtime.block_on(async move {
            info!("run - 2");
            let g = Box::new(GraphImpl {
                reader: reader.clone(),
            });
            info!("run - 3");
            hook.init(reader.edge.clone(), g)?;
            info!("run - 4");
            let mut keep_going = true;
            let mut o_msg;
            while keep_going {
                tokio::select! {
                    r_msg=reader.event_rx.recv_async()=>{
                        o_msg=Some(r_msg?);
                    }
                }
                if let Some(event) = o_msg.take() {
                    keep_going = hook.on_event(event)?;
                }
            }
            Ok(())
        })
    }
}

impl Drop for ZerohopWrapper {
    fn drop(&mut self) {
        if let Some(jc) = self.jc_run.take() {
            let _ignore = self.connect_sx.send(ConnectRequest::Disconnect);
            let _ignore2 = self.runtime.block_on(jc).unwrap();
        }
    }
}

pub struct Subscription {
    cancel_sx: flume::Sender<SubscriptionId>,
    sub_id: SubscriptionId,
}
impl Drop for Subscription {
    fn drop(&mut self) {
        let _ignore = self.cancel_sx.send(self.sub_id);
    }
}
struct GraphImpl {
    reader: Reader,
}
impl Graph for GraphImpl {
    fn subscibe(
        &self,
        pubkey: Pubkey,
        weight: Weight,
        depth: Depth,
    ) -> Result<Arc<Subscription>, Box<dyn std::error::Error + Send + Sync>> {
        let sub_id = self
            .reader
            .sub_index
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.reader.sub_sx.send_timeout(
            SubscriptionDetailWithPubkey {
                sub_id,
                pubkey,
                weight,
                depth,
            },
            std::time::Duration::from_secs(60),
        )?;
        let cancel_sx = self.reader.cancel_sx.clone();
        Ok(Arc::new(Subscription { cancel_sx, sub_id }))
    }
}

#[derive(Clone)]
pub struct Reader {
    sub_index: Arc<AtomicU32>,
    pub edge: Arc<std::sync::RwLock<EdgeManager>>,
    pub event_rx: flume::Receiver<Event>,
    pub sub_sx: flume::Sender<SubscriptionDetailWithPubkey>,
    pub cancel_sx: flume::Sender<SubscriptionId>,
}

enum ConnectRequest {
    Connect(
        Arc<std::sync::RwLock<EdgeManager>>,
        flume::Sender<Event>,
        flume::Receiver<SubscriptionDetailWithPubkey>,
        flume::Receiver<SubscriptionId>,
    ),
    Disconnect,
}

async fn run(
    channel: Channel,
    connect_rx: flume::Receiver<ConnectRequest>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut r = Ok(());
    let mut o_msg;
    'finish: loop {
        tokio::select! {
            r_msg=connect_rx.recv_async()=>{
                match r_msg{
                    Ok(x) => {
                        o_msg=Some(x);
                    },
                    Err(e) => {
                        r=Err(e.into());
                        break 'finish
                    },
                };
            }
        }
        if let Some(msg) = o_msg.take() {
            match msg {
                ConnectRequest::Connect(edgemgr, event_sx, req_rx, cancel_rx) => {
                    let gc = ProtoGraphClient::new(channel.clone());
                    tokio::spawn(async move {
                        handle_connection(edgemgr, gc, event_sx, req_rx, cancel_rx).await
                    });
                }
                ConnectRequest::Disconnect => {
                    break 'finish;
                }
            };
        }
    }
    r
}
pub struct SubscriptionDetailWithPubkey {
    sub_id: SubscriptionId,
    pub(crate) pubkey: Pubkey,
    pub(crate) weight: Weight,
    pub(crate) depth: Depth,
}
async fn handle_connection(
    edgemgr: Arc<std::sync::RwLock<EdgeManager>>,
    mut gc: ProtoGraphClient<Channel>,
    event_sx: flume::Sender<Event>,
    outer_req_rx: flume::Receiver<SubscriptionDetailWithPubkey>,
    cancel_rx: flume::Receiver<SubscriptionId>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let header_len = std::mem::size_of::<AccountHeader>();
    let (req_sx, req_rx) = mpsc::channel(64);
    let req_stream = ReceiverStream::new(req_rx);
    let response = gc.subscribe(req_stream).await?;
    let (resp_sx, mut resp_rx) = mpsc::channel(64);
    let mut handle = tokio::spawn(async move {
        use tokio_stream::StreamExt as _;
        let mut stream = response.into_inner();
        while let Some(item) = stream.next().await {
            if resp_sx.send(item).await.is_err() {
                break;
            }
        }
    });
    let r: Result<(), Box<dyn std::error::Error + Send + Sync>>;
    let mut o_resp = None;
    let mut l_ack = Vec::new();
    'finish1: loop {
        tokio::select! {
            r1=&mut handle=>{
                r=match r1{
                    Ok(_) => Ok(()),
                    Err(e) => Err(Box::new(CatscopeZerohopError::Unknown(e.to_string()))),
                };
                break 'finish1;
            }
            x=cancel_rx.recv_async()=>{
                match x{
                    Ok(sub_id) => {
                        match req_sx.send(SubscriptionRequest { request: Some(Request::Cancel(sub_id)) }).await{
                            Ok(_) => {},
                            Err(e) => {
                                r=Err(Box::new(CatscopeZerohopError::Unknown(e.to_string())));
                                break 'finish1;
                            },
                        };
                    },
                    Err(e) => {
                        r=Err(Box::new(CatscopeZerohopError::Unknown(e.to_string())));
                        break 'finish1;
                    },
                }
            }
            x=outer_req_rx.recv_async()=>{
                let detail=match x{
                    Ok(y) => y,
                    Err(e) => {
                        r=Err(Box::new(CatscopeZerohopError::Unknown(e.to_string())));
                        break 'finish1;
                    },
                };
                let id=detail.sub_id;
                let root=ProtoAccountId{
                    id:Some(ProtoId::Pubkey(detail.pubkey.as_array().to_vec())),
                };
                match req_sx.send(SubscriptionRequest { request: Some(Request::Subscription(ProtoSubscription{ id, root:Some(root), filter_weight: detail.weight, depth:detail.depth as u32, last_slot: 0 })) }).await{
                    Ok(_) => {},
                    Err(e) => {
                        r=Err(Box::new(CatscopeZerohopError::Unknown(e.to_string())));
                        break 'finish1;
                    },
                };
            }
            x=resp_rx.recv()=>{
                if x.is_none(){
                        r=Err(Box::new(CatscopeZerohopError::Unknown(String::from("response channel closed"))));
                    break 'finish1
                }
                o_resp=x;
            }
        }
        if let Some(r_resp) = o_resp.take() {
            let mut wresp = match r_resp {
                Ok(x) => x,
                Err(e) => {
                    r = Err(e.into());
                    break 'finish1;
                }
            };
            if let Some(response) = wresp.response.take() {
                match response {
                    crate::proto::catscope::subscription_response::Response::AckSubscription(
                        sub_id,
                    ) => {
                        l_ack.push(sub_id);
                    }
                    crate::proto::catscope::subscription_response::Response::Commit(
                        proto_commit,
                    ) => {
                        let mut new_l_ack;
                        if !l_ack.is_empty() {
                            new_l_ack = Vec::with_capacity(l_ack.len());
                            std::mem::swap(&mut new_l_ack, &mut l_ack);
                        } else {
                            new_l_ack = vec![];
                        }

                        let (slot, q_sa) = match apply_commit(&edgemgr, proto_commit, header_len) {
                            Ok(x) => x,
                            Err(e) => {
                                r = Err(e);
                                break 'finish1;
                            }
                        };
                        match event_sx
                            .send_async(Event::Commit(Box::new(CommitImpl {
                                q_sa,
                                l_ack: new_l_ack,
                                slot,
                            })))
                            .await
                        {
                            Ok(_) => {}
                            Err(_e) => {
                                r = Err(Box::new(CatscopeZerohopError::BufferFull));
                                break 'finish1;
                            }
                        };
                    }
                };
            };
        }
    }
    r
}
struct ProtoBasedAccountBlob {
    data: Vec<u8>,
}
impl BlobInterface for ProtoBasedAccountBlob {}
impl BlobWrite for ProtoBasedAccountBlob {
    fn slice_mut(&self) -> Option<&mut [u8]> {
        panic!("not allowed")
    }
}
impl BlobView for ProtoBasedAccountBlob {
    fn len(&self) -> usize {
        self.data.len()
    }

    fn slice(&self) -> &[u8] {
        self.data.as_slice()
    }
}
fn apply_commit(
    edgemgr: &std::sync::RwLock<EdgeManager>,
    proto_commit: crate::proto::catscope::Commit,
    header_len: usize,
) -> Result<(Slot, VecDeque<SolanaAccount>), Box<dyn std::error::Error + Send + Sync>> {
    let slot = proto_commit.slot;
    let mut q_sa = VecDeque::default();
    let mut em = edgemgr.write().unwrap();
    for proto_account in proto_commit.list_account {
        let d = proto_account.header.as_slice();
        let body = proto_account.data.as_slice();
        if d.len() != header_len {
            return Err(Box::new(CatscopeZerohopError::BufferFull));
        }
        let write_txn;
        {
            // TODO: fix endianness
            let ptr = d.as_ptr() as *const AccountHeader;
            let header = unsafe { &*ptr };
            write_txn = header.write_version;
            if header.data_size as usize != body.len() {
                return Err(Box::new(CatscopeZerohopError::BufferFull));
            }
        }
        let mut full_data = Vec::with_capacity(d.len() + body.len());
        full_data.extend_from_slice(d);
        full_data.extend_from_slice(body);
        q_sa.push_back(SolanaAccount::new(
            Arc::new(ProtoBasedAccountBlob { data: full_data }),
            None,
            write_txn,
        ));
        em.on_edge(&proto_account);
    }
    Ok((slot, q_sa))
}

struct ProtoBasedBlob {
    account: Arc<ProtoAccount>,
}

struct CommitImpl {
    slot: Slot,
    l_ack: Vec<SubscriptionId>,
    q_sa: VecDeque<catscope_zerohop::store::SolanaAccount>,
}
impl Commit for CommitImpl {
    fn ack(&self) -> &[catscope_zerohop::read::SubscriptionId] {
        &self.l_ack
    }
    fn slot(&self) -> solana_sdk::clock::Slot {
        self.slot
    }

    fn next(&mut self) -> Option<catscope_zerohop::store::SolanaAccount> {
        self.q_sa.pop_front()
    }
}
