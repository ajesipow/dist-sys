use std::collections::HashMap;
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::Mutex;
use std::time::Duration;

use rand::rng;
use rand::seq::IteratorRandom;
use thiserror::Error;
use tokio::sync::mpsc::Sender;
use tokio::time;

use crate::generic_error::InternalError;
use crate::message::Message;
use crate::primitives::BroadcastMessage;
use crate::primitives::NodeId;

pub(crate) async fn run_gossip(
    broadcast_messages: Arc<Mutex<HashMap<NodeId, HashSet<BroadcastMessage>>>>,
    sending_node: NodeId,
    message_sender: Sender<Message>,
) -> Result<(), GossipError> {
    let interval = Duration::from_millis(200);
    let mut ticker = time::interval(interval);
    let fanout = 2;
    loop {
        ticker.tick().await;
        let (msgs_to_gossip, candidate_peers) = {
            let lock = broadcast_messages
                .lock()
                .map_err(|_| GossipError::new(GossipErrorKind::MessagesLock))?;
            let msgs_to_gossip: Vec<_> = lock
                .get(&sending_node)
                .into_iter()
                .flatten()
                .cloned()
                .collect();
            let msgs_to_gossip_len = msgs_to_gossip.len();
            // Find peer nodes that have fewer broadcast message as per our current knowledge
            let candidate_peers: Vec<_> = lock
                .iter()
                .filter_map(|(n, msgs)| {
                    if n != &sending_node && msgs.len() < msgs_to_gossip_len {
                        Some(n.clone())
                    } else {
                        None
                    }
                })
                .collect();
            (msgs_to_gossip, candidate_peers)
        };

        if !msgs_to_gossip.is_empty() {
            let gossip_nodes: Vec<_> = {
                let mut rng = rng();
                candidate_peers
                    .into_iter()
                    .choose_multiple(&mut rng, fanout)
            };
            for node in gossip_nodes {
                let msg = Message::gossip(
                    sending_node.clone().into(),
                    node.into(),
                    msgs_to_gossip.clone(),
                );
                let _ = message_sender.send(msg).await;
            }
        }
    }
}

pub(crate) type GossipError = InternalError<GossipErrorKind>;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub(crate) enum GossipErrorKind {
    #[error("cannot get broadcast messages lock")]
    MessagesLock,
}
