//! Black-box integration tests that exercise the compiled `df3` binary.

use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_df3"))
}

#[test]
fn help_exits_ok() {
    let out = bin().arg("--help").output().expect("run df3 --help");
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("df3"));
}

#[test]
fn version_exits_ok() {
    let out = bin().arg("--version").output().expect("run df3 --version");
    assert!(out.status.success());
}

#[test]
fn json_output_is_valid_array() {
    let out = bin()
        .args(["-o", "json", "-a"])
        .output()
        .expect("run df3 -o json -a");
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    let parsed: serde_json::Value = serde_json::from_str(&text).expect("valid JSON");
    assert!(parsed.is_array());
}

#[test]
fn csv_output_has_header() {
    let out = bin()
        .args(["-o", "csv", "-a"])
        .output()
        .expect("run df3 -o csv -a");
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.lines().next().unwrap_or_default().starts_with("device,mount_point"));
}

#[test]
fn rejects_bad_hex_threshold() {
    let out = bin()
        .args(["--threshold", "50=notacolor"])
        .output()
        .expect("run df3 with bad threshold");
    assert!(!out.status.success());
}

#[test]
fn no_color_disables_ansi_escapes() {
    let out = bin()
        .args(["--no-color", "--no-emoji", "-a"])
        .output()
        .expect("run df3 --no-color");
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(!text.contains('\u{1b}'));
}

#[test]
fn custom_config_overrides_header_color() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("df3-test-config-{}.toml", std::process::id()));
    std::fs::write(
        &path,
        r##"
[colors]
header_color = "#123456"
"##,
    )
    .unwrap();

    let out = bin()
        .args(["--config", path.to_str().unwrap(), "--color", "-a"])
        .output()
        .expect("run df3 with custom config");
    let _ = std::fs::remove_file(&path);

    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    // 0x12,0x34,0x56 -> 18;52;86
    assert!(text.contains("18;52;86"));
}

#[test]
fn no_config_ignores_env_var() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("df3-test-config-noc-{}.toml", std::process::id()));
    std::fs::write(&path, "[colors]\nheader_color = \"#123456\"\n").unwrap();

    let out = bin()
        .env("DF3_CONFIG", &path)
        .args(["--no-config", "--color", "-a"])
        .output()
        .expect("run df3 with --no-config");
    let _ = std::fs::remove_file(&path);

    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(!text.contains("18;52;86"));
}

#[test]
fn malformed_config_errors_cleanly() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("df3-test-bad-{}.toml", std::process::id()));
    std::fs::write(&path, "not valid toml [[[").unwrap();

    let out = bin()
        .args(["--config", path.to_str().unwrap()])
        .output()
        .expect("run df3 with malformed config");
    let _ = std::fs::remove_file(&path);

    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("invalid config file"));
}
