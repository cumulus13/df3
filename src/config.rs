//! Config file support.
//!
//! df3 reads an optional TOML config file for default color thresholds,
//! header color, and custom emoji, with an optional per-platform override
//! block. CLI flags always win over the config file.
//!
//! Search order (first match wins), unless `--config <path>` is given:
//! 1. `$DF3_CONFIG` environment variable
//! 2. `./df3.toml` (current directory)
//! 3. the OS user-config directory: `df3/config.toml`
//!    - Linux/Android: `$XDG_CONFIG_HOME/df3/config.toml` or `~/.config/df3/config.toml`
//!    - macOS: `~/Library/Application Support/df3/config.toml`
//!    - Windows: `%APPDATA%\df3\config.toml`
//!
//! ```toml
//! # df3.toml
//! [colors]
//! thresholds = ["50=#00FFFF", "85=#FF00FF", "95=#FF0000"]
//! header_color = "#00AFFF"
//!
//! [emoji]
//! enabled = true
//! [emoji.icons]
//! root = "🐧"
//! network = "☁️"
//! [emoji.severity]
//! critical = "💀"
//!
//! [display]
//! bar_width = 24
//!
//! # Overrides applied only when running on that OS (merged over the
//! # sections above). Keys: linux, android, macos, ios, windows,
//! # freebsd, openbsd, netbsd, dragonfly.
//! [platform.android]
//! [platform.android.emoji.icons]
//! root = "🤖"
//! [platform.android.colors]
//! thresholds = ["40=#00FF00", "80=#FFFF00", "95=#FF0000"]
//!
//! [platform.windows]
//! [platform.windows.colors]
//! header_color = "#0078D4"
//! ```

use crate::error::{Df3Error, Result};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Deserialize, Default, Clone)]
pub struct ColorConfig {
    #[serde(default)]
    pub thresholds: Vec<String>,
    #[serde(default)]
    pub header_color: Option<String>,
}

#[derive(Debug, Deserialize, Default, Clone)]
pub struct EmojiConfig {
    #[serde(default)]
    pub enabled: Option<bool>,
    #[serde(default)]
    pub icons: HashMap<String, String>,
    #[serde(default)]
    pub severity: HashMap<String, String>,
}

#[derive(Debug, Deserialize, Default, Clone)]
pub struct DisplayConfig {
    #[serde(default)]
    pub bar_width: Option<usize>,
    #[serde(default)]
    pub no_bar: Option<bool>,
    #[serde(default)]
    pub no_color: Option<bool>,
}

#[derive(Debug, Deserialize, Default, Clone)]
pub struct PlatformOverride {
    #[serde(default)]
    pub colors: Option<ColorConfig>,
    #[serde(default)]
    pub emoji: Option<EmojiConfig>,
    #[serde(default)]
    pub display: Option<DisplayConfig>,
}

#[derive(Debug, Deserialize, Default, Clone)]
pub struct Config {
    #[serde(default)]
    pub colors: ColorConfig,
    #[serde(default)]
    pub emoji: EmojiConfig,
    #[serde(default)]
    pub display: DisplayConfig,
    #[serde(default)]
    pub platform: HashMap<String, PlatformOverride>,
}

/// The current platform's config-file key, e.g. `"linux"`, `"android"`,
/// `"macos"`, `"windows"`.
pub fn current_platform_key() -> &'static str {
    // target_os already returns exactly these strings for the platforms
    // df3 supports, so no translation table is needed.
    std::env::consts::OS
}

impl Config {
    /// Load from `path` if given, otherwise search the default locations.
    /// Returns `Ok(None)` (not an error) when no config file is found.
    pub fn load(explicit_path: Option<&str>) -> Result<Option<Config>> {
        let path = match explicit_path {
            Some(p) => Some(PathBuf::from(p)),
            None => find_default_config(),
        };
        let Some(path) = path else { return Ok(None) };

        let text = std::fs::read_to_string(&path).map_err(Df3Error::Io)?;
        let mut cfg: Config = toml::from_str(&text)
            .map_err(|e| Df3Error::Config(format!("{}: {e}", path.display())))?;

        // Fold the matching platform override into the base config.
        if let Some(over) = cfg.platform.remove(current_platform_key()) {
            if let Some(c) = over.colors {
                if !c.thresholds.is_empty() {
                    cfg.colors.thresholds = c.thresholds;
                }
                if c.header_color.is_some() {
                    cfg.colors.header_color = c.header_color;
                }
            }
            if let Some(e) = over.emoji {
                if e.enabled.is_some() {
                    cfg.emoji.enabled = e.enabled;
                }
                for (k, v) in e.icons {
                    cfg.emoji.icons.insert(k, v);
                }
                for (k, v) in e.severity {
                    cfg.emoji.severity.insert(k, v);
                }
            }
            if let Some(d) = over.display {
                if d.bar_width.is_some() {
                    cfg.display.bar_width = d.bar_width;
                }
                if d.no_bar.is_some() {
                    cfg.display.no_bar = d.no_bar;
                }
                if d.no_color.is_some() {
                    cfg.display.no_color = d.no_color;
                }
            }
        }

        Ok(Some(cfg))
    }
}

fn find_default_config() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("DF3_CONFIG") {
        let p = PathBuf::from(p);
        if p.is_file() {
            return Some(p);
        }
    }

    let cwd_candidate = Path::new("df3.toml");
    if cwd_candidate.is_file() {
        return Some(cwd_candidate.to_path_buf());
    }

    if let Some(dir) = dirs::config_dir() {
        let candidate = dir.join("df3").join("config.toml");
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    None
}
