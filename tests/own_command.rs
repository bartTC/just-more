//! A menu can run a command under its own name and still check its arguments.
mod support;
use std::fs;
use std::process::Output;
use support::just_at;
use tempfile::{TempDir, tempdir};

/// The README shows this recipe. Keep both in step.
const TEST: &str = r#"# Run every test.
[positional-arguments]
[script("just-more")]
test *args:
    [Tests.""]
    recipe = "_test"
    help = "Run every test."

_test:
    @echo "Running every test"
"#;

const OTHERS: &str = r#"
mod tools
[default]
[private]
[positional-arguments]
[script("just-more", "--overview")]
default *args:
    [Menus.docs]
    recipe = "docs"
    help = "Build and check the manual."

[positional-arguments]
[script("just-more")]
check *args:
    [Checks.""]
    recipe = "_check all"
    args = "[path]"
    flags = ["fast"]
    help = "Check everything."
    long_help = "Check everything, or only one path."

    [Checks.types]
    recipe = "_check types"
    help = "Check the types."

[positional-arguments]
[script("just-more")]
docs *args:
    [Build.build]
    recipe = "_render"
    help = "Build the manual."

[positional-arguments]
_check *args:
    @echo "Checking $@"

_render:
    @echo "Rendering"
"#;

fn project() -> TempDir {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("Justfile"), format!("{TEST}{OTHERS}")).unwrap();
    fs::write(dir.path().join("tools.just"), TEST).unwrap();
    dir
}

fn invoke(dir: &TempDir, args: &[&str]) -> Output {
    just_at(dir.path()).args(args).output().unwrap()
}

fn just(dir: &TempDir, args: &[&str]) -> String {
    let out = invoke(dir, args);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn usage_error(dir: &TempDir, args: &[&str]) -> String {
    let out = invoke(dir, args);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    String::from_utf8(out.stderr).unwrap()
}

#[test]
fn readme_shows_the_tested_recipe() {
    assert!(include_str!("../README.md").contains(TEST));
}

#[test]
fn menu_with_only_its_own_command_rejects_arguments() {
    let dir = project();
    assert_eq!(just(&dir, &["test"]), "Running every test\n");
    let error = usage_error(&dir, &["test", "docs"]);
    assert!(
        error.starts_with("Unexpected argument \"docs\".\n\njust test\n\nRun every test.\n"),
        "{error}"
    );
    assert!(!error.contains("Rendering"));
    let help = just(&dir, &["test", "help"]);
    assert_eq!(help, "just test\n\nRun every test.\n");
    // The flag is the recipe's, which takes no arguments, so `just` reports it.
    let out = invoke(&dir, &["test", "-h"]);
    assert!(!out.status.success() && out.stdout.is_empty());
    assert!(String::from_utf8_lossy(&out.stderr).contains("does not contain recipe `-h`"));
}

#[test]
fn menu_with_only_its_own_command_is_listed_like_a_recipe() {
    let dir = project();
    let overview = just(&dir, &[]);
    assert!(
        overview.starts_with("just <command> [arguments]\n\n  just test   "),
        "{overview}"
    );
    assert!(overview.contains("  just docs                 1 command    Build and check"));
    assert!(overview.contains("  just check [fast] [path]  2 commands   Check everything."));
    assert!(overview.contains("  just tools                1 command\n"));
    assert_eq!(overview.matches("command").count(), 4, "{overview}");
    let tree = just(&dir, &["default", "--tree"]);
    assert!(
        tree.starts_with("just\n├── just test  Run every test.\n├── Menus\n"),
        "{tree}"
    );
    let expanded = just(&dir, &["default", "--expanded"]);
    assert!(expanded.starts_with("just <command> [arguments]\n\n  just test   "));
    assert!(!expanded.contains("Tests"));
}

#[test]
fn own_command_runs_beside_subcommands() {
    let dir = project();
    assert_eq!(just(&dir, &["check"]), "Checking all\n");
    assert_eq!(
        just(&dir, &["check", "fast", "src"]),
        "Checking all fast src\n"
    );
    assert_eq!(just(&dir, &["check", "types"]), "Checking types\n");
    let error = usage_error(&dir, &["check", "a", "b", "c"]);
    assert!(
        error.starts_with("Unexpected argument \"c\".\n\njust check [command] [arguments]\n"),
        "{error}"
    );
    assert!(error.contains("just check types "));
    let help = just(&dir, &["check", "help"]);
    assert!(help.starts_with("just check [command] [arguments]\n"));
    assert!(help.contains("  just check [fast] [path]   Check everything, or only one path."));
    let expanded = just(&dir, &["default", "--expanded"]);
    assert!(expanded.contains("    just check [fast] [path]   Check everything.\n"));
    let tree = just(&dir, &["default", "--tree"]);
    assert!(
        tree.contains(
            "│   └── just check [fast] [path]\n│       └── Checks\n│           └── types\n└── Modules\n"
        ),
        "{tree}"
    );
}

#[test]
fn completions_offer_the_options_of_an_own_command() {
    let dir = project();
    let script = just(&dir, &["default", "--completions", "fish"]);
    assert!(script.contains("'test\tRun every test.'"));
    assert!(script.contains("'fast\tOption for check' 'types\tCheck the types.'"));
}
