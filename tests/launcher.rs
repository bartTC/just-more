//! A menu can reach just-more through a launcher such as uvx.
mod support;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use support::just_at;
use tempfile::{TempDir, tempdir};

/// Stand in for uvx: run the named tool from PATH and ignore its version.
const UVX: &str = r#"#!/bin/sh
tool="${1%%[@=]*}"
shift
exec "$tool" "$@"
"#;

const PROJECT: &str = r#"[default]
[private]
[positional-arguments]
[script("UVX", "just-more", "--overview")]
default *args:
    [Menus.docs]
    recipe = "docs"
    help = "Build the manual."

help:
    @just default --tree

[positional-arguments]
completions *args:
    @just default --completions "$@"

# Build the manual.
[positional-arguments]
[script("UVX", "just-more==0.4.0")]
docs *args:
    [Build.html]
    recipe = "_run 'Rendering HTML'"
    help = "Build the HTML manual."

# Ship a release.
[positional-arguments]
[script("UVX", "just-more@0.4.0")]
deploy *args:
    [Environments.staging]
    recipe = "_run 'Deploying to staging'"
    help = "Deploy to staging."

    [Environments.production]
    recipe = "_run 'Deploying to production'"
    help = "Deploy to production."

# Print the release notes.
[script("sh", "just-more-notes")]
notes *args:
    echo "Release notes"

[positional-arguments]
_run action:
    @echo "$1"
"#;

fn project() -> TempDir {
    let dir = tempdir().unwrap();
    let uvx = dir.path().join("uvx");
    fs::write(&uvx, UVX).unwrap();
    fs::set_permissions(&uvx, fs::Permissions::from_mode(0o755)).unwrap();
    let justfile = PROJECT.replace("UVX", uvx.to_str().unwrap());
    fs::write(dir.path().join("Justfile"), justfile).unwrap();
    dir
}

fn just(dir: &TempDir, args: &[&str]) -> String {
    let output = just_at(dir.path()).args(args).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn menus_behind_a_launcher_are_discovered() {
    let dir = project();
    let overview = just(&dir, &[]);
    assert!(overview.contains("  just docs    1 command "), "{overview}");
    assert!(overview.contains("  just deploy  2 commands"), "{overview}");
    assert!(!overview.contains("just deploy [args...]"), "{overview}");

    let tree = just(&dir, &["help"]);
    assert!(tree.contains("├── staging\n"), "{tree}");
    assert!(tree.contains("└── production\n"), "{tree}");

    for shell in ["fish", "zsh"] {
        let script = just(&dir, &["completions", shell]);
        assert!(script.contains("Deploy to production."), "{script}");
    }
}

#[test]
fn menus_behind_a_launcher_list_and_run_their_commands() {
    let dir = project();
    let menu = just(&dir, &["deploy"]);
    assert!(menu.starts_with("just deploy <command> [arguments]\n"));
    assert!(menu.contains("  just deploy staging "), "{menu}");
    assert_eq!(just(&dir, &["deploy", "staging"]), "Deploying to staging\n");
    assert_eq!(just(&dir, &["docs", "html"]), "Rendering HTML\n");
    let help = just(&dir, &["deploy", "help", "production"]);
    assert_eq!(help, "just deploy production\n\nDeploy to production.\n");
}

#[test]
fn a_tool_with_a_longer_name_is_not_a_menu() {
    let dir = project();
    let overview = just(&dir, &[]);
    assert!(overview.contains("  just notes [args...]"), "{overview}");
    let menus = overview.find("Menus").unwrap();
    assert!(overview.find("just notes").unwrap() < menus, "{overview}");
}
