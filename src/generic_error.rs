use std::error::Error;

use thiserror::Error;

/// A generic error to use as the basis for
#[derive(Debug, Error)]
#[error("{kind:?}")]
pub(crate) struct InternalError<K> {
    pub kind: K,
    pub source: Option<Box<dyn Error + Send + Sync + 'static>>,
}

impl<K> InternalError<K> {
    /// Create a new `InternalError` without a `source`.
    pub fn new(kind: K) -> Self {
        Self { kind, source: None }
    }

    /// Create a new `InternalError` with a `source` to keep track of all underlying errors.
    pub fn with_source<E>(
        kind: K,
        source: E,
    ) -> Self
    where
        E: Into<Box<dyn std::error::Error + Send + Sync + 'static>>,
    {
        Self {
            kind,
            source: Some(source.into()),
        }
    }
}
