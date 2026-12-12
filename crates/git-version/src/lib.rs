//! The version string the menu and Space Trucking show.
//!
//! A crate to itself because it goes stale with every commit, and everything
//! that depends on it rebuilds when it does: keep that to what shows it.

/// `git describe` version, embedded by `build.rs`.
pub const VERSION: &str = env!("GIT_DESCRIBE_VERSION");
