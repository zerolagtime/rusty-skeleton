//! Runs the real binary. The guard tests here are the reason this file exists: no test
//! and no smoke run may ever read or write a real person's data.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// An empty directory of its own under the system's temporary directory.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("skeleton-cli-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Runs the binary with every variable that could lead to a home directory pointed at
/// `home`.
fn skeleton(home: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_skeleton"))
        .args(args)
        .env_clear()
        .env("HOME", home)
        .env("XDG_DATA_HOME", home.join("xdg"))
        .env("APPDATA", home.join("appdata"))
        .output()
        .unwrap()
}

fn entries(dir: &Path) -> usize {
    std::fs::read_dir(dir).unwrap().count()
}

#[test]
fn the_smoke_test_exits_zero_and_writes_nothing() {
    let home = scratch("smoke");
    let output = skeleton(&home, &["--smoke-test"]);
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).starts_with("smoke test ok"));
    assert_eq!(entries(&home), 0, "a smoke run must not save anything");
    std::fs::remove_dir_all(&home).unwrap();
}

#[test]
fn a_normal_run_saves_only_under_the_data_directory() {
    let home = scratch("normal");
    let output = skeleton(&home, &[]);
    assert!(output.status.success(), "{output:?}");
    assert!(home.join("xdg").join("skeleton").join("runs.txt").exists());
    assert_eq!(entries(&home), 1, "only the data directory may appear");

    let elsewhere = home.join("elsewhere");
    let output = skeleton(&home, &["--data-dir", elsewhere.to_str().unwrap()]);
    assert!(output.status.success());
    assert!(elsewhere.join("runs.txt").exists());
    std::fs::remove_dir_all(&home).unwrap();
}

#[test]
fn help_and_bad_arguments() {
    let home = scratch("help");
    let output = skeleton(&home, &["--help"]);
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("--smoke-test"));
    let output = skeleton(&home, &["--fast"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown argument --fast"));
    assert_eq!(entries(&home), 0);
    std::fs::remove_dir_all(&home).unwrap();
}
