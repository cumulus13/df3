//! Windows backend: `GetLogicalDrives` + `GetDiskFreeSpaceExW` +
//! `GetVolumeInformationW` + `GetDriveTypeW`.

use crate::disk::DiskInfo;
use crate::error::Result;
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;

use windows_sys::Win32::Storage::FileSystem::{
    GetDiskFreeSpaceExW, GetDriveTypeW, GetVolumeInformationW, DRIVE_REMOVABLE,
};

pub fn raw_list() -> Result<Vec<DiskInfo>> {
    let mut out = Vec::new();
    let mask = unsafe { windows_sys::Win32::Storage::FileSystem::GetLogicalDrives() };
    if mask == 0 {
        return Ok(out);
    }

    for i in 0..26u32 {
        if mask & (1 << i) == 0 {
            continue;
        }
        let letter = (b'A' + i as u8) as char;
        let root = format!("{letter}:\\");
        let root_wide: Vec<u16> = root.encode_utf16().chain(std::iter::once(0)).collect();

        let drive_type = unsafe { GetDriveTypeW(root_wide.as_ptr()) };
        // Skip empty optical/removable drives that would otherwise hang or
        // fail with "device not ready".
        let mut free_bytes: u64 = 0;
        let mut total_bytes: u64 = 0;
        let mut total_free_bytes: u64 = 0;
        let ok = unsafe {
            GetDiskFreeSpaceExW(
                root_wide.as_ptr(),
                &mut free_bytes,
                &mut total_bytes,
                &mut total_free_bytes,
            )
        };
        if ok == 0 {
            continue; // not ready / no media / inaccessible
        }

        let mut fs_name_buf = [0u16; 64];
        let mut vol_name_buf = [0u16; 128];
        let mut serial: u32 = 0;
        let mut max_component_len: u32 = 0;
        let mut fs_flags: u32 = 0;
        let vol_ok = unsafe {
            GetVolumeInformationW(
                root_wide.as_ptr(),
                vol_name_buf.as_mut_ptr(),
                vol_name_buf.len() as u32,
                &mut serial,
                &mut max_component_len,
                &mut fs_flags,
                fs_name_buf.as_mut_ptr(),
                fs_name_buf.len() as u32,
            )
        };
        let fs_type = if vol_ok != 0 {
            wide_to_string(&fs_name_buf)
        } else {
            "unknown".to_string()
        };
        let vol_label = if vol_ok != 0 {
            wide_to_string(&vol_name_buf)
        } else {
            String::new()
        };

        let used = total_bytes.saturating_sub(total_free_bytes);
        let device = if vol_label.is_empty() {
            format!("{letter}:")
        } else {
            format!("{letter}: [{vol_label}]")
        };

        out.push(DiskInfo {
            device,
            mount_point: root,
            fs_type,
            total: total_bytes,
            used,
            available: free_bytes,
            inodes_total: 0,
            inodes_used: 0,
            inodes_available: 0,
            removable: drive_type == DRIVE_REMOVABLE,
        });
    }

    Ok(out)
}

fn wide_to_string(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    OsString::from_wide(&buf[..len]).to_string_lossy().into_owned()
}
