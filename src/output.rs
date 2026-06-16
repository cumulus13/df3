// File: src\output.rs
// Author: Hadi Cahyadi <cumulus13@gmail.com>
// Date: 2026-06-16
// Description:
// License: MIT

use crate::cli::{Cli, SortField};
use crate::disk::DiskInfo;
use anyhow::Result;
use colored::*;
use std::io;
use tabled::{settings::Style, Table, Tabled};

pub use crate::cli::OutputFormat;

#[derive(Tabled)]
struct DiskRow {
    #[tabled(rename = "Filesystem")]
    filesystem: String,
    #[tabled(rename = "Type")]
    disk_type: String,
    #[tabled(rename = "Size")]
    size: String,
    #[tabled(rename = "Used")]
    used: String,
    #[tabled(rename = "Avail")]
    avail: String,
    #[tabled(rename = "Use%")]
    percent: String,
    #[tabled(rename = "Mounted on")]
    mount: String,
}

pub fn display_table(disk_info: &DiskInfo, cli: &Cli) {
    let mut entries = disk_info.entries.clone();

    // Sort if requested
    if let Some(sort_field) = &cli.sort {
        entries.sort_by(|a, b| {
            let cmp = match sort_field {
                SortField::Filesystem => a.filesystem.cmp(&b.filesystem),
                SortField::Size => a.total.cmp(&b.total),
                SortField::Used => a.used.cmp(&b.used),
                SortField::Avail => a.available.cmp(&b.available),
                SortField::Percent => a.percent.partial_cmp(&b.percent).unwrap(),
                SortField::Mounted => a.mount_point.cmp(&b.mount_point),
            };
            if cli.reverse {
                cmp.reverse()
            } else {
                cmp
            }
        });
    }

    let rows: Vec<DiskRow> = entries
        .iter()
        .map(|e| DiskRow {
            filesystem: e.filesystem.clone(),
            disk_type: e.disk_type.clone(),
            size: format_size(e.total, cli.human_readable),
            used: format_size(e.used, cli.human_readable),
            avail: format_size(e.available, cli.human_readable),
            percent: format!("{:.0}%", e.percent),
            mount: e.mount_point.display().to_string(),
        })
        .collect();

    let mut table = Table::new(rows);
    table.with(Style::modern());

    println!("\n{}", table);

    // Show total if requested
    if cli.total {
        if let Some(total) = &disk_info.total {
            println!("\n{}", "Total:".bold());
            println!(
                "  Size:     {}",
                format_size(total.total, cli.human_readable)
            );
            println!(
                "  Used:     {}",
                format_size(total.used, cli.human_readable)
            );
            println!(
                "  Avail:    {}",
                format_size(total.available, cli.human_readable)
            );
        }
    }

    println!(
        "\n{}",
        format!(
            "Last updated: {}",
            disk_info.collected_at.format("%Y-%m-%d %H:%M:%S")
        )
        .dimmed()
    );
}

pub fn display_json(disk_info: &DiskInfo) -> Result<()> {
    let json = serde_json::to_string_pretty(&disk_info.entries)?;
    println!("{}", json);
    Ok(())
}

pub fn display_csv(disk_info: &DiskInfo) -> Result<()> {
    let mut wtr = csv::Writer::from_writer(io::stdout());

    for entry in &disk_info.entries {
        wtr.serialize(entry)?;
    }

    wtr.flush()?;
    Ok(())
}

pub fn display_inodes(disk_info: &DiskInfo, cli: &Cli) {
    // Simplified inode display
    for entry in &disk_info.entries {
        println!(
            "{:<20} {:>10} {:>10} {:>10} {:>6}% {:<20}",
            entry.filesystem,
            format_size(entry.total, cli.human_readable),
            format_size(entry.used, cli.human_readable),
            format_size(entry.available, cli.human_readable),
            format!("{:.0}", entry.percent),
            entry.mount_point.display()
        );
    }
}

pub async fn watch_mode(
    interval: u64,
    human_readable: bool,
    local_only: bool,
    all: bool,
    fs_type: Vec<String>,
    exclude_type: Vec<String>,
    block_size: u64,
) -> Result<()> {
    let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(interval));

    loop {
        interval.tick().await;
        print!("\x1B[2J\x1B[1;1H"); // Clear screen

        let disk_info = crate::disk::DiskInfo::collect(
            human_readable,
            local_only,
            all,
            &fs_type,
            &exclude_type,
            block_size,
        )?;

        display_table(
            &disk_info,
            &Cli {
                human_readable,
                local_only,
                all,
                inodes: false,
                output: OutputFormat::Table,
                block_size,
                fs_type: fs_type.clone(),
                exclude_type: exclude_type.clone(),
                sort: None,
                reverse: false,
                total: true,
                sync: false,
                watch: 0,
                version: false,
                mounts: vec![],
            },
        );
    }
}

fn format_size(size: u64, human_readable: bool) -> String {
    if human_readable {
        humansize::format_size(size, humansize::BINARY)
    } else {
        size.to_string()
    }
}
