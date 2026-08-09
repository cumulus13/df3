//! Cross-platform disk / filesystem enumeration.
//!
//! Supported natively:
//! - Linux & Android: `/proc/mounts` + `statvfs(2)`
//! - macOS / iOS: `getfsstat(2)`
//! - Windows: `GetLogicalDrives` + `GetDiskFreeSpaceExW` + `GetVolumeInformationW`
//! - Other Unix (*BSD, illumos, ...): falls back to parsing system `df -Pk`

use crate::error::Result;
use serde::Serialize;

#[cfg(any(target_os = "linux", target_os = "android"))]
#[path = "platform/linux.rs"]
mod platform;

#[cfg(any(target_os = "macos", target_os = "ios"))]
#[path = "platform/macos.rs"]
mod platform;

#[cfg(windows)]
#[path = "platform/windows.rs"]
mod platform;

#[cfg(all(
    unix,
    not(any(target_os = "linux", target_os = "android", target_os = "macos", target_os = "ios"))
))]
#[path = "platform/fallback_unix.rs"]
mod platform;

/// One row of `df3` output: a single mounted filesystem.
#[derive(Debug, Clone, Serialize)]
pub struct DiskInfo {
    /// Source device / share, e.g. `/dev/sda1`, `C:`, `tmpfs`.
    pub device: String,
    /// Mount point / drive path.
    pub mount_point: String,
    /// Filesystem type, e.g. `ext4`, `apfs`, `ntfs`.
    pub fs_type: String,
    /// Total capacity in bytes.
    pub total: u64,
    /// Used space in bytes.
    pub used: u64,
    /// Space available to an unprivileged user, in bytes (may be less than
    /// `total - used` due to reserved blocks).
    pub available: u64,
    /// Total inodes, if the platform reports them (0 if unknown/unsupported).
    pub inodes_total: u64,
    /// Used inodes.
    pub inodes_used: u64,
    /// Available inodes.
    pub inodes_available: u64,
    /// Whether this looks like a removable / mobile storage volume.
    pub removable: bool,
}

impl DiskInfo {
    /// Percentage of space used, `0.0..=100.0`. Mirrors classic `df`
    /// semantics: based on `used / (used + available)`, not `used / total`,
    /// so reserved superuser blocks don't make a fresh disk read >0%.
    pub fn percent_used(&self) -> f64 {
        let denom = self.used + self.available;
        if denom == 0 {
            0.0
        } else {
            (self.used as f64 / denom as f64) * 100.0
        }
    }

    /// Percentage of inodes used, `0.0..=100.0`, or `0.0` if the platform
    /// doesn't report inode counts.
    pub fn inode_percent_used(&self) -> f64 {
        let denom = self.inodes_used + self.inodes_available;
        if denom == 0 {
            0.0
        } else {
            (self.inodes_used as f64 / denom as f64) * 100.0
        }
    }

    /// `true` if the platform gave us usable inode counts.
    pub fn has_inode_info(&self) -> bool {
        self.inodes_total > 0
    }
}

/// Options controlling which filesystems are returned.
#[derive(Debug, Clone, Default)]
pub struct ListOptions {
    /// Include pseudo/zero-size filesystems (proc, sysfs, cgroup, ...).
    pub all: bool,
    /// Only include these filesystem types (empty = no filter).
    pub include_types: Vec<String>,
    /// Exclude these filesystem types.
    pub exclude_types: Vec<String>,
    /// Only include these specific paths/mount points (empty = no filter).
    pub only_paths: Vec<String>,
}

/// Enumerate all mounted filesystems on the current platform.
pub fn list_disks(opts: &ListOptions) -> Result<Vec<DiskInfo>> {
    let mut disks = platform::raw_list()?;

    if !opts.all {
        disks.retain(|d| d.total > 0);
    }
    if !opts.include_types.is_empty() {
        disks.retain(|d| {
            opts.include_types
                .iter()
                .any(|t| t.eq_ignore_ascii_case(&d.fs_type))
        });
    }
    if !opts.exclude_types.is_empty() {
        disks.retain(|d| {
            !opts
                .exclude_types
                .iter()
                .any(|t| t.eq_ignore_ascii_case(&d.fs_type))
        });
    }
    if !opts.only_paths.is_empty() {
        disks.retain(|d| {
            opts.only_paths
                .iter()
                .any(|p| p == &d.mount_point || p == &d.device)
        });
    }

    disks.sort_by(|a, b| a.mount_point.cmp(&b.mount_point));
    Ok(disks)
}

/// Look up the filesystem that contains `path` (like `df /some/file`),
/// by finding the mounted filesystem with the longest matching prefix.
pub fn disk_for_path(path: &str, opts: &ListOptions) -> Result<Option<DiskInfo>> {
    let mut all_opts = opts.clone();
    all_opts.only_paths.clear();
    all_opts.all = true;
    let disks = list_disks(&all_opts)?;

    let canon = std::fs::canonicalize(path)
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| path.replace('\\', "/"));

    let best = disks
        .into_iter()
        .filter(|d| {
            let mp = d.mount_point.replace('\\', "/");
            canon == mp || canon.starts_with(&format!("{}/", mp.trim_end_matches('/'))) || mp == "/"
        })
        .max_by_key(|d| d.mount_point.len());

    Ok(best)
}
