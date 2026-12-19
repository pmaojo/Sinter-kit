//! Prepared sample state handles for realtime audio.
//!
//! The control side creates the state off the audio thread. The active audio side only borrows
//! or transfers an already prepared reference-counted handle.

use std::sync::Arc;

/// Immutable, fully prepared sample state owned by the audio graph while active.
#[derive(Debug)]
pub struct PreparedSampleState<T> {
    value: Arc<T>,
}

impl<T> PreparedSampleState<T> {
    /// Wraps a fully prepared state. Construction should happen off the audio thread.
    #[must_use]
    pub fn new(value: T) -> Self {
        Self {
            value: Arc::new(value),
        }
    }

    /// Borrows the prepared state without copying the payload.
    #[inline]
    #[must_use]
    pub fn get(&self) -> &T {
        &self.value
    }

    /// Clones only the reference-counted handle.
    #[must_use]
    pub fn handle(&self) -> Arc<T> {
        Arc::clone(&self.value)
    }

    /// Rebuilds a prepared state around an existing handle.
    #[must_use]
    pub const fn from_handle(value: Arc<T>) -> Self {
        Self { value }
    }
}

/// Active audio-thread view of an immutable prepared state.
#[derive(Debug)]
pub struct ActiveSampleState<T> {
    value: Arc<T>,
}

impl<T> ActiveSampleState<T> {
    /// Creates an active state from a prepared state.
    #[must_use]
    pub fn from_prepared(prepared: &PreparedSampleState<T>) -> Self {
        Self {
            value: prepared.handle(),
        }
    }

    /// Creates an active state from an owned handle.
    #[must_use]
    pub const fn from_handle(value: Arc<T>) -> Self {
        Self { value }
    }

    /// Borrows the active immutable state.
    #[inline]
    #[must_use]
    pub fn get(&self) -> &T {
        &self.value
    }

    /// Returns the handle for deferred reclamation.
    #[must_use]
    pub fn into_handle(self) -> Arc<T> {
        self.value
    }
}
