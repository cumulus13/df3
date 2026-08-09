//! # df3
//!
//! A modern, cross-platform, color- and emoji-aware replacement for the
//! classic Unix `df` utility. Usable as a library or via the `df3` binary.
//!
//! ```no_run
//! use df3::disk::{list_disks, ListOptions};
//!
//! let disks = list_disks(&ListOptions::default()).unwrap();
//! for d in disks {
//!     println!("{} {:.1}% used", d.mount_point, d.percent_used());
//! }
//! ```

pub mod color;
pub mod config;
pub mod disk;
pub mod error;
pub mod format;
pub mod icons;
pub mod output;

pub use disk::{disk_for_path, list_disks, DiskInfo, ListOptions};
pub use error::{Df3Error, Result};
