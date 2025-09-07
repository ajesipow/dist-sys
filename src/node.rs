use std::collections::HashMap;
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::Mutex;

use thiserror::Error;
use tokio::sync::mpsc;
use tokio::sync::mpsc::Sender;
use tracing_log_error::log_error;

use crate::generic_error::InternalError;
use crate::gossip::run_gossip;
use crate::message::Message;
use crate::message::MessageContent;
use crate::primitives::BroadcastMessage;
use crate::primitives::NodeId;
use crate::utils::read_message;
use crate::utils::run_sender;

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
        let (message_sender, rx) = mpsc::channel::<Message>(100);
        tokio::spawn(run_sender(rx));
        let reply = Message::reply_init(dest.into(), src.into(), body.msg_id);
        message_sender.send(reply).await.map_err(|e| {
            InitializationError::with_source(InitializationErrorKind::SendMessage, e)
        })?;
        Ok(Node {
            id: node_id,
            broadcast_messages: Arc::new(Mutex::new(
                node_ids
                    .into_iter()
                    .map(|n| (n, Default::default()))
                    .collect(),
            )),
            message_sender,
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
    id: NodeId,
    broadcast_messages: Arc<Mutex<HashMap<NodeId, HashSet<BroadcastMessage>>>>,
    message_sender: Sender<Message>,
}

impl Node {
    pub(crate) fn id(&self) -> &NodeId {
        &self.id
    }

    /// Runs a node until stopped.
    pub(crate) async fn run(&mut self) -> Result<(), RunError> {
        let broadcast_messages = Arc::clone(&self.broadcast_messages);
        tokio::spawn(run_gossip(
            broadcast_messages,
            self.id.clone(),
            self.message_sender.clone(),
        ));

        loop {
            match read_message().await {
                Ok(m) => {
                    self.handle_message(m)
                        .await
                        .map_err(|e| RunError::with_source(RunErrorKind::HandleMessage, e))?;
                }
                Err(e) => {
                    log_error!(e)
                }
            }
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
                self.message_sender.send(reply).await.map_err(|e| {
                    HandleMessageError::with_source(HandleMessageErrorKind::SendMessage, e)
                })?;
            }
            MessageContent::Broadcast { message } => {
                self.broadcast_messages
                    .lock()
                    .map_err(|_| HandleMessageError::new(HandleMessageErrorKind::MessagesLock))?
                    .get_mut(&self.id)
                    .map(|set| set.insert(message));
                let reply = Message::reply_broadcast(dest.into(), src.into(), body.msg_id);
                self.message_sender.send(reply).await.map_err(|e| {
                    HandleMessageError::with_source(HandleMessageErrorKind::SendMessage, e)
                })?;
            }
            MessageContent::Read => {
                let reply = Message::reply_read(
                    dest.into(),
                    src.into(),
                    body.msg_id,
                    self.broadcast_messages
                        .lock()
                        .map_err(|_| HandleMessageError::new(HandleMessageErrorKind::MessagesLock))?
                        .get(&self.id)
                        .ok_or(HandleMessageError::new(
                            HandleMessageErrorKind::NodeNotFoundInMessageMap,
                        ))?
                        .clone()
                        .into_iter()
                        .collect(),
                );
                self.message_sender.send(reply).await.map_err(|e| {
                    HandleMessageError::with_source(HandleMessageErrorKind::SendMessage, e)
                })?;
            }
            MessageContent::Topology { .. } => {
                let reply = Message::reply_topology(dest.into(), src.into(), body.msg_id);
                self.message_sender.send(reply).await.map_err(|e| {
                    HandleMessageError::with_source(HandleMessageErrorKind::SendMessage, e)
                })?;
            }
            MessageContent::Gossip { messages } => {
                // We extend the broadcast messages for our own node, but also for the sender node,
                // so that we do not send the same messages to that node again.
                let mut lock = self
                    .broadcast_messages
                    .lock()
                    .map_err(|_| HandleMessageError::new(HandleMessageErrorKind::MessagesLock))?;
                lock.get_mut(&self.id)
                    .ok_or(HandleMessageError::new(
                        HandleMessageErrorKind::NodeNotFoundInMessageMap,
                    ))?
                    .extend(messages.clone());
                lock.entry(src.into()).or_default().extend(messages);
                drop(lock);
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
    #[error("cannot handle message")]
    HandleMessage,
}

pub(crate) type HandleMessageError = InternalError<HandleMessageErrorKind>;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub(crate) enum HandleMessageErrorKind {
    #[error("unexpected message {0:?}")]
    UnexpectedMessage(MessageContent),
    #[error("currnet node not found in message map")]
    NodeNotFoundInMessageMap,
    #[error("cannot send message")]
    SendMessage,
    #[error("cannot get broadcast messages lock")]
    MessagesLock,
}
