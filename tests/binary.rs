use std::fs;
use std::process::{Command, Output};

use tempfile::TempDir;

const BINARY: &str = env!("CARGO_BIN_EXE_doclinks");

fn tree(files: &[(&str, &str)]) -> TempDir {
    let root = tempfile::tempdir().unwrap();
    for (path, markdown) in files {
        fs::write(root.path().join(path), markdown).unwrap();
    }
    root
}

fn doclinks(root: &TempDir, harness: &[&str]) -> Output {
    Command::new(BINARY)
        .current_dir(root.path())
        .arg(".")
        .arg("--")
        .args(harness)
        .output()
        .unwrap()
}

fn outcomes(stdout: &str) -> Vec<(&str, &str)> {
    stdout
        .lines()
        .filter_map(|line| line.strip_prefix("test "))
        .filter_map(|line| line.split_once(" ... "))
        .map(|(name, outcome)| (name.trim_end(), outcome))
        .collect()
}

#[test]
fn each_file_passes_or_fails_as_a_test_of_its_own() {
    let root = tree(&[("good.md", "fine\n"), ("bad.md", "see [gone](gone.md)\n")]);

    let output = doclinks(&root, &["--test-threads", "1"]);
    let stdout = String::from_utf8(output.stdout).unwrap();

    assert!(!output.status.success());
    assert_eq!(
        outcomes(&stdout),
        [("./bad.md", "FAILED"), ("./good.md", "ok")],
        "{stdout}"
    );
    assert!(
        stdout.contains("./bad.md: gone.md — no such file"),
        "{stdout}"
    );
}

#[test]
fn a_filter_after_the_separator_picks_the_files_to_check() {
    let root = tree(&[("good.md", "fine\n"), ("bad.md", "see [gone](gone.md)\n")]);

    let output = doclinks(&root, &["good"]);
    let stdout = String::from_utf8(output.stdout).unwrap();

    assert!(output.status.success(), "{stdout}");
    assert_eq!(outcomes(&stdout), [("./good.md", "ok")], "{stdout}");
}

#[test]
fn a_root_without_markdown_fails_before_any_test() {
    let root = tree(&[("notes.txt", "")]);

    let output = doclinks(&root, &[]);

    assert!(!output.status.success());
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "no markdown files under .\n"
    );
}
