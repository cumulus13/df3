//! Rendering disk info as a table, JSON, or CSV.

use crate::color::{Palette, Rgb, BOLD, RESET};
use crate::disk::DiskInfo;
use crate::format::{human_size, usage_bar, SizeUnit};
use crate::icons::{icon_for, severity_icon};
use serde::Serialize;
use std::collections::HashMap;
use unicode_width::UnicodeWidthStr;

/// Rendering options shared across output formats.
pub struct RenderOptions {
    pub unit: SizeUnit,
    pub show_type: bool,
    pub show_inodes: bool,
    pub color: bool,
    pub emoji: bool,
    pub show_bar: bool,
    pub bar_width: usize,
    pub palette: Palette,
    pub header_color: Rgb,
    pub table_width: Option<usize>,
    pub icon_overrides: HashMap<String, String>,
    pub severity_overrides: HashMap<String, String>,
}

impl Default for RenderOptions {
    fn default() -> Self {
        RenderOptions {
            unit: SizeUnit::Binary,
            show_type: false,
            show_inodes: false,
            color: true,
            emoji: true,
            show_bar: true,
            bar_width: 20,
            palette: Palette::default(),
            header_color: Rgb::new(0x00, 0xAF, 0xFF),
            table_width: None,
            icon_overrides: HashMap::new(),
            severity_overrides: HashMap::new(),
        }
    }
}

#[derive(Serialize)]
struct JsonRow<'a> {
    device: &'a str,
    mount_point: &'a str,
    fs_type: &'a str,
    total_bytes: u64,
    used_bytes: u64,
    available_bytes: u64,
    percent_used: f64,
    inodes_total: u64,
    inodes_used: u64,
    inodes_available: u64,
    inode_percent_used: f64,
    removable: bool,
}

