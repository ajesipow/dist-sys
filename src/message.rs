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

impl Message {
    pub(crate) fn reply_init(
        src: MessageSender,
        dest: MessageRecipient,
        in_reply_to: MessageId,
    ) -> Message {
        Message {
            src,
            dest,
            body: MessageBody {
                msg_id: MessageId::new(),
                content: MessageContent::InitOk { in_reply_to },
            },
        }
    }

    pub(crate) fn reply_echo(
        src: MessageSender,
        dest: MessageRecipient,
        in_reply_to: MessageId,
        echo: String,
    ) -> Message {
        Message {
            src,
            dest,
            body: MessageBody {
                msg_id: MessageId::new(),
                content: MessageContent::EchoOk { echo, in_reply_to },
            },
        }
    }

    pub(crate) fn reply_broadcast(
        src: MessageSender,
        dest: MessageRecipient,
        in_reply_to: MessageId,
    ) -> Message {
        Message {
            src,
            dest,
            body: MessageBody {
                msg_id: MessageId::new(),
                content: MessageContent::BroadcastOk { in_reply_to },
            },
        }
    }

    pub(crate) fn reply_read(
        src: MessageSender,
        dest: MessageRecipient,
        in_reply_to: MessageId,
        messages: Vec<BroadcastMessage>,
    ) -> Message {
        Message {
            src,
            dest,
            body: MessageBody {
                msg_id: MessageId::new(),
                content: MessageContent::ReadOk {
                    messages,
                    in_reply_to,
                },
            },
        }
    }

    pub(crate) fn reply_topology(
        src: MessageSender,
        dest: MessageRecipient,
        in_reply_to: MessageId,
    ) -> Message {
        Message {
            src,
            dest,
            body: MessageBody {
                msg_id: MessageId::new(),
                content: MessageContent::TopologyOk { in_reply_to },
            },
        }
    }

    pub(crate) fn gossip(
        src: MessageSender,
        dest: MessageRecipient,
        messages: Vec<BroadcastMessage>,
    ) -> Message {
        Message {
            src,
            dest,
            body: MessageBody {
                msg_id: MessageId::new(),
                content: MessageContent::Gossip { messages },
            },
        }
    }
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
        /// The node ID for the receiver
        node_id: NodeId,
        /// All available node IDs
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
        /// All broadcast messages of the node
        messages: Vec<BroadcastMessage>,
        in_reply_to: MessageId,
    },
    Topology {
        topology: BTreeMap<NodeId, Vec<NodeId>>,
    },
    TopologyOk {
        in_reply_to: MessageId,
    },
    Gossip {
        messages: Vec<BroadcastMessage>,
    },
}
