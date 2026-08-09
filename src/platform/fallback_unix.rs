//! Fallback backend for Unix platforms without a dedicated implementation
//! (FreeBSD, OpenBSD, NetBSD, DragonFly, illumos, etc).
//!
//! Shells out to the system `df -Pk` (POSIX output, 1024-byte blocks),
//! which every Unix ships, and parses its stable columnar format. This is
//! a pragmatic fallback, not the primary code path — Linux/Android, macOS
//! and Windows all use native syscalls (see sibling modules).

use crate::disk::DiskInfo;
use crate::error::{Df3Error, Result};
use std::process::Command;

pub fn raw_list() -> Result<Vec<DiskInfo>> {
    let output = Command::new("df")
        .arg("-Pk")
        .output()
        .map_err(|e| Df3Error::MountTable(format!("failed to run `df`: {e}")))?;

    if !output.status.success() {
        return Err(Df3Error::MountTable(
            "system `df -Pk` exited with an error".to_string(),
        ));
    }

    let text = String::from_utf8_lossy(&output.stdout);
    let mut out = Vec::new();

    for line in text.lines().skip(1) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 6 {
            continue;
        }
        let device = cols[0].to_string();
        let total_kb: u64 = cols[1].parse().unwrap_or(0);
        let used_kb: u64 = cols[2].parse().unwrap_or(0);
        let avail_kb: u64 = cols[3].parse().unwrap_or(0);
        // cols[4] is capacity%, cols[5..] is the mount point (may contain spaces,
        // already merged back below since split_whitespace loses them - best effort).
        let mount_point = cols[5..].join(" ");

        out.push(DiskInfo {
            device,
            mount_point: mount_point.clone(),
            fs_type: "unknown".to_string(),
            total: total_kb.saturating_mul(1024),
            used: used_kb.saturating_mul(1024),
            available: avail_kb.saturating_mul(1024),
            inodes_total: 0,
            inodes_used: 0,
            inodes_available: 0,
            removable: mount_point.contains("removable") || mount_point.contains("/media"),
        });
    }

    Ok(out)
}
