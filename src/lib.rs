//! SigmaOS repod component.
//!
//! Rust implementation of `archlinux/repod`: the repository database file
//! formats used by Arch package mirrors — `repod.conf` configuration and
//! `repod.db`-style package listing files.
//!
//! Upstream `repod` is a small file-based repo db tool; this port models
//! its config + listing file formats and provides parse/validate/write
//! operations usable by mirror tooling.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod error;
pub mod model;

pub use error::RepodError;
pub use model::{parse_config, parse_db, render_db, DbEntry, RepodConfig, RepodDb};
