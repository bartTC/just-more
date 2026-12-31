//! An alias keeps a recipe's old name working after it moved into a menu.
mod support;
use std::fs;
use support::just_at;
use tempfile::{TempDir, tempdir};

/// The README shows this recipe. Keep both in step.
const TEST: &str = r#"# Run the tests.
[positional-arguments]
[script("just-more")]
test *args:
    [Suites.py]
    recipe = "_test_py"
    args = "[args...]"
    help = "Run the Python tests."

alias pytest := _test_py

# Run the Python tests.
[private]
[positional-arguments]
_test_py *args:
    @printf 'pytest %s\n' "$@"
"#;

const OTHERS: &str = r#"
[private]
alias py := _test_py

[default]
[private]
[positional-arguments]
[script("just-more")]
default *args:
"#;

fn project() -> TempDir {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("Justfile"), format!("{TEST}{OTHERS}")).unwrap();
    dir
}

fn just(dir: &TempDir, args: &[&str]) -> String {
    let out = just_at(dir.path()).args(args).output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn readme_shows_the_tested_recipe() {
    assert!(include_str!("../README.md").contains(TEST));
}

#[test]
fn the_old_name_and_the_menu_command_run_the_same_recipe() {
    let dir = project();
    let expected = "pytest -k\npytest two words\n";
    assert_eq!(just(&dir, &["pytest", "-k", "two words"]), expected);
    assert_eq!(just(&dir, &["test", "py", "-k", "two words"]), expected);
}

#[test]
fn flags_reach_the_recipe_under_both_names() {
    let dir = project();
    assert_eq!(just(&dir, &["pytest", "-h"]), "pytest -h\n");
    assert_eq!(just(&dir, &["test", "py", "-h"]), "pytest -h\n");
    let help = just(&dir, &["test", "help", "py"]);
    assert!(help.contains("Run the Python tests."), "{help}");
    assert!(!help.contains("pytest"), "{help}");
}

#[test]
fn the_listings_show_a_public_alias_in_its_own_section() {
    let dir = project();
    for view in ["--expanded", "--overview", "--tree"] {
        let text = just(&dir, &["default", view]);
        assert!(text.contains("Aliases"), "{view}: {text}");
        assert!(text.contains("just pytest [args...]"), "{view}: {text}");
        assert!(text.contains("just test"), "{view}: {text}");
        assert!(!text.contains("_test_py"), "{view}: {text}");
    }
}

#[test]
fn a_private_alias_runs_but_stays_out_of_the_listings() {
    let dir = project();
    assert_eq!(just(&dir, &["py", "-x"]), "pytest -x\n");
    for view in ["--expanded", "--overview", "--tree"] {
        let text = just(&dir, &["default", view]);
        assert!(!text.contains("just py "), "{view}: {text}");
    }
}
