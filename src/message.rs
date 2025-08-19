use std::collections::BTreeMap;

use serde::Deserialize;
use serde::Serialize;

use crate::primitives::BroadcastMessage;
use crate::primitives::MessageId;
use crate::primitives::MessageRecipient;
use crate::primitives::MessageSender;
use crate::primitives::NodeId;

#[derive(Debug, Serialize, Deserialize, Clone, Hash, Eq, PartialEq)]
pub(crate) struct Message {
    pub src: MessageSender,
    pub dest: MessageRecipient,
    pub body: MessageBody,
}

#[derive(Debug, Serialize, Deserialize, Clone, Hash, Eq, PartialEq)]
pub(crate) struct MessageBody {
    pub msg_id: MessageId,
    #[serde(flatten)]
    pub content: MessageContent,
}

#[derive(Debug, Serialize, Deserialize, Clone, Hash, Eq, PartialEq)]
#[serde(tag = "type")]
#[serde(rename_all = "snake_case")]
pub(crate) enum MessageContent {
    Echo {
        echo: String,
    },
    EchoOk {
        echo: String,
        in_reply_to: MessageId,
    },
    Init {
        // The node ID for the receiver
        node_id: NodeId,
        // All available node IDs
        node_ids: Vec<NodeId>,
    },
    InitOk {
        in_reply_to: MessageId,
    },
    Broadcast {
        message: BroadcastMessage,
    },
    BroadcastOk {
        in_reply_to: MessageId,
    },
    Read,
    ReadOk {
        messages: Vec<BroadcastMessage>,
        in_reply_to: MessageId,
    },
    Topology {
        topology: BTreeMap<NodeId, Vec<NodeId>>,
    },
    TopologyOk {
        in_reply_to: MessageId,
    },
}
