//! MusiQ core: audio, library and queue. Independent of the UI (ARCHITECTURE.md §2).

use std::sync::Arc;

pub mod api;
mod audio;
mod controller;
mod download;
mod engine;
mod library;
mod loudness;
mod playlists;
mod plays;
pub mod queue;
#[cfg(test)]
mod testing;
mod watcher;

pub use engine::{Core, Remote, start};
pub use library::store::Dirs;

/// The core's "new event available" notification: it knows nothing about the UI framework.
pub type Notify = Arc<dyn Fn() + Send + Sync>;
