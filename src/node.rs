use std::collections::HashSet;

use thiserror::Error;

use crate::generic_error::InternalError;
use crate::message::Message;
use crate::message::MessageContent;
use crate::primitives::BroadcastMessage;
use crate::primitives::NodeId;
use crate::utils::read_message;
use crate::utils::send_message;

/// An `UninitializedNode` that has not yet received an `init` message
pub(crate) struct UninitializedNode {}

impl UninitializedNode {
    /// Create an initialized `Node`. Expects the next message to be an `init` message.  
    pub(crate) async fn initialize() -> Result<Node, InitializationError> {
        let Message { src, dest, body } = read_message().await.map_err(|e| {
            InitializationError::with_source(InitializationErrorKind::ReadMessage, e)
        })?;

        let MessageContent::Init { node_id, node_ids } = body.content else {
            return Err(InitializationError::new(
                InitializationErrorKind::UnexpectedMessage(body.content),
            ));
        };
        let reply = Message::reply_init(dest.into(), src.into(), body.msg_id);
        send_message(reply).await.map_err(|e| {
            InitializationError::with_source(InitializationErrorKind::SendMessage, e)
        })?;
        Ok(Node {
            id: node_id,
            node_ids,
            broadcast_messages: Default::default(),
        })
    }
}

pub(crate) type InitializationError = InternalError<InitializationErrorKind>;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[expect(clippy::enum_variant_names)]
pub(crate) enum InitializationErrorKind {
    #[error("cannot read message")]
    ReadMessage,
    #[error("unexpected message {0:?}")]
    UnexpectedMessage(MessageContent),
    #[error("cannot send message")]
    SendMessage,
}

/// An initialized `Node` in a distributed system
pub(crate) struct Node {
    #[expect(dead_code)]
    id: NodeId,
    #[expect(dead_code)]
    node_ids: Vec<NodeId>,
    broadcast_messages: HashSet<BroadcastMessage>,
}

impl Node {
    /// Runs a node until stopped.
    pub(crate) async fn run(&mut self) -> Result<(), RunError> {
        loop {
            let message = read_message()
                .await
                .map_err(|e| RunError::with_source(RunErrorKind::ReadMessage, e))?;
            self.handle_message(message)
                .await
                .map_err(|e| RunError::with_source(RunErrorKind::HandleMessage, e))?;
        }
    }

    /// Handles a message and decides what to do with it.
    async fn handle_message(
        &mut self,
        Message { src, dest, body }: Message,
    ) -> Result<(), HandleMessageError> {
        match body.content {
            m @ MessageContent::Init { .. } => {
                return Err(HandleMessageError::new(
                    HandleMessageErrorKind::UnexpectedMessage(m),
                ));
            }
            MessageContent::Echo { echo } => {
                let reply = Message::reply_echo(dest.into(), src.into(), body.msg_id, echo);
                send_message(reply).await.map_err(|e| {
                    HandleMessageError::with_source(HandleMessageErrorKind::SendMessage, e)
                })?;
            }
            MessageContent::Broadcast { message } => {
                self.broadcast_messages.insert(message);
                let reply = Message::reply_broadcast(dest.into(), src.into(), body.msg_id);
                send_message(reply).await.map_err(|e| {
                    HandleMessageError::with_source(HandleMessageErrorKind::SendMessage, e)
                })?;
            }
            MessageContent::Read => {
                let reply = Message::reply_read(
                    dest.into(),
                    src.into(),
                    body.msg_id,
                    self.broadcast_messages.clone().into_iter().collect(),
                );
                send_message(reply).await.map_err(|e| {
                    HandleMessageError::with_source(HandleMessageErrorKind::SendMessage, e)
                })?;
            }
            MessageContent::Topology { .. } => {
                let reply = Message::reply_topology(dest.into(), src.into(), body.msg_id);
                send_message(reply).await.map_err(|e| {
                    HandleMessageError::with_source(HandleMessageErrorKind::SendMessage, e)
                })?;
            }
            _ => {
                // Nothing to do here.
            }
        };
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

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub(crate) enum HandleMessageErrorKind {
    #[error("unexpected message {0:?}")]
    UnexpectedMessage(MessageContent),
    #[error("cannot send message")]
    SendMessage,
}
