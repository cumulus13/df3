//! Linux & Android backend: `/proc/mounts` + `statvfs(2)`.
//!
//! Works unmodified on Android (including Termux) because Android is a
//! Linux-kernel platform and bionic libc implements `statvfs`.

use crate::disk::DiskInfo;
use crate::error::{Df3Error, Result};
use std::ffi::CString;
use std::fs;
use std::mem::MaybeUninit;

pub fn raw_list() -> Result<Vec<DiskInfo>> {
    let contents = fs::read_to_string("/proc/mounts")
        .or_else(|_| fs::read_to_string("/etc/mtab"))
        .map_err(|e| Df3Error::MountTable(e.to_string()))?;

    let mut out = Vec::new();
    for line in contents.lines() {
        let mut fields = line.split_whitespace();
        let device = match fields.next() {
            Some(d) => d.to_string(),
            None => continue,
        };
        let raw_mount_point = match fields.next() {
            Some(m) => m.to_string(),
            None => continue,
        };
        let fs_type = fields.next().unwrap_or("unknown").to_string();
        let mount_point = unescape_octal(&raw_mount_point);

        let (total, used, available, inodes_total, inodes_used, inodes_available) =
            match statvfs_stats(&mount_point) {
                Some(s) => s,
                None => (0, 0, 0, 0, 0, 0),
            };

        let removable = is_removable(&device, &mount_point);

        out.push(DiskInfo {
            device,
            mount_point,
            fs_type,
            total,
            used,
            available,
            inodes_total,
            inodes_used,
            inodes_available,
            removable,
        });
    }

    // Keep the last mount for any duplicate mount point (bind mounts /
    // overlays stack; the most recent entry is what's actually visible).
    let mut dedup: Vec<DiskInfo> = Vec::with_capacity(out.len());
    for d in out {
        if let Some(existing) = dedup.iter_mut().find(|x| x.mount_point == d.mount_point) {
            *existing = d;
        } else {
            dedup.push(d);
        }
    }

    Ok(dedup)
}

fn statvfs_stats(path: &str) -> Option<(u64, u64, u64, u64, u64, u64)> {
    let c_path = CString::new(path).ok()?;
    unsafe {
        let mut buf: MaybeUninit<libc::statvfs> = MaybeUninit::uninit();
        let ret = libc::statvfs(c_path.as_ptr(), buf.as_mut_ptr());
        if ret != 0 {
            return None;
        }
        let s = buf.assume_init();
        let frsize = if s.f_frsize > 0 { s.f_frsize as u64 } else { s.f_bsize as u64 };
        let total = frsize.saturating_mul(s.f_blocks as u64);
        let free = frsize.saturating_mul(s.f_bfree as u64);
        let avail = frsize.saturating_mul(s.f_bavail as u64);
        let used = total.saturating_sub(free);

        let inodes_total = s.f_files as u64;
        let inodes_free = s.f_ffree as u64;
        let inodes_avail = s.f_favail as u64;
        let inodes_used = inodes_total.saturating_sub(inodes_free);

        Some((total, used, avail, inodes_total, inodes_used, inodes_avail))
    }
}

fn is_removable(device: &str, mount_point: &str) -> bool {
    device.contains("mmcblk")
        || device.contains("/dev/sd") && mount_point.contains("/media")
        || mount_point.starts_with("/media/")
        || mount_point.starts_with("/run/media/")
        || mount_point.starts_with("/storage/")
        || mount_point.contains("/sdcard")
}

/// `/proc/mounts` escapes space, tab, backslash and newline as octal
/// `\ooo` sequences; undo that so paths render correctly.
fn unescape_octal(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 3 < bytes.len() {
            let maybe_octal = &s[i + 1..i + 4];
            if maybe_octal.len() == 3 && maybe_octal.bytes().all(|b| (b'0'..=b'7').contains(&b)) {
                if let Ok(val) = u8::from_str_radix(maybe_octal, 8) {
                    out.push(val);
                    i += 4;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}
