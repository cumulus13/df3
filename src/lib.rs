// File: src\lib.rs
// Author: Hadi Cahyadi <cumulus13@gmail.com>
// Date: 2026-06-16
// Description:
// License: MIT

pub mod cli;
pub mod disk;
pub mod error;
pub mod output;
pub mod utils;

use anyhow::Result;
use cli::Cli;
use output::OutputFormat;

pub async fn run(cli: Cli) -> Result<()> {
    if cli.version {
        println!("df3 {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    let disk_info = disk::DiskInfo::collect(
        cli.human_readable,
        cli.local_only,
        cli.all,
        &cli.fs_type,
        &cli.exclude_type,
        cli.block_size,
    )?;

    match cli.output {
        OutputFormat::Table => output::display_table(&disk_info, &cli),
        OutputFormat::Json => output::display_json(&disk_info)?,
        OutputFormat::Csv => output::display_csv(&disk_info)?,
        OutputFormat::Inodes => output::display_inodes(&disk_info, &cli),
    }

    if cli.watch > 0 {
        output::watch_mode(
            cli.watch,
            cli.human_readable,
            cli.local_only,
            cli.all,
            cli.fs_type,
            cli.exclude_type,
            cli.block_size,
        )
        .await?;
    }

    Ok(())
}
