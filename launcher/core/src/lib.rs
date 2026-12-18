//! Core logic for BountyLab: lab format parsing, loading, and validation.

pub mod error;
pub mod lab;
pub mod loader;

pub use error::LabError;
pub use lab::{Account, Bug, Difficulty, Hint, Lab, Scope, Severity};
pub use loader::{find_labs_dir, load_all, load_one};
