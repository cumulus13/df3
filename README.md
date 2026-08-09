# df3

A modern, cross-platform, color- and emoji-aware replacement for the classic
Unix `df` — usable as a CLI or as a Rust library.

## Highlights

- **Cross-platform**: native backends for Linux, Android (incl. Termux),
  macOS, and Windows; a pragmatic `df -Pk`-parsing fallback for every other
  Unix (FreeBSD, OpenBSD, NetBSD, DragonFly, illumos, ...).
- **True color**: usage bars and percentages are colored on a smooth
  gradient you fully control via hex codes like `#00FFFF`.
- **Emoji-aware**: filesystem type / mount point get an icon (🏠 home, 🖥️
  root, 📱 removable/mobile storage, 🌐 network, 💿 optical, ⚡ tmpfs, ...),
  and severity glyphs (✅🟡⚠️⛔🚨) are available for scripting.
- **Multiple output formats**: rich table, plain (script-friendly) table,
  JSON, CSV.
- **Inode reporting**, filesystem type filtering (`-t`/`-x`), custom sort,
  arbitrary block sizes, path-to-filesystem resolution (`df3 /some/file`).
- **Library-first**: the CLI is a thin wrapper around the `df3` crate, so
  you can embed disk reporting in your own tools.

## Install

### From source

```bash
cargo install --path . --locked
```

### Prebuilt binaries

Prebuilt binaries for Linux (glibc/musl, x86_64/aarch64/armv7), macOS
(x86_64/aarch64), Windows (x86_64/aarch64/i686), Android
(aarch64/armv7/i686/x86_64), and FreeBSD are published on the
[Releases](../../releases) page for every tagged version.

On Android/Termux:

```bash
pkg install termux-tools
# download the aarch64-linux-android build from Releases, then:
chmod +x df3
./df3
```

## Config file (per-platform color & emoji)

df3 reads an optional TOML config for default color thresholds, header
color, and custom emoji — with a `[platform.*]` block that overrides those
defaults only when running on that OS. CLI flags always win over the
config file, and the config file always wins over the built-in defaults.

Search order (first match wins), unless `--config <path>` is given:

1. `$DF3_CONFIG` environment variable
2. `./df3.toml` (current directory)
3. the OS user-config directory: `df3/config.toml`
   - Linux/Android: `~/.config/df3/config.toml`
   - macOS: `~/Library/Application Support/df3/config.toml`
   - Windows: `%APPDATA%\df3\config.toml`

Use `--no-config` to ignore all of the above. See
[`df3.example.toml`](df3.example.toml) for a full example, including a
per-platform block:

```toml
[colors]
thresholds = ["50=#00FFFF", "85=#FF00FF", "95=#FF0000"]
header_color = "#00AFFF"

[emoji]
enabled = true
[emoji.icons]
root = "🐧"
[emoji.severity]
critical = "💀"

[display]
bar_width = 24

# Only applied when df3 runs on Android — overrides the sections above.
[platform.android]
[platform.android.emoji.icons]
root = "🤖"
[platform.android.colors]
thresholds = ["40=#00FF00", "70=#FFFF00", "90=#FF0000"]

[platform.windows]
[platform.windows.colors]
header_color = "#0078D4"
```

## Usage

```text
df3 [OPTIONS] [PATHS]...
```

```bash
# Show all real filesystems
df3

# Include pseudo filesystems (proc, sysfs, tmpfs, cgroup, ...)
df3 -a

# Show a specific path's filesystem
df3 /home

# Filesystem type column, SI units, sorted by usage descending
df3 -T --si -s percent -r

# Inode usage
df3 -i

# Custom color thresholds (percent=#RRGGBB), repeatable
df3 --threshold 50=#00FFFF --threshold 85=#FF00FF --threshold 95=#FF0000

# Script-friendly output
df3 -o plain
df3 -o json
df3 -o csv

# Disable color / emoji explicitly (also auto-disabled for non-TTY / NO_COLOR)
df3 --no-color --no-emoji
```

### All options

Run `df3 --help` for the full, current list of flags — it's always
authoritative. Highlights:

| Flag | Description |
|---|---|
| `-a, --all` | include pseudo/zero-size filesystems |
| `-b, --bytes` | raw byte sizes |
| `-B, --block-size <SIZE>` | e.g. `-B 1M` |
| `--si` | power-of-1000 units instead of binary |
| `-i, --inodes` | report inode usage instead of block usage |
| `-T, --print-type` | show the filesystem type column |
| `-t/-x <TYPE>` | include/exclude filesystem types (repeatable) |
| `-o, --output <table\|plain\|json\|csv>` | output format |
| `-s, --sort <field>` / `-r` | sort field / reverse |
| `--threshold PERCENT=#RRGGBB` | custom color gradient stop (repeatable) |
| `--header-color #RRGGBB` | header/border color |
| `--no-color` / `--color` | disable / force color |
| `--no-emoji` | disable icons |
| `--no-bar` / `--bar-width <N>` | usage bar column |
| `--config <PATH>` | load settings from a specific TOML config file |
| `--no-config` | ignore any config file |

## As a library

```rust
use df3::disk::{list_disks, ListOptions};

fn main() -> df3::Result<()> {
    let disks = list_disks(&ListOptions::default())?;
    for d in disks {
        println!(
            "{:<20} {:>6.1}% used ({} / {})",
            d.mount_point,
            d.percent_used(),
            df3::format::human_size(d.used, df3::format::SizeUnit::Binary),
            df3::format::human_size(d.total, df3::format::SizeUnit::Binary),
        );
    }
    Ok(())
}
```

## Platform notes

| Platform | Backend |
|---|---|
| Linux | `/proc/mounts` + `statvfs(2)` |
| Android (incl. Termux) | same as Linux — Android is Linux-kernel + bionic libc |
| macOS / iOS | `getfsstat(2)` (single syscall for mount table + usage) |
| Windows | `GetLogicalDrives` + `GetDiskFreeSpaceExW` + `GetVolumeInformationW` |
| Other Unix (BSD, illumos, ...) | fallback: parses system `df -Pk` |

Percentage-used follows classic `df` semantics: `used / (used + available)`,
not `used / total`, so filesystems with reserved superuser blocks don't
read a nonzero percentage on a fresh volume.

## Building

```bash
cargo build --release
cargo test
```

Cross-compiling (e.g. for Android or musl targets) is easiest with
[`cross`](https://github.com/cross-rs/cross):

```bash
cargo install cross --git https://github.com/cross-rs/cross
cross build --release --target aarch64-linux-android
```

See `.github/workflows/release.yml` for the full build matrix used to
produce official release binaries.

## License

MIT © Hadi Cahyadi <cumulus13@gmail.com>

## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)