//! Test the shell-facing protocol and the installer in isolated data directories.
mod support;
use std::fs;
use std::io::Write;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use support::{BIN, just_at};
use tempfile::tempdir;

const DEEP: &str = "tests/fixtures/deep";

fn with_input(cmd: &mut Command, input: &[u8]) -> Output {
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

fn success(out: Output) -> String {
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn fish_data_includes_each_level_and_stops_at_leaves() {
    let dump = success(
        just_at(DEEP)
            .args(["--dump", "--dump-format", "json"])
            .output()
            .unwrap(),
    );
    let rows = success(with_input(
        Command::new(BIN).arg("--fish-data"),
        dump.as_bytes(),
    ));
    let choices = |prefix: &str| {
        rows.lines()
            .filter_map(|row| row.split_once('\t'))
            .filter(|(key, _)| *key == prefix)
            .map(|(_, tail)| tail.split('\t').next().unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(choices(""), ["cloud", "help", "completions"]);
    // The flag of deploy comes before its group, as the listing shows it.
    assert_eq!(choices("cloud deploy"), ["--plan", "region"]);
    assert_eq!(choices("cloud deploy region"), ["eu", "us"]);
    assert_eq!(choices("cloud deploy region eu"), ["blue", "blueberry"]);
    let blue = "cloud deploy region eu blue";
    // Commands outside any group come first, so the top-level version leads.
    assert_eq!(choices("cloud help"), ["version", "deploy"]);
    let publish = "cloud help deploy region eu blue publish";
    assert_eq!(choices(publish), ["preview"]);
    assert_eq!(choices(&format!("{publish} preview")), [""]);
    // The flags belong to the recipes, and this help recipe takes no command.
    for prefix in ["cloud -h", "cloud --help", "help", "help cloud"] {
        assert!(choices(prefix).is_empty(), "{prefix}");
    }
    // Commands of a menu come before the groups nested in it, as in the listing.
    assert_eq!(choices(blue), ["status", "publish"]);
    assert_eq!(
        choices(&format!("{blue} publish")),
        ["fast", "dry-run", "preview"]
    );
    assert_eq!(choices(&format!("{blue} publish fast")), ["dry-run"]);
    assert_eq!(choices(&format!("{blue} publish dry-run")), ["fast"]);
    assert_eq!(choices(&format!("{blue} publish fast dry-run")), [""]);
    assert_eq!(choices(&format!("{blue} status")), ["short", "full"]);
    assert_eq!(choices(&format!("{blue} status short")), [""]);
    assert!(choices(&format!("{blue} publish preview")).is_empty());
    let desc = rows
        .lines()
        .find(|line| line.starts_with("cloud deploy region eu blue\tpublish\t"))
        .unwrap()
        .split('\t')
        .nth(2)
        .unwrap();
    assert!(desc.starts_with("Publish the team's blue release"));
    assert!(desc.ends_with('…') && desc.chars().count() <= 80);
}

#[test]
fn mixed_modules_keep_existing_recipes_and_only_expand_menu_scripts() {
    let dir = tempdir().unwrap();
    let path = dir.path();
    fs::write(
        path.join("Justfile"),
        r#"mod api
[private]
mod hidden
alias b := build
alias verify := api::test
[private]
alias hidden_alias := build
alias _hidden := build
default:
    @echo original
# Compile the project.
build target mode="debug" *files:
    @echo {{target}}
[private]
internal:
    @echo secret
# Local help
help:
    @echo local
completions:
    @echo custom
    @echo another
[arg("target", long)]
package target:
    @echo {{target}}
[arg("debug", short="d", value="yes")]
inspect debug="no":
    @echo {{debug}}
[script("sh")]
script:
    echo shell
"#,
    )
    .unwrap();
    fs::write(path.join("hidden.just"), "secret:\n    @echo secret").unwrap();
    fs::write(
        path.join("api.just"),
        r#"mod v2 "v2.just"
# Run tests.
test +names:
    @echo test
"#,
    )
    .unwrap();
    fs::write(
        path.join("v2.just"),
        r#"[positional-arguments]
[script("just-more")]
release *args:
    [Production.push]
    recipe = "build prod"
    help = "Push a release."
"#,
    )
    .unwrap();

    let dump = just_at(path)
        .args(["--dump", "--dump-format", "json"])
        .output()
        .unwrap();
    let rows = success(with_input(
        Command::new(BIN).current_dir(path).arg("--fish-data"),
        success(dump).as_bytes(),
    ));
    assert!(rows.contains("\tbuild\tCompile the project."));
    assert!(rows.contains("\tb\tCompile the project."));
    assert!(rows.contains("\tverify\tAlias for test."));
    assert!(rows.contains("\thelp\tLocal help"));
    assert!(rows.contains("\tscript\t"));
    assert!(rows.contains("api v2 release production\tpush\tPush a release."));
    assert!(!rows.contains("internal"));
    assert!(!rows.contains("hidden"));
    let script = success(
        Command::new(BIN)
            .current_dir(path)
            .args(["--completions", "fish"])
            .output()
            .unwrap(),
    );
    assert!(script.contains("api v2 release production"));
    assert!(!rows.contains("completions\tfish"));
    let overview = success(
        Command::new(BIN)
            .current_dir(path)
            .env("NO_COLOR", "1")
            .env("COLUMNS", "112")
            .arg("--overview")
            .output()
            .unwrap(),
    );
    assert!(overview.contains("just api  2 commands"), "{overview}");
    let tree = success(
        Command::new(BIN)
            .current_dir(path)
            .arg("--tree")
            .output()
            .unwrap(),
    );
    assert!(tree.contains("build <target> [mode] [files...]"), "{tree}");
    assert!(!tree.contains("secret"));
    assert!(tree.contains("package --target <target>"));
    assert!(tree.contains("inspect [-d]"));
    assert!(tree.contains("test <names...>"));
    assert!(tree.contains("production push"));
    assert!(!tree.contains("internal"));
    assert_eq!(success(just_at(path).output().unwrap()), "original\n");
    assert_eq!(
        success(just_at(path).arg("help").output().unwrap()),
        "local\n"
    );
}

#[test]
fn options_with_trailing_values_leave_free_form_completion_available() {
    let dump = serde_json::json!({"recipes": {
        "default": {"attributes":[{"script":{"command":"just-more"}}], "body":[]},
        "docs": {"attributes":[{"script":{"command":"just-more"}}], "body":[
            ["[export]"], ["recipe = '_export'"], ["flags = ['dry', 'verbose']"],
            ["args = '<html|pdf> [file]'"], ["help = 'Export the manual.'"]
        ]}
    }});
    let rows = success(with_input(
        Command::new(BIN).arg("--fish-data"),
        dump.to_string().as_bytes(),
    ));
    assert!(!rows.contains("completions"));
    assert!(rows.contains("docs export dry\tverbose\tOption for export"));
    assert!(rows.contains("docs export\tpdf\tValue for export"));
    assert!(!rows.contains("docs export pdf\t"));
    assert!(!rows.contains("docs export dry verbose\t"));
}

#[test]
fn malformed_dumps_never_emit_partial_suggestions() {
    for input in [
        "{",
        r#"{"recipes":{"default":{"attributes":[{"script":{"command":"just-more"}}],"body":[]},"tools":{"attributes":[{"script":{"command":"just-more"}}],"body":[42]}}}"#,
        r#"{"recipes":{"default":{"attributes":[{"script":{"command":"just-more"}}],"body":[]},"tools":{"attributes":[{"script":{"command":"just-more"}}],"body":[["[docs]"],["recipe = 'missing'"]]}}}"#,
    ] {
        let out = with_input(Command::new(BIN).arg("--fish-data"), input.as_bytes());
        assert_eq!(out.status.code(), Some(1));
        assert!(out.stdout.is_empty());
        assert!(!out.stderr.is_empty());
    }
}

#[test]
fn unrelated_justfiles_fall_back_to_native_completion() {
    let input = br#"{"recipes":{"default":{"attributes":["default"],"body":[["echo hello"]]}}}"#;
    assert_eq!(
        success(with_input(Command::new(BIN).arg("--fish-data"), input)),
        ""
    );
}

fn install(home: &Path, action: &str) -> Output {
    just_at("example")
        .env("XDG_DATA_HOME", home)
        .args(["completions", "fish", action])
        .output()
        .unwrap()
}

#[test]
fn install_refresh_and_remove_are_idempotent() {
    let home = tempdir().unwrap();
    let data = home.path().join("team's data");
    let script = data.join("fish/vendor_completions.d/just.fish");
    let reader = data.join("just-more/just-more");
    for _ in 0..2 {
        assert!(success(install(&data, "--install")).contains("Installed"));
        assert!(fs::read_to_string(&script).unwrap().contains("--fish-data"));
        assert_eq!(
            success(Command::new(&reader).arg("--version").output().unwrap()).trim(),
            concat!("just-more ", env!("CARGO_PKG_VERSION"))
        );
    }
    for _ in 0..2 {
        assert!(success(install(&data, "--uninstall")).contains("Removed"));
        assert!(!script.exists() && !reader.exists());
    }
}

#[test]
fn default_install_location_respects_home() {
    let home = tempdir().unwrap();
    success(
        just_at("example")
            .env("HOME", home.path())
            .env_remove("XDG_DATA_HOME")
            .args(["completions", "fish", "--install"])
            .output()
            .unwrap(),
    );
    assert!(
        home.path()
            .join(".local/share/fish/vendor_completions.d/just.fish")
            .is_file()
    );
}

#[test]
fn invalid_data_directory_does_not_replace_a_regular_file() {
    let home = tempdir().unwrap();
    let data = home.path().join("not-a-directory");
    fs::write(&data, "original").unwrap();
    let output = install(&data, "--install");
    assert!(!output.status.success());
    assert!(!output.stderr.is_empty());
    assert_eq!(fs::read_to_string(data).unwrap(), "original");
}

/// A hook that just-more did not write stays, as does anything that is not a
/// regular file. The message says what to do.
#[test]
fn foreign_hooks_and_symlinks_are_never_overwritten_or_removed() {
    for (name, links) in [
        ("fish/vendor_completions.d/just.fish", &[false, true][..]),
        ("just-more/just-more", &[true]),
    ] {
        let home = tempdir().unwrap();
        let file = home.path().join(name);
        let original = home.path().join("original");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&original, "keep me").unwrap();
        for &link in links {
            if link {
                symlink(&original, &file).unwrap();
            } else {
                fs::copy(&original, &file).unwrap();
            }
            for action in ["--install", "--uninstall"] {
                let out = install(home.path(), action);
                assert!(!out.status.success());
                let error = String::from_utf8_lossy(&out.stderr);
                assert!(
                    error.contains("was not written by just-more. Remove it and run"),
                    "{error}"
                );
                assert_eq!(fs::read_to_string(&file).unwrap(), "keep me");
                assert_eq!(file.is_symlink(), link);
            }
            fs::remove_file(&file).unwrap();
        }
    }
}

/// The reader lives in just-more's own directory, so an installation after an
/// upgrade replaces the copy of the older version.
#[test]
fn install_replaces_the_reader_of_an_older_version() {
    let home = tempdir().unwrap();
    let reader = home.path().join("just-more/just-more");
    fs::create_dir_all(reader.parent().unwrap()).unwrap();
    fs::write(&reader, "an older just-more").unwrap();
    assert!(success(install(home.path(), "--install")).contains("Installed"));
    let version = concat!("just-more ", env!("CARGO_PKG_VERSION"));
    let run = |args: &[&str]| {
        Command::new(&reader)
            .current_dir("example")
            .env("XDG_DATA_HOME", home.path())
            .args(args)
            .output()
            .unwrap()
    };
    assert_eq!(success(run(&["--version"])).trim(), version);
    // The installed reader can install again without copying onto itself.
    assert!(success(run(&["--completions", "fish", "--install"])).contains("Installed"));
    assert_eq!(success(run(&["--version"])).trim(), version);
    fs::write(&reader, "an older just-more").unwrap();
    assert!(success(install(home.path(), "--uninstall")).contains("Removed"));
    assert!(!reader.exists());
}

#[test]
fn snapshots_complete_the_deepest_prefix_in_real_shells() {
    for (shell, options, start, end) in [
        (
            "fish",
            &["--no-config"][..],
            "",
            "complete -C 'just cloud deploy region eu blue publish '",
        ),
        (
            "zsh",
            &["-f"][..],
            // Ignore insecure completion directories instead of prompting on CI.
            "autoload -Uz compinit; compinit -D -i",
            r#"
_describe() { print -rl -- "${(@P)2}" }
words=(just cloud deploy region eu blue publish ''); CURRENT=8
_just_more"#,
        ),
    ] {
        if Command::new(shell).arg("--version").output().is_err() {
            continue;
        }
        let script = success(just_at(DEEP).args(["completions", shell]).output().unwrap());
        let input = format!("{start}\n{script}\n{end}\n");
        let text = success(with_input(
            Command::new(shell).current_dir(DEEP).args(options),
            input.as_bytes(),
        ));
        assert!(
            text.contains("preview") && text.contains("dry-run") && text.contains("fast"),
            "{shell}: {text}"
        );
        assert!(!text.contains("blueberry"));
    }
}
