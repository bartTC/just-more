//! Failures must be visible to the caller and never execute unrelated recipes.
mod support;
use std::fs;
use std::process::Command;
use support::{BIN, just_at};
use tempfile::tempdir;

#[test]
fn usage_errors_go_to_stderr() {
    for (args, expected) in [
        (
            &["docs", "help", "unknown"][..],
            "Unknown command or group \"unknown\".",
        ),
        (
            &["docs", "unknown", "-h"],
            "Unknown command or group \"unknown\".",
        ),
        (
            &["docs", "--help", "unknown"],
            "Unknown command or group \"unknown\".",
        ),
        (&["completions", "bash"], "Usage: just completions fish"),
        (
            &["completions", "zsh", "--install"],
            "Usage: just completions fish",
        ),
    ] {
        let out = just_at("example").args(args).output().unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
        assert!(String::from_utf8_lossy(&out.stderr).contains(expected));
    }
}

#[test]
fn recipe_parsing_and_launch_errors_are_reported() {
    let dir = tempdir().unwrap();
    let recipe = dir.path().join("docs");
    for (body, expected) in [
        ("[Build.run]\nhelp = 'Broken'", "missing field"),
        (
            "[Build.run]\nhelp = 'Bad quote'\nrecipe = \"'broken\"",
            "Invalid recipe quoting",
        ),
        (
            "[Build.run]\nhelp = 'Missing just'\nrecipe = '_build'",
            "os error 2",
        ),
    ] {
        fs::write(&recipe, body).unwrap();
        let out = Command::new(BIN)
            .env("PATH", dir.path())
            .arg(&recipe)
            .arg("run")
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1));
        assert!(out.stdout.is_empty());
        assert!(
            String::from_utf8_lossy(&out.stderr).contains(expected),
            "{out:?}"
        );
    }
}

#[test]
fn invalid_shorthand_is_rejected_for_help_and_dispatch() {
    let dir = tempdir().unwrap();
    let recipe = dir.path().join("docs");
    fs::write(
        &recipe,
        "[Tools.version]\nrecipe = '_unused'\nhelp = 'Version'\nshorthand = '['",
    )
    .unwrap();
    for args in [&["v1"][..], &["v1", "-h"]] {
        let out = Command::new(BIN).arg(&recipe).args(args).output().unwrap();
        assert_eq!(out.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&out.stderr).contains("regex parse error"));
    }
}

#[test]
fn missing_recipe_paths_and_missing_just_fail_cleanly() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("default"), "").unwrap();
    for args in [&["/"][..], &["missing"], &["default", "--tree"]] {
        let out = Command::new(BIN)
            .current_dir(dir.path())
            .env("PATH", dir.path())
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1));
        assert!(!out.stderr.is_empty());
        assert!(out.stdout.is_empty());
    }
}

#[test]
fn an_empty_dump_is_an_error_even_when_just_exits_successfully() {
    let dir = tempdir().unwrap();
    // Simulate a wrapper that swallows stdout.
    std::os::unix::fs::symlink("/usr/bin/true", dir.path().join("just")).unwrap();
    fs::write(dir.path().join("default"), "").unwrap();
    let out = Command::new(BIN)
        .current_dir(dir.path())
        .env("PATH", dir.path())
        .args(["default", "--tree"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("EOF"));
}

#[test]
fn tree_reports_broken_justfiles_and_missing_menus() {
    let dir = tempdir().unwrap();
    fs::write(
        dir.path().join("default"),
        "[Tools.docs]\nrecipe = 'docs'\nhelp = 'Build'",
    )
    .unwrap();
    for (body, expected) in [
        ("invalid !!!", "error"),
        ("other:\n    @echo unused", "Missing menu: docs"),
        ("docs:\n    invalid", "expected"),
        (
            "docs:\n    @echo {{justfile_directory()}}",
            "Expected literal TOML",
        ),
    ] {
        fs::write(dir.path().join("Justfile"), body).unwrap();
        for args in [
            &["default", "--tree"][..],
            &["default", "--completions", "fish"],
        ] {
            let out = Command::new(BIN)
                .current_dir(dir.path())
                .args(args)
                .output()
                .unwrap();
            assert_eq!(out.status.code(), Some(1));
            assert!(
                String::from_utf8_lossy(&out.stderr).contains(expected),
                "{out:?}"
            );
        }
    }
}
