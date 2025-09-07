use thiserror::Error;
use tokio::io::AsyncBufReadExt;
use tokio::io::AsyncWriteExt;
use tokio::io::BufReader;
use tokio::io::stdin;
use tokio::io::stdout;
use tokio::sync::mpsc::Receiver;
use tracing::debug;
use tracing_log_error::log_error;

use crate::generic_error::InternalError;
use crate::message::Message;

/// Reads a message from standard input.
///
/// # Errors
/// Returns an error if we cannot read from stdin or the raw input cannot be serialized.
pub(crate) async fn read_message() -> Result<Message, ReadMessageError> {
    let mut buf = String::with_capacity(1024);
    let mut reader = BufReader::new(stdin());
    reader
        .read_line(&mut buf)
        .await
        .map_err(|e| ReadMessageError::with_source(ReadMessageErrorKind::StdInReadFail, e))?;
    debug!("received msg: {:?}", buf);
    let msg: Message = serde_json::from_str(&buf).map_err(|e| {
        ReadMessageError::with_source(ReadMessageErrorKind::Deserialization(buf), e)
    })?;
    Ok(msg)
}

pub(crate) async fn run_sender(mut rx: Receiver<Message>) {
    while let Some(msg) = rx.recv().await {
        let _ = send_message(msg).await;
    }
}

/// Sends a message to standard output.
///
/// # Errors
/// Returns an error if the message cannot be serialized or writing to stdout fails.
async fn send_message(msg: Message) -> Result<(), SendMessageError> {
    let mut serialized_msg = serde_json::to_string(&msg)
        .map_err(|e| SendMessageError::with_source(SendMessageErrorKind::Serialization, e))?;
    serialized_msg.push('\n');
    debug!("sending msg: {:?}", serialized_msg);
    let mut stdout = stdout();
    stdout
        .write_all(serialized_msg.as_bytes())
        .await
        .map_err(|e| {
            log_error!(e);
            SendMessageError::with_source(SendMessageErrorKind::StdOutWriteFail, e)
        })?;
    Ok(())
}

pub(crate) type ReadMessageError = InternalError<ReadMessageErrorKind>;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub(crate) enum ReadMessageErrorKind {
    #[error("cannot deserialize message: {0}")]
    Deserialization(String),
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
