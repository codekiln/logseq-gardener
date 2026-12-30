//! The Logseq Gardener language server.
//!
//! [`run`] serves the Language Server Protocol over standard input and output, through one
//! server that every editor of the garden shares, and [`run_alone`] serves one editor in its
//! own process. This package only translates: every garden query lives in
//! [`logseq_gardener_sdk::index`], and the modules here turn protocol messages into calls on
//! it and its answers back into protocol messages.
//!
//! To add an editor feature, add a module under `features/`, give it a line in
//! [`dispatch`] and advertise it in [`capabilities`]. Convert every position and path with
//! [`positions`].

mod capabilities;
mod clock;
mod dispatch;
mod features;
mod memory;
pub mod poll;
mod positions;
mod progress;
mod server;
mod shared;
pub mod socket;

pub use server::{Exit, Sharing, serve, serve_shared};
pub use shared::{IDLE_EXIT_VARIABLE, run, run_alone, run_server};

/// The version of the language server package.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
