//! Failures must be visible to the caller and never execute unrelated recipes.
mod support;
use std::fs;
use std::process::Command;
use support::{BIN, just_at};
use tempfile::tempdir;

#[test]
fn missing_required_variadic_argument_shows_only_the_matched_command() {
    let dir = tempdir().unwrap();
    fs::write(
        dir.path().join("Justfile"),
        r#"[positional-arguments]
[script("just-more")]
mac *args:
    [build.test]
    recipe = "_build"
    help = "Build the test app."

    [ui]
    recipe = "_ui"
    args = "<command...>"
    help = "Drive the test app."

[positional-arguments]
_ui *command:
    @echo "$@"
"#,
    )
    .unwrap();
    let out = just_at(dir.path()).args(["mac", "ui"]).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let error = String::from_utf8(out.stderr).unwrap();
    assert!(
        error.starts_with(
            "Missing required argument <command...>.\n\njust mac ui <command...>\n\nDrive the test app.\n"
        ),
        "{error}"
    );
    assert!(!error.contains("build test"));
    let out = just_at(dir.path())
        .args(["mac", "ui", "start", "route.gpx"])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(out.stdout, b"start route.gpx\n");
}

#[test]
fn usage_errors_go_to_stderr() {
    for (args, expected) in [
        (
            &["docs", "help", "unknown"][..],
            "Unknown command or group \"unknown\".",
        ),
        (
            &["docs", "unknown", "-h"],
            "Unknown command \"unknown -h\".",
        ),
        (
            &["docs", "--help", "unknown"],
            "Unknown command \"--help unknown\".",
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
        ("[run]\nhelp = 'Broken'", "run: missing field `recipe`"),
        (
            "[run]\nhelp = 'Bad quote'\nrecipe = \"'broken\"",
            "Invalid recipe quoting",
        ),
        (
            "[run]\nhelp = 'Missing just'\nrecipe = '_build'\nargs = '[files...]'",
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
    for args in [&["v1"][..], &["help", "v1"]] {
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
fn tree_reports_broken_justfiles_and_menus() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("default"), "").unwrap();
    let menu = |body: &str| {
        format!("[positional-arguments]\n[script(\"just-more\")]\ndocs *args:\n{body}")
    };
    for (body, expected) in [
        ("invalid !!!".to_owned(), "error"),
        (menu("    invalid\n"), "expected"),
        (
            menu("    @echo {{justfile_directory()}}\n"),
            "Expected literal TOML",
        ),
        (
            menu("    [Build.\"build html\"]\n    recipe = 'x'\n    help = 'y'\n"),
            "holds a space",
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

#[test]
fn invalid_menus_name_the_fault() {
    let dir = tempdir().unwrap();
    let menu = |body: &str| {
        format!("[positional-arguments]\n[script(\"just-more\")]\ndocs *args:\n{body}")
    };
    for (body, expected) in [
        (
            menu("    [\"\"]\n    recipe = 'x'\n    help = 'y'\n"),
            "A table needs a name.",
        ),
        (menu("    [Empty]\n"), "empty: missing field `recipe`"),
        (
            menu("    label = 1\n    [run]\n    recipe = 'x'\n    help = 'y'\n"),
            "Expected a string for label",
        ),
        (
            menu("    [Build.\"build html\"]\n    recipe = 'x'\n    help = 'y'\n"),
            "Give each word its own table, as in [build.html].",
        ),
    ] {
        fs::write(dir.path().join("Justfile"), body).unwrap();
        let out = just_at(dir.path()).args(["docs", "help"]).output().unwrap();
        assert_eq!(out.status.code(), Some(1));
        assert!(
            String::from_utf8_lossy(&out.stderr).contains(expected),
            "{out:?}"
        );
    }
}

#[test]
fn default_recipe_must_leave_its_body_empty() {
    let dir = tempdir().unwrap();
    fs::write(
        dir.path().join("Justfile"),
        "[positional-arguments]\n[script(\"just-more\")]\ndefault *args:\n    [tools]\n    recipe = 'x'\n    help = 'y'\n",
    )
    .unwrap();
    let out = just_at(dir.path())
        .args(["default", "--tree"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("The default recipe no longer holds a menu"),
        "{out:?}"
    );
    // The listings read the Justfile themselves and report the same.
    let out = Command::new(BIN)
        .current_dir(dir.path())
        .arg("--tree")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stderr)
            .starts_with("The default recipe no longer holds a menu"),
        "{out:?}"
    );
}
