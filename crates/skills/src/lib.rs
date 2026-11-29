//! Application-owned agent-skill library.
//!
//! This crate accepts the same source strings as `npx skills add`, fetches a
//! source into a temporary folder beside the application data, validates the
//! skill folders, and installs them under collection folders. It never writes
//! into a project repository and never runs the Node-based `skills` CLI.

mod catalog;
mod command;
mod discover;
mod hash;
mod install;

pub use catalog::{CatalogEntry, CATALOG};
pub use command::{parse_install_command, SkillRequest};
pub use discover::{DiscoveredSkill, SkillFrontmatter};
pub use hash::compute_hash;
pub use install::{install, remove, InstallReport, SkillError};
