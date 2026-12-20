//! Core logic for BountyLab: lab format parsing, loading, and validation.

pub mod compose;
pub mod docker;
pub mod error;
pub mod hosts;
pub mod index;
pub mod lab;
pub mod loader;
pub mod process;
pub mod progress;
pub mod proxy;
pub mod run;
pub mod system;
pub mod update;

pub use error::LabError;
pub use lab::{Account, Bug, Difficulty, Hint, Lab, LabSource, Scope, Severity};
pub use loader::{
    LabScan, find_lab, find_labs_dir, load_all, load_all_with_dirs, load_one, scan_labs,
    scan_labs_with_dirs,
};
