//! Hex color parsing and ANSI truecolor helpers.
//!
//! df3 lets users pick arbitrary `#RRGGBB` colors for usage thresholds,
//! headers, borders, etc. Everything renders as 24-bit ("truecolor")
//! ANSI escapes, which is supported by essentially every modern terminal
//! emulator on Linux, macOS, Windows Terminal, and Termux on Android.

use crate::error::{Df3Error, Result};
use std::fmt;
use std::str::FromStr;

/// A simple RGB color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Foreground truecolor ANSI escape sequence.
    pub fn fg(self) -> String {
        format!("\x1b[38;2;{};{};{}m", self.r, self.g, self.b)
    }

    /// Background truecolor ANSI escape sequence.
    pub fn bg(self) -> String {
        format!("\x1b[48;2;{};{};{}m", self.r, self.g, self.b)
    }

    /// Linear interpolation between two colors, `t` in `[0.0, 1.0]`.
    pub fn lerp(self, other: Rgb, t: f64) -> Rgb {
        let t = t.clamp(0.0, 1.0);
        let lerp_ch = |a: u8, b: u8| -> u8 {
            (a as f64 + (b as f64 - a as f64) * t).round() as u8
        };
        Rgb::new(
            lerp_ch(self.r, other.r),
            lerp_ch(self.g, other.g),
            lerp_ch(self.b, other.b),
        )
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }
}

impl FromStr for Rgb {
    type Err = Df3Error;

    fn from_str(s: &str) -> Result<Self> {
        let hex = s.trim().trim_start_matches('#');
        let hex = if hex.len() == 3 {
            // Expand shorthand #0FA -> #00FFAA
            hex.chars()
                .flat_map(|c| [c, c])
                .collect::<String>()
        } else {
            hex.to_string()
        };
        if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(Df3Error::InvalidHexColor(s.to_string()));
        }
        let r = u8::from_str_radix(&hex[0..2], 16)
            .map_err(|_| Df3Error::InvalidHexColor(s.to_string()))?;
        let g = u8::from_str_radix(&hex[2..4], 16)
            .map_err(|_| Df3Error::InvalidHexColor(s.to_string()))?;
        let b = u8::from_str_radix(&hex[4..6], 16)
            .map_err(|_| Df3Error::InvalidHexColor(s.to_string()))?;
        Ok(Rgb::new(r, g, b))
    }
}

/// Reset all SGR attributes.
pub const RESET: &str = "\x1b[0m";
/// Bold text.
pub const BOLD: &str = "\x1b[1m";
/// Dim text.
pub const DIM: &str = "\x1b[2m";

/// A single usage-percentage threshold -> color mapping, e.g. `90=#FF0000`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Threshold {
    pub percent: f64,
    pub color: Rgb,
}

impl FromStr for Threshold {
    type Err = Df3Error;

    fn from_str(s: &str) -> Result<Self> {
        let (pct_str, color_str) = s
            .split_once('=')
            .ok_or_else(|| Df3Error::InvalidThresholdSpec(s.to_string()))?;
        let percent: f64 = pct_str
            .trim()
            .parse()
            .map_err(|_| Df3Error::InvalidThresholdSpec(s.to_string()))?;
        let color = Rgb::from_str(color_str.trim())
            .map_err(|_| Df3Error::InvalidThresholdSpec(s.to_string()))?;
        Ok(Threshold { percent, color })
    }
}

/// A gradient/threshold palette used to color the usage bar and percentage.
#[derive(Debug, Clone)]
pub struct Palette {
    /// Sorted ascending by `percent`.
    pub thresholds: Vec<Threshold>,
}

impl Default for Palette {
    fn default() -> Self {
        Palette {
            thresholds: vec![
                Threshold { percent: 0.0, color: Rgb::new(0x2E, 0xCC, 0x71) }, // green
                Threshold { percent: 60.0, color: Rgb::new(0xF1, 0xC4, 0x0F) }, // yellow
                Threshold { percent: 80.0, color: Rgb::new(0xE6, 0x7E, 0x22) }, // orange
                Threshold { percent: 90.0, color: Rgb::new(0xE7, 0x4C, 0x3C) }, // red
                Threshold { percent: 97.0, color: Rgb::new(0xFF, 0x00, 0xFF) }, // magenta (critical)
            ],
        }
    }
}

impl Palette {
    /// Build a palette from user-supplied thresholds; falls back to defaults
    /// when `specs` is empty. Thresholds are sorted by percent ascending.
    pub fn from_specs(specs: &[Threshold]) -> Palette {
        if specs.is_empty() {
            return Palette::default();
        }
        let mut thresholds = specs.to_vec();
        thresholds.sort_by(|a, b| a.percent.partial_cmp(&b.percent).unwrap());
        Palette { thresholds }
    }

    /// Resolve the color for a given usage percentage, interpolating
    /// smoothly between the two bracketing thresholds.
    pub fn color_for(&self, percent: f64) -> Rgb {
        if self.thresholds.is_empty() {
            return Rgb::new(0xFF, 0xFF, 0xFF);
        }
        if percent <= self.thresholds[0].percent {
            return self.thresholds[0].color;
        }
        let last = self.thresholds.last().unwrap();
        if percent >= last.percent {
            return last.color;
        }
        for pair in self.thresholds.windows(2) {
            let (lo, hi) = (pair[0], pair[1]);
            if percent >= lo.percent && percent <= hi.percent {
                let span = hi.percent - lo.percent;
                let t = if span > 0.0 { (percent - lo.percent) / span } else { 0.0 };
                return lo.color.lerp(hi.color, t);
            }
        }
        last.color
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hex_with_and_without_hash() {
        assert_eq!(Rgb::from_str("#00FFFF").unwrap(), Rgb::new(0, 255, 255));
        assert_eq!(Rgb::from_str("00FFFF").unwrap(), Rgb::new(0, 255, 255));
        assert_eq!(Rgb::from_str("#0ff").unwrap(), Rgb::new(0, 255, 255));
    }

    #[test]
    fn rejects_invalid_hex() {
        assert!(Rgb::from_str("#GGGGGG").is_err());
        assert!(Rgb::from_str("#FFF FFF").is_err());
        assert!(Rgb::from_str("").is_err());
    }

    #[test]
    fn threshold_parses() {
        let t = Threshold::from_str("90=#FF0000").unwrap();
        assert_eq!(t.percent, 90.0);
        assert_eq!(t.color, Rgb::new(255, 0, 0));
    }

    #[test]
    fn palette_endpoints() {
        let p = Palette::default();
        assert_eq!(p.color_for(0.0), p.thresholds[0].color);
        assert_eq!(p.color_for(100.0), p.thresholds.last().unwrap().color);
    }
}