fn to_json_row(d: &DiskInfo) -> JsonRow<'_> {
    JsonRow {
        device: &d.device,
        mount_point: &d.mount_point,
        fs_type: &d.fs_type,
        total_bytes: d.total,
        used_bytes: d.used,
        available_bytes: d.available,
        percent_used: round2(d.percent_used()),
        inodes_total: d.inodes_total,
        inodes_used: d.inodes_used,
        inodes_available: d.inodes_available,
        inode_percent_used: round2(d.inode_percent_used()),
        removable: d.removable,
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn render_json(disks: &[DiskInfo]) -> crate::error::Result<String> {
    let rows: Vec<JsonRow> = disks.iter().map(to_json_row).collect();
    Ok(serde_json::to_string_pretty(&rows)?)
}

pub fn render_csv(disks: &[DiskInfo]) -> crate::error::Result<String> {
    let mut wtr = csv::Writer::from_writer(Vec::new());
    wtr.write_record([
        "device",
        "mount_point",
        "fs_type",
        "total_bytes",
        "used_bytes",
        "available_bytes",
        "percent_used",
        "inodes_total",
        "inodes_used",
        "inodes_available",
        "inode_percent_used",
        "removable",
    ])?;
    for d in disks {
        wtr.write_record(&[
            d.device.clone(),
            d.mount_point.clone(),
            d.fs_type.clone(),
            d.total.to_string(),
            d.used.to_string(),
            d.available.to_string(),
            format!("{:.2}", d.percent_used()),
            d.inodes_total.to_string(),
            d.inodes_used.to_string(),
            d.inodes_available.to_string(),
            format!("{:.2}", d.inode_percent_used()),
            d.removable.to_string(),
        ])?;
    }
    let bytes = wtr.into_inner().map_err(|e| e.into_error())?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// Column definition for the table renderer.
struct Column {
    header: &'static str,
    align_right: bool,
}

pub fn render_table(disks: &[DiskInfo], opts: &RenderOptions, plain: bool) -> String {
    let use_color = opts.color && !plain;
    let use_emoji = opts.emoji && !plain;

    let mut columns = Vec::new();
    if use_emoji {
        columns.push(Column { header: "", align_right: false });
    }
    columns.push(Column { header: "Filesystem", align_right: false });
    if opts.show_type {
        columns.push(Column { header: "Type", align_right: false });
    }
    if opts.show_inodes {
        columns.push(Column { header: "Inodes", align_right: true });
        columns.push(Column { header: "IUsed", align_right: true });
        columns.push(Column { header: "IAvail", align_right: true });
        columns.push(Column { header: "IUse%", align_right: true });
    } else {
        columns.push(Column { header: "Size", align_right: true });
        columns.push(Column { header: "Used", align_right: true });
        columns.push(Column { header: "Avail", align_right: true });
        columns.push(Column { header: "Use%", align_right: true });
    }
    if opts.show_bar && !plain {
        columns.push(Column { header: "Graph", align_right: false });
    }
    columns.push(Column { header: "Mounted on", align_right: false });

    let mut rows: Vec<Vec<String>> = Vec::with_capacity(disks.len());
    for d in disks {
        let percent = if opts.show_inodes { d.inode_percent_used() } else { d.percent_used() };
        let mut row = Vec::new();
        if use_emoji {
            row.push(icon_for(&d.fs_type, &d.mount_point, &d.device, &opts.icon_overrides));
        }
        row.push(d.device.clone());
        if opts.show_type {
            row.push(d.fs_type.clone());
        }
        let use_pct_cell = |pct: f64| -> String {
            if use_emoji {
                format!("{} {:.1}%", severity_icon(pct, &opts.severity_overrides), pct)
            } else {
                format!("{pct:.1}%")
            }
        };
        if opts.show_inodes {
            row.push(d.inodes_total.to_string());
            row.push(d.inodes_used.to_string());
            row.push(d.inodes_available.to_string());
            row.push(use_pct_cell(d.inode_percent_used()));
        } else {
            row.push(human_size(d.total, opts.unit));
            row.push(human_size(d.used, opts.unit));
            row.push(human_size(d.available, opts.unit));
            row.push(use_pct_cell(d.percent_used()));
        }
        if opts.show_bar && !plain {
            row.push(usage_bar(percent / 100.0, opts.bar_width));
        }
        row.push(d.mount_point.clone());
        rows.push(row);
    }

    // Compute column widths (unicode-aware, ignoring ANSI which isn't
    // inserted yet at this stage).
    let mut widths: Vec<usize> = columns.iter().map(|c| c.header.width()).collect();
    for row in &rows {
        for (i, cell) in row.iter().enumerate() {
            widths[i] = widths[i].max(display_width(cell));
        }
    }

    let mut out = String::new();
    let (h_open, h_close) = if use_color {
        (opts.header_color.fg(), RESET.to_string())
    } else {
        (String::new(), String::new())
    };

    // Header
    out.push_str(&h_open);
    if use_color {
        out.push_str(BOLD);
    }
    out.push_str(&render_row(
        &columns.iter().map(|c| c.header.to_string()).collect::<Vec<_>>(),
        &widths,
        &columns,
        plain,
    ));
    out.push_str(&h_close);
    out.push('\n');

    if !plain {
        let total_width: usize = widths.iter().sum::<usize>() + (widths.len().saturating_sub(1)) * 2;
        out.push_str(&h_open);
        out.push_str(&"\u{2500}".repeat(total_width));
        out.push_str(&h_close);
        out.push('\n');
    }

    // Body
    for (row_idx, row) in rows.iter().enumerate() {
        let d = &disks[row_idx];
        let percent = if opts.show_inodes { d.inode_percent_used() } else { d.percent_used() };
        let line = render_row(row, &widths, &columns, plain);
        if use_color {
            let color = opts.palette.color_for(percent);
            // Colorize just the Use% and Graph cells rather than the whole
            // line, so device/mount text stays legible.
            out.push_str(&colorize_selectively(&line, row, &widths, &columns, color, use_emoji));
        } else {
            out.push_str(&line);
        }
        out.push('\n');
    }

    out
}

fn render_row(cells: &[String], widths: &[usize], columns: &[Column], _plain: bool) -> String {
    let sep = "  ";
    let mut parts = Vec::with_capacity(cells.len());
    for (i, cell) in cells.iter().enumerate() {
        let w = widths[i];
        let pad = w.saturating_sub(display_width(cell));
        if columns[i].align_right {
            parts.push(format!("{}{}", " ".repeat(pad), cell));
        } else {
            parts.push(format!("{}{}", cell, " ".repeat(pad)));
        }
    }
    parts.join(sep).trim_end().to_string()
}

/// Re-render a row, wrapping the Use%/IUse% and Graph columns in `color`.
fn colorize_selectively(
    _plain_line: &str,
    cells: &[String],
    widths: &[usize],
    columns: &[Column],
    color: Rgb,
    _use_emoji: bool,
) -> String {
    let sep = "  ";
    let fg = color.fg();
    let mut parts = Vec::with_capacity(cells.len());
    for (i, cell) in cells.iter().enumerate() {
        let w = widths[i];
        let pad = w.saturating_sub(display_width(cell));
        let header = columns[i].header;
        let colorize = header == "Use%" || header == "IUse%" || header == "Graph";
        let padded = if columns[i].align_right {
            format!("{}{}", " ".repeat(pad), cell)
        } else {
            format!("{}{}", cell, " ".repeat(pad))
        };
        if colorize {
            parts.push(format!("{fg}{padded}{RESET}"));
        } else {
            parts.push(padded);
        }
    }
    parts.join(sep).trim_end().to_string()
}

fn display_width(s: &str) -> usize {
    // Strip ANSI escapes before measuring (defensive; none should be
    // present at this stage, but keeps this function safe to reuse).
    let mut width = 0usize;
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            // skip CSI sequence
            while let Some(&nc) = chars.peek() {
                chars.next();
                if nc.is_ascii_alphabetic() {
                    break;
                }
            }
            continue;
        }
        width += UnicodeWidthStr::width(c.to_string().as_str());
    }
    width
}
