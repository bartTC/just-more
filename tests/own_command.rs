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

[positional-arguments]
[script("just-more")]
check *args:
    recipe = "_check all"
    flags = ["fast"]
    help = "Check everything."

    [types]
    recipe = "_check types"
    help = "Check the types."

    [files]
    recipe = "_check"
    args = "[path]"
    help = "Check the given paths."

# Build and check the manual.
[positional-arguments]
[script("just-more")]
docs *args:
    [Build]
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
    // A flag counts like any other word.
    let error = usage_error(&dir, &["test", "-h"]);
    assert!(error.starts_with("Unexpected argument \"-h\"."), "{error}");
}

#[test]
fn menu_with_only_its_own_command_is_listed_like_a_recipe() {
    let dir = project();
    let overview = just(&dir, &[]);
    assert!(
        overview.starts_with("just <command> [arguments]\n\n  just test   "),
        "{overview}"
    );
    assert!(overview.contains("  just docs          1 command    Build and check"));
    assert!(overview.contains("  just check [fast]  3 commands   Check everything."));
    assert!(overview.contains("  just tools         1 command\n"));
    assert_eq!(overview.matches("command").count(), 4, "{overview}");
    let tree = just(&dir, &["default", "--tree"]);
    assert!(
        tree.starts_with("just\n├── just test  Run every test.\n├── just check [fast]\n"),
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
    assert_eq!(just(&dir, &["check", "fast"]), "Checking all fast\n");
    assert_eq!(just(&dir, &["check", "types"]), "Checking types\n");
    // The paths belong to a command of their own.
    assert_eq!(just(&dir, &["check", "files", "src"]), "Checking src\n");
    let error = usage_error(&dir, &["check", "a", "b", "c"]);
    assert!(
        error.starts_with("Unknown command \"a\".\n\njust check [command] [arguments]\n"),
        "{error}"
    );
    assert!(error.contains("just check types "));
    let help = just(&dir, &["check", "help"]);
    assert!(help.starts_with("just check [command] [arguments]\n"));
    assert!(help.contains("  just check [fast]         Check everything.\n"));
    assert!(help.contains("  just check files [path]   Check the given paths.\n"));
    let expanded = just(&dir, &["default", "--expanded"]);
    assert!(expanded.contains("  just check [fast]         Check everything.\n"));
    let tree = just(&dir, &["default", "--tree"]);
    assert!(
        tree.contains("├── just check [fast]\n│   ├── types\n│   └── files [path]\n"),
        "{tree}"
    );
}

/// A group below a runnable menu or a runnable group still lists its commands
/// when it is called alone.
#[test]
fn groups_below_a_runnable_parent_list_their_commands() {
    let dir = tempdir().unwrap();
    let source = r#"[positional-arguments]
[script("just-more")]
test *args:
    recipe = "_run all"
    help = "Run every suite."

    [Report.coverage]
    recipe = "_run coverage"
    help = "Show the coverage."

    [Check]
    recipe = "_run check"
    help = "Run every check."

    [Check.Links.external]
    recipe = "_run external"
    help = "Check the external links."

[positional-arguments]
_run *args:
    @echo "ran $*"
"#;
    fs::write(dir.path().join("Justfile"), source).unwrap();
    assert_eq!(just(&dir, &["test"]), "ran all\n");
    assert_eq!(just(&dir, &["test", "check"]), "ran check\n");
    let report = just(&dir, &["test", "report"]);
    assert!(report.starts_with("just test report <command> [arguments]\n"));
    assert_eq!(report, just(&dir, &["test", "help", "report"]));
    let links = just(&dir, &["test", "check", "links"]);
    assert!(links.contains("just test check links external"), "{links}");
    assert!(!links.contains("coverage"), "{links}");
    let error = usage_error(&dir, &["test", "check", "typo"]);
    assert!(
        error.starts_with("Unknown command \"check typo\"."),
        "{error}"
    );
}

/// Load a Justfile that breaks a rule and return what `just` printed.
fn load_error(source: &str, args: &[&str]) -> String {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("Justfile"), source).unwrap();
    let out = just_at(dir.path()).args(args).output().unwrap();
    assert!(!out.status.success(), "{args:?}");
    assert!(out.stdout.is_empty(), "{args:?}");
    String::from_utf8(out.stderr).unwrap()
}

#[test]
fn a_named_command_cannot_take_arguments_beside_commands_below_it() {
    let source = r#"[positional-arguments]
[script("just-more")]
deploy *args:
    [region]
    recipe = "_deploy"
    args = "<region>"
    help = "Deploy one region."

    [region.dry]
    recipe = "_deploy dry"
    help = "Dry run."

_deploy *args:
    @echo "deploy $@"
"#;
    let error = load_error(source, &["deploy"]);
    assert!(
        error.contains("region takes arguments and has commands below it, so a word after it could be either. Give the arguments a command of their own, or list fixed words in flags."),
        "{error}"
    );
}

#[test]
fn the_menus_own_command_cannot_take_arguments_beside_commands_below_it() {
    let source = r#"[positional-arguments]
[script("just-more")]
check *args:
    recipe = "_check"
    args = "[path]"
    help = "Check everything."

    [types]
    recipe = "_check types"
    help = "Check the types."

[positional-arguments]
_check *args:
    @echo "checking $@"
"#;
    let error = load_error(source, &["check"]);
    assert!(
        error.contains("The menu's own command takes arguments and has commands below it, so a word after it could be either. Give the arguments a command of their own, or list fixed words in flags."),
        "{error}"
    );
}

#[test]
fn a_flag_cannot_share_its_name_with_a_command_below() {
    let source = r#"[positional-arguments]
[script("just-more")]
deploy *args:
    [region]
    recipe = "_deploy"
    flags = ["dry"]
    help = "Deploy one region."

    [region.dry]
    recipe = "_deploy dry"
    help = "Dry run."

_deploy *args:
    @echo "deploy $@"
"#;
    let error = load_error(source, &["deploy"]);
    assert!(
        error.contains("region has the flag \"dry\", which is also a command below it."),
        "{error}"
    );
    let menu = source
        .replace("deploy *args:\n    [region]\n    recipe = \"_deploy\"\n    flags = [\"dry\"]\n    help = \"Deploy one region.\"\n\n    [region.dry]\n    recipe = \"_deploy dry\"\n    help = \"Dry run.\"\n", "check *args:\n    recipe = \"_check\"\n    flags = [\"types\"]\n    help = \"Check everything.\"\n\n    [types]\n    recipe = \"_check types\"\n    help = \"Check the types.\"\n");
    assert_ne!(menu, source);
    let error = load_error(&menu, &["check"]);
    assert!(
        error.contains(
            "The menu's own command has the flag \"types\", which is also a command below it."
        ),
        "{error}"
    );
}

#[test]
fn completions_offer_the_options_of_an_own_command() {
    let dir = project();
    let script = just(&dir, &["default", "--completions", "fish"]);
    assert!(script.contains("'test\tRun every test.'"));
    assert!(script.contains("'fast\tOption for check' 'types\tCheck the types.'"));
}
