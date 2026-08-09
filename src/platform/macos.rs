//! macOS & iOS backend: `getfsstat(2)`.
//!
//! `getfsstat` returns the full mount table *and* usage statistics for
//! every mounted filesystem in one syscall, so no separate `statvfs` pass
//! is needed.

use crate::disk::DiskInfo;
use crate::error::{Df3Error, Result};
use std::ffi::CStr;

pub fn raw_list() -> Result<Vec<DiskInfo>> {
    unsafe {
        let count = libc::getfsstat(std::ptr::null_mut(), 0, libc::MNT_NOWAIT);
        if count < 0 {
            return Err(Df3Error::MountTable(
                std::io::Error::last_os_error().to_string(),
            ));
        }
        let count = count as usize;
        if count == 0 {
            return Ok(Vec::new());
        }

        let bufsize = (count * std::mem::size_of::<libc::statfs>()) as libc::c_int;
        let mut buf: Vec<libc::statfs> = Vec::with_capacity(count);
        let got = libc::getfsstat(buf.as_mut_ptr(), bufsize, libc::MNT_NOWAIT);
        if got < 0 {
            return Err(Df3Error::MountTable(
                std::io::Error::last_os_error().to_string(),
            ));
        }
        buf.set_len(got as usize);

        let mut out = Vec::with_capacity(buf.len());
        for s in &buf {
            let device = CStr::from_ptr(s.f_mntfromname.as_ptr())
                .to_string_lossy()
                .into_owned();
            let mount_point = CStr::from_ptr(s.f_mntonname.as_ptr())
                .to_string_lossy()
                .into_owned();
            let fs_type = CStr::from_ptr(s.f_fstypename.as_ptr())
                .to_string_lossy()
                .into_owned();

            let bsize = s.f_bsize as u64;
            let total = bsize.saturating_mul(s.f_blocks as u64);
            let free = bsize.saturating_mul(s.f_bfree as u64);
            let avail = bsize.saturating_mul(s.f_bavail as u64);
            let used = total.saturating_sub(free);

            let inodes_total = s.f_files as u64;
            let inodes_free = s.f_ffree as u64;
            let inodes_used = inodes_total.saturating_sub(inodes_free);

            let removable = fs_type.eq_ignore_ascii_case("exfat")
                || fs_type.eq_ignore_ascii_case("msdos")
                || mount_point.starts_with("/Volumes/");

            out.push(DiskInfo {
                device,
                mount_point,
                fs_type,
                total,
                used,
                available: avail,
                inodes_total,
                inodes_used,
                inodes_available: inodes_free,
                removable,
            });
        }
        Ok(out)
    }
}
