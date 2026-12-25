//! The part of Dev Resource Monitor that has no user interface: it reads CPU, memory and process
//! information, groups processes into development workloads, keeps a history and raises alerts.
//!
//! Privacy rules that hold everywhere in this crate:
//! - Environment variables are never read.
//! - Command lines are read only to recognise a fixed list of tools (see [`classify::tool_from_args`])
//!   and never leave [`collector`].
//! - Of a working directory, only the name of the project folder is kept.
//! - There is no code that ends or changes a process, and none that uses the network.

pub mod alerts;
pub mod classify;
pub mod collector;
pub mod history;
pub mod model;
pub mod monitor;
pub mod project;
pub mod settings;
