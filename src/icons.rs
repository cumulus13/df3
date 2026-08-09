//! Emoji icon selection, based on filesystem type and usage level.
//!
//! Every icon here has a stable *category key* (`"root"`, `"network"`,
//! `"critical"`, ...) that a config file can override — see
//! [`crate::config::EmojiConfig`]. The hardcoded glyphs below are just the
//! defaults used when no override is present for that key.

use std::collections::HashMap;

/// Classify a mounted filesystem into a stable category key, independent
/// of which glyph ends up representing it.
pub fn category_for(fs_type: &str, mount_point: &str, device: &str) -> &'static str {
    let fs = fs_type.to_ascii_lowercase();
    let mp = mount_point.to_ascii_lowercase();
    let dev = device.to_ascii_lowercase();

    if fs.contains("nfs") || fs.contains("cifs") || fs.contains("smb") || fs.contains("9p") {
        "network"
    } else if fs.contains("iso9660") || fs.contains("udf") {
        "optical"
    } else if fs.contains("tmpfs") || fs.contains("ramfs") {
        "tmpfs"
    } else if fs.contains("squashfs") || fs.contains("overlay") || fs.contains("aufs") {
        "overlay"
    } else if fs.contains("fat")
        || fs.contains("exfat")
        || dev.contains("mmcblk")
        || mp.contains("/sdcard")
        || mp.contains("/storage/emulated")
        || mp.starts_with("/storage/")
    {
        "removable"
    } else if mp == "/" || mp.eq_ignore_ascii_case("c:\\") {
        "root"
    } else if mp.contains("boot") || mp.contains("efi") {
        "boot"
    } else if mp.contains("home") || mp.contains("users") {
        "home"
    } else if dev.starts_with("/dev/loop") {
        "loop"
    } else {
        "default"
    }
}

fn default_glyph(category: &str) -> &'static str {
    match category {
        "network" => "\u{1F310}",       // 🌐
        "optical" => "\u{1F4BF}",       // 💿
        "tmpfs" => "\u{26A1}",          // ⚡
        "overlay" => "\u{1F4E6}",       // 📦
        "removable" => "\u{1F4F1}",     // 📱
        "root" => "\u{1F5A5}\u{FE0F}",  // 🖥️
        "boot" => "\u{1F680}",          // 🚀
        "home" => "\u{1F3E0}",          // 🏠
        "loop" => "\u{1F501}",          // 🔁
        _ => "\u{1F4BE}",               // 💾
    }
}

/// Pick the icon for a filesystem, checking `overrides` (from a config
/// file's `[emoji.icons]` table) before falling back to the built-in
/// default for that category.
pub fn icon_for(
    fs_type: &str,
    mount_point: &str,
    device: &str,
    overrides: &HashMap<String, String>,
) -> String {
    let category = category_for(fs_type, mount_point, device);
    overrides
        .get(category)
        .cloned()
        .unwrap_or_else(|| default_glyph(category).to_string())
}

fn default_severity_glyph(category: &str) -> &'static str {
    match category {
        "critical" => "\u{1F6A8}", // 🚨
        "high" => "\u{26D4}",      // ⛔
        "warn" => "\u{26A0}\u{FE0F}", // ⚠️
        "low" => "\u{1F7E1}",      // 🟡
        _ => "\u{2705}",           // ✅ "ok"
    }
}

/// Classify a usage percentage into a stable severity category key.
pub fn severity_category(percent: f64) -> &'static str {
    if percent >= 97.0 {
        "critical"
    } else if percent >= 90.0 {
        "high"
    } else if percent >= 80.0 {
        "warn"
    } else if percent >= 60.0 {
        "low"
    } else {
        "ok"
    }
}

/// Severity glyph for the usage percentage column, checking `overrides`
/// (from `[emoji.severity]`) before the built-in default.
pub fn severity_icon(percent: f64, overrides: &HashMap<String, String>) -> String {
    let category = severity_category(percent);
    overrides
        .get(category)
        .cloned()
        .unwrap_or_else(|| default_severity_glyph(category).to_string())
}
