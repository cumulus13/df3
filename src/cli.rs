//! Command-line argument definitions.

use clap::{Parser, ValueEnum};
use clap_color_help::defaut_styles;

/// df3 - a modern, cross-platform, color- and emoji-aware `df`.
#[derive(Debug, Parser)]
#[command(
    name = "df3",
    author = "Hadi Cahyadi <cumulus13@gmail.com>",
    version,
    about = "A modern, cross-platform, color- and emoji-aware replacement for `df`",
    long_about = None,
    styles = defaut_styles()
)]
pub struct Cli {
    /// Specific paths or mount points to report on (default: all filesystems).
    pub paths: Vec<String>,

    /// Include pseudo/zero-size filesystems (proc, sysfs, cgroup, tmpfs, ...).
    #[arg(short = 'a', long = "all")]
    pub all: bool,

    /// Print sizes in human-readable binary units (KiB, MiB, GiB, ...). Default on for TTYs.
    #[arg(short = 'H', long = "human-readable")]
    pub human_readable: bool,

    /// Print sizes in SI (power-of-1000) units (KB, MB, GB, ...).
    #[arg(long = "si")]
    pub si: bool,

    /// Print sizes in raw bytes (overrides --human-readable/--si).
    #[arg(short = 'b', long = "bytes")]
    pub bytes: bool,

    /// Scale sizes by the given block size, e.g. `-B 1M`.
    #[arg(short = 'B', long = "block-size", value_name = "SIZE")]
    pub block_size: Option<String>,

    /// Show inode usage instead of block usage.
    #[arg(short = 'i', long = "inodes")]
    pub inodes: bool,

    /// Print the filesystem type column.
    #[arg(short = 'T', long = "print-type")]
    pub print_type: bool,

    /// Only include these filesystem types (repeatable).
    #[arg(short = 't', long = "type", value_name = "TYPE")]
    pub include_types: Vec<String>,

    /// Exclude these filesystem types (repeatable).
    #[arg(short = 'x', long = "exclude-type", value_name = "TYPE")]
    pub exclude_types: Vec<String>,

    /// Output format.
    #[arg(short = 'o', long = "output", value_enum, default_value_t = OutputFormat::Table)]
    pub output: OutputFormat,

    /// Sort rows by this field.
    #[arg(short = 's', long = "sort", value_enum, default_value_t = SortField::Mount)]
    pub sort: SortField,

    /// Reverse the sort order.
    #[arg(short = 'r', long = "reverse")]
    pub reverse: bool,

    /// Disable colored output.
    #[arg(long = "no-color")]
    pub no_color: bool,

    /// Force colored output even when not a TTY / NO_COLOR is set.
    #[arg(long = "color")]
    pub force_color: bool,

    /// Disable emoji icons.
    #[arg(long = "no-emoji")]
    pub no_emoji: bool,

    /// Disable the usage bar column.
    #[arg(long = "no-bar")]
    pub no_bar: bool,

    /// Width in cells of the usage bar column.
    #[arg(long = "bar-width", default_value_t = 20)]
    pub bar_width: usize,

    /// Custom usage-percentage color thresholds, e.g. `--threshold 90=#FF0000`.
    /// May be repeated; unspecified percentages interpolate between the
    /// nearest thresholds. Accepts hex like `#00FFFF` or `00FFFF`.
    #[arg(long = "threshold", value_name = "PERCENT=#RRGGBB")]
    pub thresholds: Vec<df3::color::Threshold>,

    /// Header/border color as a hex code, e.g. `#00FFFF`.
    #[arg(long = "header-color", value_name = "#RRGGBB")]
    pub header_color: Option<df3::color::Rgb>,

    /// Total table width; defaults to detected terminal width.
    #[arg(long = "width")]
    pub width: Option<usize>,

    /// Load settings (color thresholds, header color, custom emoji) from
    /// this TOML config file instead of searching the default locations.
    #[arg(long = "config", value_name = "PATH")]
    pub config: Option<String>,

    /// Ignore any config file (env var, ./df3.toml, or user config dir).
    #[arg(long = "no-config")]
    pub no_config: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum OutputFormat {
    /// Rich colored table (default for terminals).
    Table,
    /// Plain, script-friendly table (no color/emoji/borders).
    Plain,
    /// JSON array of objects.
    Json,
    /// CSV.
    Csv,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum SortField {
    Mount,
    Device,
    Fstype,
    Size,
    Used,
    Avail,
    Percent,
}
