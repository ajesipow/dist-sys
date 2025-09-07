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

/// FIXME shutdown signal
pub(crate) async fn run_gossip(
    broadcast_messages: Arc<Mutex<HashSet<BroadcastMessage>>>,
    sending_node: NodeId,
    node_ids: Vec<NodeId>,
    message_sender: Sender<Message>,
) -> Result<(), GossipError> {
    let interval = Duration::from_millis(100);
    let mut ticker = time::interval(interval);
    let fanout = 2;
    loop {
        ticker.tick().await;
        let msgs: Vec<_> = broadcast_messages
            .lock()
            .map_err(|_| GossipError::new(GossipErrorKind::MessagesLock))?
            .clone()
            .into_iter()
            .collect();

        if !msgs.is_empty() {
            let gossip_nodes: Vec<_> = {
                let mut rng = rng();
                node_ids
                    .iter()
                    .filter(|&n| n != &sending_node)
                    .cloned()
                    .choose_multiple(&mut rng, fanout)
            };
            for node in gossip_nodes {
                let msg = Message::gossip(sending_node.clone().into(), node.into(), msgs.clone());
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
