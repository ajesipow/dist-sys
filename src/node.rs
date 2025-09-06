use std::collections::HashSet;
use std::io::Write;
use std::io::stdin;
use std::io::stdout;

use thiserror::Error;
use tracing::debug;

use crate::generic_error::InternalError;
use crate::message::Message;
use crate::message::MessageBody;
use crate::message::MessageContent;
use crate::primitives::BroadcastMessage;
use crate::primitives::MessageId;
use crate::primitives::NodeId;

/// A `Node` in a distributed system
pub(crate) struct Node {
    id: Option<NodeId>,
    node_ids: Vec<NodeId>,
    broadcast_messages: HashSet<BroadcastMessage>,
}

impl Node {
    /// Creates a new `Node`.
    pub(crate) fn new() -> Self {
        Self {
            id: None,
            node_ids: vec![],
            broadcast_messages: HashSet::new(),
        }
    }

    /// Runs a node until stopped.
    pub(crate) fn run(&mut self) -> Result<(), RunError> {
        loop {
            let message = Self::read_message()
                .map_err(|e| RunError::with_source(RunErrorKind::ReadMessage, e))?;
            self.handle_message(message)
                .map_err(|e| RunError::with_source(RunErrorKind::HandleMessage, e))?;
        }
    }

    /// Handles a message and decides what to do with it.
    fn handle_message(
        &mut self,
        msg: Message,
    ) -> Result<(), HandleMessageError> {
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
                Self::send_message(reply).map_err(|e| {
                    HandleMessageError::with_source(HandleMessageErrorKind::SendMessage, e)
                })?;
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
                Self::send_message(reply).map_err(|e| {
                    HandleMessageError::with_source(HandleMessageErrorKind::SendMessage, e)
                })?;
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
                Self::send_message(reply).map_err(|e| {
                    HandleMessageError::with_source(HandleMessageErrorKind::SendMessage, e)
                })?;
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
                Self::send_message(reply).map_err(|e| {
                    HandleMessageError::with_source(HandleMessageErrorKind::SendMessage, e)
                })?;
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
                Self::send_message(reply).map_err(|e| {
                    HandleMessageError::with_source(HandleMessageErrorKind::SendMessage, e)
                })?;
            }
            MessageContent::TopologyOk { .. } => {
                // Nothing to do here.
            }
        };
        Ok(())
    }

    /// Reads a message from standard input.
    ///
    /// # Errors
    /// Returns an error if we cannot read from stdin or the raw input cannot be serialized.
    fn read_message() -> Result<Message, ReadMessageError> {
        let mut buf = String::with_capacity(1024);
        stdin()
            .read_line(&mut buf)
            .map_err(|e| ReadMessageError::with_source(ReadMessageErrorKind::StdInReadFail, e))?;
        let msg: Message = serde_json::from_str(&buf)
            .map_err(|e| ReadMessageError::with_source(ReadMessageErrorKind::Deserialization, e))?;
        Ok(msg)
    }

    /// Sends a message to standard output.
    ///
    /// # Errors
    /// Returns an error if the message cannot be serialized or writing to stdout fails.
    fn send_message(msg: Message) -> Result<(), SendMessageError> {
        let mut serialized_msg = serde_json::to_string(&msg)
            .map_err(|e| SendMessageError::with_source(SendMessageErrorKind::Serialization, e))?;
        serialized_msg.push('\n');
        debug!("sending message {serialized_msg}");
        stdout()
            .write_all(serialized_msg.as_bytes())
            .map_err(|e| SendMessageError::with_source(SendMessageErrorKind::StdOutWriteFail, e))?;
        Ok(())
    }
}

pub(crate) type RunError = InternalError<RunErrorKind>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub(crate) enum RunErrorKind {
    #[error("cannot read message")]
    ReadMessage,
    #[error("cannot handle message")]
    HandleMessage,
}

pub(crate) type HandleMessageError = InternalError<HandleMessageErrorKind>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub(crate) enum HandleMessageErrorKind {
    #[error("cannot send message")]
    SendMessage,
}

pub(crate) type ReadMessageError = InternalError<ReadMessageErrorKind>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub(crate) enum ReadMessageErrorKind {
    #[error("cannot deserialize message")]
    Deserialization,
    #[error("cannot read message from stdin")]
    StdInReadFail,
}

pub(crate) type SendMessageError = InternalError<SendMessageErrorKind>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub(crate) enum SendMessageErrorKind {
    #[error("cannot serialize message")]
    Serialization,
    #[error("cannot write message to stdout")]
    StdOutWriteFail,
}
