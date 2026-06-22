use catscope_query::edge::EdgeManager;
use catscope_query::hook::{Graph, Hook};
use catscope_query::safejar::{translate_safejar, SafejarUpdate};
use catscope_query::solpipe::{translate_solpipe, SolpipeUpdate};
use catscope_query::zerohop::{Subscription, ZerohopWrapper};
use catscope_query::{PROGRAM_SAFEJAR, PROGRAM_SOLPIPE};
use catscope_zerohop::read::Event;
use catscope_zerohop::store::{
    Depth, SolanaAccount, Weight, WEIGHT_DIRECT, WEIGHT_SPLTOKEN_MINT, WEIGHT_SPLTOKEN_OWNER,
};
use log::{debug, info};
use solana_sdk::pubkey::Pubkey;
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;

enum Update<'a> {
    Solpipe(SolpipeUpdate<'a>),
    Safejar(SafejarUpdate<'a>),
}

fn merged_translate<'a>(
    account: &'a SolanaAccount,
) -> Result<Option<Update<'a>>, Box<dyn std::error::Error + Send + Sync>> {
    let header = account.header();
    match header.owner {
        PROGRAM_SAFEJAR => Ok(translate_safejar(account)?.map(Update::Safejar)),
        PROGRAM_SOLPIPE => Ok(translate_solpipe(account)?.map(Update::Solpipe)),
        _ => Ok(None),
    }
}

struct MyHook {
    stop_event: bool,
    o_sub: Option<Arc<Subscription>>,
    commits_seen: usize,
    counts: HashMap<&'static str, usize>,
}

impl MyHook {
    fn new() -> Self {
        Self {
            stop_event: false,
            o_sub: None,
            commits_seen: 0,
            counts: HashMap::new(),
        }
    }
}

impl Hook for MyHook {
    fn init(
        &mut self,
        _edgemgr: Arc<std::sync::RwLock<EdgeManager>>,
        graph: Box<dyn Graph>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let program_id = PROGRAM_SAFEJAR;
        let sub = graph.subscibe(program_id, u32::MAX as Weight, 2 as Depth)?;
        self.o_sub = Some(sub);
        Ok(())
    }

    fn on_event(&mut self, event: Event) -> Result<bool, Box<dyn std::error::Error + Send + Sync>> {
        match event {
            Event::Commit(mut commit) => {
                debug!("on_event - commit - 1 - slot {}", commit.slot());
                self.commits_seen += 1;
                for sub_id in commit.ack() {
                    info!(
                        "on_event - commit - 2 - slot {}; ack_id {}",
                        commit.slot(),
                        sub_id
                    );
                    self.stop_event = true;
                }
                let slot = commit.slot();
                let mut count = 0;
                while let Some(account) = commit.next() {
                    count += 1;
                    if let Some(a) = merged_translate(&account)? {
                        match a {
                            Update::Solpipe(_) => {
                                debug!("got solpipe update; slot {slot}",)
                            }
                            Update::Safejar(safejar_update) => match safejar_update {
                                SafejarUpdate::Jar(controller) => {
                                    info!("jar {slot} owner={} count={}", controller.owner(), controller.delegation_count());
                                }
                                SafejarUpdate::Delegation(delegation) => {
                                    info!("delegation {slot} controller={}", delegation.controller());
                                }
                                SafejarUpdate::SpendRequest(spend_request) => {
                                    info!("spend_request {slot} delegation={}", spend_request.delegation());
                                }
                            },
                        }
                    }
                }
                if 0 < count || commit.slot() % 1_000 == 0 {
                    info!(
                        "on_event - commit - 4 - slot {} - count {}",
                        commit.slot(),
                        count
                    );
                } else {
                    debug!(
                        "on_event - commit - 4 - slot {} - count {}",
                        commit.slot(),
                        count
                    );
                }

                // Stop after the first commit (initial bulk delivery of all accounts).
                //            if self.commits_seen >= 1 {
                let mut types: Vec<_> = self.counts.iter().collect();
                types.sort_by_key(|(k, _)| *k);
                for (ty, count) in &types {
                    println!("  {ty}: {count}");
                }
                //           }
            }
            Event::LowLatency(_, _) => {
                // skip this
            }
        };
        Ok(!self.stop_event)
    }
}

#[test]
#[ignore]
fn test_safejar_subscription() {
    let _ = env_logger::builder()
        .filter_level(log::LevelFilter::Info)
        .try_init();
    let url = std::env::var("CATSCOPE_URL").ok();

    let wrapper = Arc::new(ZerohopWrapper::new(url.as_deref()).expect("connect"));
    let hook = MyHook::new();
    let result = wrapper.run(hook);
    match result {
        Ok(()) => debug!("run returned Ok — expected it to exit via hook error"),
        Err(e) => panic!("unexpected error: {e}"),
    }
}
