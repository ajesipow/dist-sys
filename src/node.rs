use std::collections::HashSet;
use std::io::Write;
use std::io::stdin;
use std::io::stdout;

use anyhow::Result;
use tracing::debug;

use crate::message::Message;
use crate::message::MessageBody;
use crate::message::MessageContent;
use crate::primitives::BroadcastMessage;
use crate::primitives::MessageId;
use crate::primitives::NodeId;

pub(crate) struct Node {
    id: Option<NodeId>,
    node_ids: Vec<NodeId>,
    broadcast_messages: HashSet<BroadcastMessage>,
}

impl Node {
    pub(crate) fn new() -> Self {
        Self {
            id: None,
            node_ids: vec![],
            broadcast_messages: HashSet::new(),
        }
    }

    /// Runs a node until stopped.
    pub(crate) fn run(&mut self) -> Result<()> {
        loop {
            let message = Self::read_message()?;
            self.handle_message(message)?;
        }
    }

    /// Handles a message and decides what to do with it.
    fn handle_message(
        &mut self,
        msg: Message,
    ) -> Result<()> {
        match msg.body.content {
            MessageContent::Init { node_id, node_ids } => {
                self.id = Some(node_id.clone());
                self.node_ids = node_ids;

                // TODO clean up
                let reply = Message {
                    src: node_id.into(),
                    dest: msg.src.into(),
                    body: MessageBody {
                        msg_id: MessageId::new(),
                        content: MessageContent::InitOk {
                            in_reply_to: msg.body.msg_id,
                        },
                    },
                };
                Self::send_message(reply)?;
            }
            MessageContent::InitOk { .. } => {
                // Nothing to do here.
            }
            MessageContent::Echo { echo } => {
                let reply = Message {
                    // TODO remove clone
                    src: self.id.clone().expect("NodeId unknown").into(),
                    dest: msg.src.into(),
                    body: MessageBody {
                        msg_id: MessageId::new(),
                        content: MessageContent::EchoOk {
                            echo,
                            in_reply_to: msg.body.msg_id,
                        },
                    },
                };
                Self::send_message(reply)?;
            }
            MessageContent::EchoOk { .. } => {
                // Nothing to do here.
            }
            MessageContent::Broadcast { message } => {
                self.broadcast_messages.insert(message);
                let reply = Message {
                    // TODO remove clone
                    src: self.id.clone().expect("NodeId unknown").into(),
                    dest: msg.src.into(),
                    body: MessageBody {
                        msg_id: MessageId::new(),
                        content: MessageContent::BroadcastOk {
                            in_reply_to: msg.body.msg_id,
                        },
                    },
                };
                Self::send_message(reply)?;
            }
            MessageContent::BroadcastOk { .. } => {
                // Nothing to do here.
            }
            MessageContent::Read => {
                let reply = Message {
                    // TODO remove clone
                    src: self.id.clone().expect("NodeId unknown").into(),
                    dest: msg.src.into(),
                    body: MessageBody {
                        msg_id: MessageId::new(),
                        content: MessageContent::ReadOk {
                            messages: self.broadcast_messages.clone().into_iter().collect(),
                            in_reply_to: msg.body.msg_id,
                        },
                    },
                };
                Self::send_message(reply)?;
            }
            MessageContent::ReadOk { .. } => {
                // Nothing to do here.
            }
            MessageContent::Topology { .. } => {
                let reply = Message {
                    // TODO remove clone
                    src: self.id.clone().expect("NodeId unknown").into(),
                    dest: msg.src.into(),
                    body: MessageBody {
                        msg_id: MessageId::new(),
                        content: MessageContent::TopologyOk {
                            in_reply_to: msg.body.msg_id,
                        },
                    },
                };
                Self::send_message(reply)?;
            }
            MessageContent::TopologyOk { .. } => {
                // Nothing to do here.
            }
        };
        Ok(())
    }

    /// Reads a message from standard input.
    /// # Errors
    /// Returns an error if we cannot read from stdin or the raw input cannot be serialized.
    fn read_message() -> Result<Message> {
        let mut buf = String::with_capacity(1024);
        stdin().read_line(&mut buf)?;
        let msg: Message = serde_json::from_str(&buf)?;
        Ok(msg)
    }

    /// Sends a message to standard output.
    /// # Errors
    /// Returns an error if the message cannot be serialized or writing to stdout fails.
    fn send_message(msg: Message) -> Result<()> {
        let mut serialized_msg = serde_json::to_string(&msg)?;
        serialized_msg.push('\n');
        debug!("sending message {serialized_msg}");
        stdout().write_all(serialized_msg.as_bytes())?;
        Ok(())
    }
}
