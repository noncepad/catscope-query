use std::sync::Arc;

use catscope_zerohop::{
    err::CatscopeZerohopError,
    read::Event,
    store::{Depth, SolanaAccount, Weight},
};
use solana_sdk::pubkey::Pubkey;

use crate::{edge::EdgeManager, zerohop::Subscription};

pub trait Graph: Send + Sync {
    fn subscibe(
        &self,
        pubkey: Pubkey,
        weight: Weight,
        depth: Depth,
    ) -> Result<Arc<Subscription>, Box<dyn std::error::Error + Send + Sync>>;
}
pub trait Hook {
    fn init(
        &mut self,
        edgemgr: Arc<std::sync::RwLock<EdgeManager>>,
        graph: Box<dyn Graph>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
    /// returns true to keep receiving events.
    fn on_event(&mut self, event: Event) -> Result<bool, Box<dyn std::error::Error + Send + Sync>>;
}

pub trait BaseHook {
    fn init(
        &mut self,
        edgemgr: Arc<std::sync::RwLock<EdgeManager>>,
        graph: Box<dyn Graph>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
}
pub trait AccountHook {
    fn on_account(
        &mut self,
        account: &SolanaAccount,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
}
