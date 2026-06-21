use crate::proto::catscope::{Account as ProtoAccount, Edge};
use catscope_zerohop::read::Direction;
use catscope_zerohop::store::{AccountId, Weight};
use std::collections::HashMap;
use std::hash::BuildHasherDefault;
use twox_hash::XxHash64;

type Xx = BuildHasherDefault<XxHash64>;
type PeerMap = HashMap<AccountId, Weight, Xx>;
type AdjMap = HashMap<AccountId, PeerMap, Xx>;

#[derive(Debug, Clone, Default)]
pub struct EdgeManager {
    outgoing: AdjMap,
    incoming: AdjMap,
}
unsafe impl Send for EdgeManager {}
unsafe impl Sync for EdgeManager {}
impl EdgeManager {
    pub(crate) fn on_edge(&mut self, proto_account: &ProtoAccount) {
        for edge in &proto_account.list_edge_add {
            self.outgoing
                .entry(edge.from)
                .or_default()
                .insert(edge.to, edge.weight);
            self.incoming
                .entry(edge.to)
                .or_default()
                .insert(edge.from, edge.weight);
        }
        for edge in &proto_account.list_edge_delete {
            if let Some(peers) = self.outgoing.get_mut(&edge.from) {
                peers.remove(&edge.to);
            }
            if let Some(peers) = self.incoming.get_mut(&edge.to) {
                peers.remove(&edge.from);
            }
        }
    }

    pub fn neighbor(
        &self,
        account_id: AccountId,
        direction: Direction,
        m_peer: &mut HashMap<AccountId, Weight, Xx>,
    ) {
        let adj = match direction {
            Direction::Outgoing => &self.outgoing,
            Direction::Incoming => &self.incoming,
        };
        if let Some(peers) = adj.get(&account_id) {
            m_peer.extend(peers.iter().map(|(&k, &v)| (k, v)));
        }
    }
}
