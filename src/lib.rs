//! # portscope
//!
//! A cross-platform replacement for `netstat -anob | findstr`, `lsof -i` and
//! `fport`: it shows **which process owns which socket** and everything
//! known about that process, with color and emoji.
//!
//! The crate is a library plus two thin binaries (`portscope`, `fport`).
//! The pipeline is:
//!
//! 1. [`collect::snapshot`] — sockets from `netstat2`, processes from `sysinfo`
//! 2. [`filter::Filter`] — query selectors and flags
//! 3. [`analysis`] — sorting and summary
//! 4. [`render`] — cards, table, JSON, CSV
//!
//! See `docs/ARCHITECTURE.md` in the repository for diagrams.

pub mod analysis;
pub mod app;
pub mod cli;
pub mod collect;
pub mod error;
pub mod filter;
pub mod model;
pub mod render;
pub mod services;
pub mod style;
pub mod units;

pub use app::run;
pub use error::{Error, Result};
