mod cli;

use clap::Parser;
use clap_version_flag::colorful_version;
use df3::color::{Palette, Threshold};
use df3::config::Config;
use df3::disk::{disk_for_path, list_disks, ListOptions};
use df3::format::{parse_block_size, SizeUnit};
use df3::output::{render_csv, render_json, render_table, RenderOptions};
use is_terminal::IsTerminal;
use std::process::ExitCode;
use std::str::FromStr;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 2 && (args[1] == "-V" || args[1] == "--version") {
        let version = colorful_version!();
        version.print_and_exit();
    }
    let cli = cli::Cli::parse();

    match run(cli) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("df3: error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: cli::Cli) -> df3::Result<ExitCode> {
    let config = if cli.no_config {
        None
    } else {
        Config::load(cli.config.as_deref())?
    };

    let opts = ListOptions {
        all: cli.all,
        include_types: cli.include_types.clone(),
        exclude_types: cli.exclude_types.clone(),
        only_paths: Vec::new(),
    };

    let mut disks = if cli.paths.is_empty() {
        list_disks(&opts)?
    } else {
        let mut found = Vec::new();
        let mut missing = Vec::new();
        for p in &cli.paths {
            match disk_for_path(p, &opts)? {
                Some(d) => found.push(d),
                None => missing.push(p.clone()),
            }
        }
        for m in &missing {
            eprintln!("df3: warning: no filesystem found for '{m}'");
        }
        found
    };

    sort_disks(&mut disks, cli.sort, cli.reverse);

    let stdout_is_tty = std::io::stdout().is_terminal();
    let no_color_env = std::env::var_os("NO_COLOR").is_some();
    let config_no_color = config.as_ref().and_then(|c| c.display.no_color).unwrap_or(false);
    let color =
        cli.force_color || (!cli.no_color && !config_no_color && !no_color_env && stdout_is_tty);

    let config_emoji_enabled = config.as_ref().and_then(|c| c.emoji.enabled).unwrap_or(true);
    let emoji = !cli.no_emoji && config_emoji_enabled;

    let config_no_bar = config.as_ref().and_then(|c| c.display.no_bar).unwrap_or(false);
    let show_bar = !cli.no_bar && !config_no_bar;

    // clap gives `--bar-width` a default of 20; treat "still equal to that
    // default" as "not explicitly set", so a config value can take over
    // (an explicit `--bar-width 20` is indistinguishable from the default,
    // which is a harmless edge case).
    let bar_width = if cli.bar_width != 20 {
        cli.bar_width
    } else {
        config.as_ref().and_then(|c| c.display.bar_width).unwrap_or(20)
    };

    let unit = if cli.bytes {
        SizeUnit::Bytes
    } else if let Some(bs) = &cli.block_size {
        match parse_block_size(bs) {
            Some(b) => SizeUnit::Blocks(b),
            None => return Err(df3::Df3Error::InvalidBlockSize(bs.clone())),
        }
    } else if cli.si {
        SizeUnit::Si
    } else {
        // Human-readable binary units by default (both for TTY and
        // non-TTY), matching most modern df-alikes; use -b for scripts
        // that want raw bytes.
        SizeUnit::Binary
    };

    let thresholds: Vec<Threshold> = if !cli.thresholds.is_empty() {
        cli.thresholds.clone()
    } else if let Some(specs) = config.as_ref().map(|c| &c.colors.thresholds) {
        specs
            .iter()
            .filter_map(|s| Threshold::from_str(s).ok())
            .collect()
    } else {
        Vec::new()
    };

    let header_color = cli.header_color.or_else(|| {
        config
            .as_ref()
            .and_then(|c| c.colors.header_color.as_ref())
            .and_then(|h| df3::color::Rgb::from_str(h).ok())
    });

    let icon_overrides = config.as_ref().map(|c| c.emoji.icons.clone()).unwrap_or_default();
    let severity_overrides = config.as_ref().map(|c| c.emoji.severity.clone()).unwrap_or_default();

    let render_opts = RenderOptions {
        unit,
        show_type: cli.print_type,
        show_inodes: cli.inodes,
        color,
        emoji,
        show_bar,
        bar_width,
        palette: Palette::from_specs(&thresholds),
        header_color: header_color.unwrap_or(df3::color::Rgb::new(0x00, 0xAF, 0xFF)),
        table_width: cli.width,
        icon_overrides,
        severity_overrides,
    };

    let plain = matches!(cli.output, cli::OutputFormat::Plain);

    let output = match cli.output {
        cli::OutputFormat::Json => render_json(&disks)?,
        cli::OutputFormat::Csv => render_csv(&disks)?,
        cli::OutputFormat::Table | cli::OutputFormat::Plain => {
            render_table(&disks, &render_opts, plain)
        }
    };

    println!("{output}");

    Ok(ExitCode::SUCCESS)
}

fn sort_disks(disks: &mut [df3::DiskInfo], field: cli::SortField, reverse: bool) {
    disks.sort_by(|a, b| {
        use cli::SortField::*;
        let ord = match field {
            Mount => a.mount_point.cmp(&b.mount_point),
            Device => a.device.cmp(&b.device),
            Fstype => a.fs_type.cmp(&b.fs_type),
            Size => a.total.cmp(&b.total),
            Used => a.used.cmp(&b.used),
            Avail => a.available.cmp(&b.available),
            Percent => a
                .percent_used()
                .partial_cmp(&b.percent_used())
                .unwrap_or(std::cmp::Ordering::Equal),
        };
        if reverse { ord.reverse() } else { ord }
    });
}
