//! Human-readable byte size formatting.

/// Which unit family to use when rendering a byte count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeUnit {
    /// Raw bytes, no scaling.
    Bytes,
    /// Base-1024 units (KiB, MiB, GiB, ...) - the `-h` default.
    Binary,
    /// Base-1000 units (KB, MB, GB, ...) - the `-H`/`--si` mode.
    Si,
    /// Fixed block size in bytes, e.g. classic `-B 1K`.
    Blocks(u64),
}

const BINARY_UNITS: [&str; 9] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB", "ZiB", "YiB"];
const SI_UNITS: [&str; 9] = ["B", "KB", "MB", "GB", "TB", "PB", "EB", "ZB", "YB"];

/// Format `bytes` according to `unit`.
pub fn human_size(bytes: u64, unit: SizeUnit) -> String {
    match unit {
        SizeUnit::Bytes => bytes.to_string(),
        SizeUnit::Binary => scale(bytes, 1024.0, &BINARY_UNITS),
        SizeUnit::Si => scale(bytes, 1000.0, &SI_UNITS),
        SizeUnit::Blocks(block) => {
            let block = block.max(1);
            let blocks = (bytes + block - 1) / block; // ceil division, like df
            blocks.to_string()
        }
    }
}

fn scale(bytes: u64, base: f64, units: &[&str]) -> String {
    if bytes == 0 {
        return format!("0{}", units[0]);
    }
    let mut value = bytes as f64;
    let mut idx = 0usize;
    while value >= base && idx < units.len() - 1 {
        value /= base;
        idx += 1;
    }
    if idx == 0 {
        format!("{value:.0}{}", units[idx])
    } else if value < 10.0 {
        format!("{value:.1}{}", units[idx])
    } else {
        format!("{value:.0}{}", units[idx])
    }
}

/// Parse a block-size string like `1K`, `4096`, `1M`, `1G` into bytes.
pub fn parse_block_size(s: &str) -> Option<u64> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    let (num_part, suffix) = s.split_at(
        s.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(s.len()),
    );
    let num: f64 = num_part.parse().ok()?;
    let mult: f64 = match suffix.to_ascii_uppercase().as_str() {
        "" | "B" => 1.0,
        "K" | "KB" | "KIB" => 1024.0,
        "M" | "MB" | "MIB" => 1024.0f64.powi(2),
        "G" | "GB" | "GIB" => 1024.0f64.powi(3),
        "T" | "TB" | "TIB" => 1024.0f64.powi(4),
        _ => return None,
    };
    Some((num * mult).round() as u64)
}

/// Render a horizontal usage bar of `width` cells, `filled` in `[0.0,1.0]`.
pub fn usage_bar(filled: f64, width: usize) -> String {
    let width = width.max(1);
    let filled = filled.clamp(0.0, 1.0);
    let filled_cells = ((filled * width as f64).round() as usize).min(width);
    let mut bar = String::with_capacity(width);
    for _ in 0..filled_cells {
        bar.push('\u{2588}'); // █
    }
    for _ in filled_cells..width {
        bar.push('\u{2591}'); // ░
    }
    bar
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binary_scaling() {
        assert_eq!(human_size(0, SizeUnit::Binary), "0B");
        assert_eq!(human_size(1024, SizeUnit::Binary), "1.0KiB");
        assert_eq!(human_size(1536, SizeUnit::Binary), "1.5KiB");
        assert_eq!(human_size(1024 * 1024 * 1024, SizeUnit::Binary), "1.0GiB");
    }

    #[test]
    fn si_scaling() {
        assert_eq!(human_size(1000, SizeUnit::Si), "1.0KB");
        assert_eq!(human_size(1_000_000, SizeUnit::Si), "1.0MB");
    }

    #[test]
    fn block_size_parsing() {
        assert_eq!(parse_block_size("1K"), Some(1024));
        assert_eq!(parse_block_size("4096"), Some(4096));
        assert_eq!(parse_block_size("1G"), Some(1024 * 1024 * 1024));
        assert_eq!(parse_block_size("bogus"), None);
    }

    #[test]
    fn bar_bounds() {
        assert_eq!(usage_bar(0.0, 10).chars().filter(|&c| c == '\u{2588}').count(), 0);
        assert_eq!(usage_bar(1.0, 10).chars().filter(|&c| c == '\u{2588}').count(), 10);
        assert_eq!(usage_bar(0.5, 10).chars().filter(|&c| c == '\u{2588}').count(), 5);
    }
}
