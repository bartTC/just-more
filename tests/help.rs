//! Only the word `help` asks for help, and only ahead of the command.
//!
//! Everything after a command belongs to its recipe, so a tool behind a menu
//! keeps its own `help`, `-h` and `--help`.
mod support;
use std::fs;
use std::io::Write;
use std::process::{Command, Output, Stdio};
use support::{BIN, just_at};
use tempfile::{TempDir, tempdir};

const ROOT: &str = r#"mod api

[default]
[private]
[positional-arguments]
[script("just-more", "--overview")]
default *args:

[positional-arguments]
help *args:
    @just default help "$@"

# Compile the project.
build:
    @echo "ran build"

# Run the tests.
[positional-arguments]
[script("just-more")]
test *args:
    [Py]
    recipe = "_run pytest"
    args = "[args...]"
    help = "Run the Python tests."
    long_help = "Run the Python tests. Arguments go to the test runner."

    [JS.unit]
    recipe = "_run vitest"
    args = "[args...]"
    help = "Run the JavaScript unit tests."

    [JS.e2e]
    recipe = "_run playwright"
    help = "Run the browser tests."

# Check everything.
[positional-arguments]
[script("just-more")]
check *args:
    recipe = "_run check"
    flags = ["--fast"]
    help = "Check everything."

    [types]
    recipe = "_run types"
    help = "Check the types."

    [files]
    recipe = "_run check"
    args = "[path]"
    help = "Check the given paths."

# Lint the sources.
[positional-arguments]
[script("just-more")]
lint *args:
    recipe = "_run lint"
    args = "[args...]"
    help = "Lint the sources."

[positional-arguments]
_run *args:
    @echo "ran $*"
"#;

const API: &str = r#"# Answer a ping.
ping:
    @echo "ran ping"

[positional-arguments]
[script("just-more")]
docs *args:
    [Build.pdf]
    recipe = "api::_render"
    help = "Render the API manual."

_render:
    @echo "ran render"
"#;

fn project() -> TempDir {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("Justfile"), ROOT).unwrap();
    fs::write(dir.path().join("api.just"), API).unwrap();
    dir
}

fn invoke(dir: &TempDir, args: &[&str]) -> Output {
    just_at(dir.path()).args(args).output().unwrap()
}

fn just(dir: &TempDir, args: &[&str]) -> String {
    let out = invoke(dir, args);
    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn usage_error(dir: &TempDir, args: &[&str]) -> String {
    let out = invoke(dir, args);
    assert_eq!(out.status.code(), Some(2), "{args:?}");
    assert!(out.stdout.is_empty(), "{args:?}");
    String::from_utf8(out.stderr).unwrap()
}

const PY: &str =
    "just test py [args...]\n\nRun the Python tests. Arguments go to the test runner.\n";

#[test]
fn help_ahead_of_a_command_describes_it() {
    let dir = project();
    assert_eq!(just(&dir, &["test", "help", "py"]), PY);
}

#[test]
fn project_help_gives_the_same_answer_as_the_menu() {
    let dir = project();
    assert_eq!(just(&dir, &["help", "test", "py"]), PY);
    for path in [&["js"][..], &["js", "unit"], &["js", "e2e"], &["py"]] {
        let menu = just(&dir, &[&["test", "help"], path].concat());
        assert_eq!(just(&dir, &[&["help", "test"], path].concat()), menu);
        assert!(!menu.contains("ran "), "{menu}");
    }
}

#[test]
fn help_for_a_menu_lists_its_commands() {
    let dir = project();
    let menu = just(&dir, &["test"]);
    assert!(menu.starts_with("just test <command> [arguments]\njust test help <command|group>\n"));
    assert!(menu.contains("  just test js unit [args...] "), "{menu}");
    assert_eq!(just(&dir, &["test", "help"]), menu);
    assert_eq!(just(&dir, &["help", "test"]), menu);
}

#[test]
fn bare_help_lists_every_command() {
    let dir = project();
    let expanded = just(&dir, &["help"]);
    assert!(
        expanded.contains("just test js unit [args...]"),
        "{expanded}"
    );
    assert!(expanded.contains("  just help [command] "), "{expanded}");
    assert_eq!(just(&dir, &["default", "help"]), expanded);
    assert_eq!(just(&dir, &["default", "--expanded"]), expanded);
    // Bare `just` keeps the view chosen on the default recipe.
    let overview = just(&dir, &[]);
    assert_eq!(just(&dir, &["default", "--overview"]), overview);
    assert_ne!(overview, expanded);
}

/// Projects set up before `just help <command>` keep their recipe.
#[test]
fn an_older_help_recipe_still_lists_every_command() {
    let dir = project();
    let older = ROOT.replace(
        "[positional-arguments]\nhelp *args:\n    @just default help \"$@\"",
        "help:\n    @just default --expanded",
    );
    assert_ne!(older, ROOT);
    fs::write(dir.path().join("Justfile"), older).unwrap();
    let expanded = just(&dir, &["help"]);
    assert!(expanded.contains("  just help   "), "{expanded}");
    assert!(expanded.contains("List every command with its description."));
    assert_eq!(just(&dir, &["default", "--expanded"]), expanded);
    assert_eq!(just(&dir, &["test", "help", "py"]), PY);
}

#[test]
fn every_word_after_a_command_reaches_the_recipe() {
    let dir = project();
    for (args, ran) in [
        (
            &["test", "py", "foo", "bar", "help"][..],
            "pytest foo bar help",
        ),
        (&["test", "py", "foo", "bar", "-h"], "pytest foo bar -h"),
        (
            &["test", "py", "foo", "bar", "--help"],
            "pytest foo bar --help",
        ),
        (&["test", "py", "foo", "help", "bar"], "pytest foo help bar"),
        (
            &["test", "py", "foo", "bar", "helper"],
            "pytest foo bar helper",
        ),
        (&["test", "py", "-k", "help"], "pytest -k help"),
        (&["test", "py", "help"], "pytest help"),
        (&["test", "py", "-h"], "pytest -h"),
        (&["test", "py", "--help"], "pytest --help"),
        (&["test", "js", "unit", "help"], "vitest help"),
        (&["test", "js", "unit", "--help"], "vitest --help"),
        (&["lint", "-h"], "lint -h"),
        (&["lint", "--help"], "lint --help"),
        (&["check", "files", "-h"], "check -h"),
    ] {
        assert_eq!(just(&dir, args), format!("ran {ran}\n"), "{args:?}");
    }
}

#[test]
fn flags_ask_for_no_help_from_a_menu() {
    let dir = project();
    for (args, expected) in [
        (&["test", "-h"][..], "Unknown command \"-h\"."),
        (&["test", "--help"], "Unknown command \"--help\"."),
        (&["test", "-h", "py"], "Unknown command \"-h py\"."),
        (&["test", "--help", "py"], "Unknown command \"--help py\"."),
        (&["test", "js", "-h"], "Unknown command \"js -h\"."),
        (&["default", "-h"], "Unknown command \"-h\"."),
        (&["default", "--help"], "Unknown command \"--help\"."),
        // A plain word is counted. The recipe takes no arguments.
        (
            &["test", "js", "e2e", "help"],
            "Unexpected argument \"help\".",
        ),
    ] {
        let error = usage_error(&dir, args);
        assert!(error.starts_with(expected), "{args:?}: {error}");
    }
}

/// The menu never answers the flags itself. It counts them like any other
/// word, so a command that declares no arguments rejects them, and one that
/// takes arguments passes them on.
#[test]
fn flags_count_as_arguments() {
    let dir = project();
    for args in [
        &["test", "js", "e2e", "-h"][..],
        &["test", "js", "e2e", "--", "-h"],
        &["api", "docs", "build", "pdf", "-h"],
    ] {
        let error = usage_error(&dir, args);
        assert!(error.starts_with("Unexpected argument \"-h\"."), "{error}");
    }
    let error = usage_error(&dir, &["test", "js", "e2e", "--help"]);
    assert!(
        error.starts_with("Unexpected argument \"--help\".\n\njust test js e2e\n"),
        "{error}"
    );
    assert!(error.contains("Run the browser tests."), "{error}");
    // The menu's own command takes no words but its flags. A path needs the
    // command `files`, and a flag-shaped word counts as that argument.
    assert_eq!(just(&dir, &["check", "--fast"]), "ran check --fast\n");
    assert_eq!(
        just(&dir, &["check", "files", "--fast"]),
        "ran check --fast\n"
    );
    let error = usage_error(&dir, &["check", "--fast", "src"]);
    assert!(error.starts_with("Unknown command \"src\"."), "{error}");
    assert_eq!(
        just(&dir, &["test", "py", "-k", "login", "-x"]),
        "ran pytest -k login -x\n"
    );
}

#[test]
fn help_inside_a_command_path_is_an_unknown_command() {
    let dir = project();
    let error = usage_error(&dir, &["test", "js", "help", "unit"]);
    assert!(
        error.starts_with("Unknown command \"js help unit\"."),
        "{error}"
    );
    let error = usage_error(&dir, &["test", "js", "help"]);
    assert!(error.starts_with("Unknown command \"js help\"."), "{error}");
}

#[test]
fn a_double_dash_hands_the_rest_to_the_recipe() {
    let dir = project();
    for (args, ran) in [
        (&["test", "py", "--", "-h"][..], "pytest -h"),
        (&["test", "py", "--", "help"], "pytest help"),
        (&["test", "py", "--", "-k", "help"], "pytest -k help"),
        (&["test", "py", "--"], "pytest"),
        // Only the first one is ours. Later ones belong to the recipe.
        (&["test", "py", "--", "--", "-x"], "pytest -- -x"),
        (&["test", "py", "a", "--", "b"], "pytest a -- b"),
        // A command of its own takes a word that would otherwise ask for help
        // or name a subcommand.
        (&["check", "files", "--", "help"], "check help"),
        (&["check", "files", "help"], "check help"),
        (&["check", "files", "--", "types"], "check types"),
        (&["check", "types"], "types"),
        (&["lint", "--", "help"], "lint help"),
    ] {
        assert_eq!(just(&dir, args), format!("ran {ran}\n"), "{args:?}");
    }
}

#[test]
fn a_double_dash_is_not_counted_as_an_argument() {
    let dir = project();
    assert_eq!(
        just(&dir, &["check", "files", "--", "src"]),
        "ran check src\n"
    );
    let error = usage_error(&dir, &["check", "files", "--", "src", "lib"]);
    assert!(error.starts_with("Unexpected argument \"lib\"."), "{error}");
    let error = usage_error(&dir, &["test", "js", "e2e", "--", "help"]);
    assert!(
        error.starts_with("Unexpected argument \"help\"."),
        "{error}"
    );
    // Ahead of the command it is no command.
    let error = usage_error(&dir, &["test", "--", "py"]);
    assert!(error.starts_with("Unknown command \"-- py\"."), "{error}");
}

#[test]
fn help_comes_first_for_a_menu_that_runs_a_command_itself() {
    let dir = project();
    let check = just(&dir, &["check", "help"]);
    assert!(
        check.starts_with("just check [command] [arguments]\n"),
        "{check}"
    );
    assert_eq!(just(&dir, &["help", "check"]), check);
    let types = "just check types\n\nCheck the types.\n";
    assert_eq!(just(&dir, &["check", "help", "types"]), types);
    assert_eq!(just(&dir, &["help", "check", "types"]), types);
    let lint = "just lint [args...]\n\nLint the sources.\n";
    assert_eq!(just(&dir, &["lint", "help"]), lint);
    assert_eq!(just(&dir, &["help", "lint"]), lint);
    assert_eq!(just(&dir, &["lint", "src"]), "ran lint src\n");
}

#[test]
fn project_help_follows_modules_to_their_menus() {
    let dir = project();
    let pdf = "just api docs build pdf\n\nRender the API manual.\n";
    assert_eq!(just(&dir, &["api", "docs", "help", "build", "pdf"]), pdf);
    assert_eq!(just(&dir, &["help", "api", "docs", "build", "pdf"]), pdf);
    assert_eq!(
        just(&dir, &["help", "api", "docs"]),
        just(&dir, &["api", "docs", "help"])
    );
    assert_eq!(
        just(&dir, &["help", "api", "ping"]),
        "just api ping\n\nAnswer a ping.\n"
    );
    assert!(just(&dir, &["help", "api"]).starts_with("just api\n"));
    let error = usage_error(&dir, &["help", "api", "nope"]);
    assert!(
        error.starts_with("Unknown command or group \"nope\".\n\njust api "),
        "{error}"
    );
}

#[test]
fn project_help_describes_recipes_and_groups() {
    let dir = project();
    assert_eq!(
        just(&dir, &["help", "build"]),
        "just build\n\nCompile the project.\n"
    );
    let test = just(&dir, &["help", "test"]);
    assert!(
        test.contains("just test py") && test.contains("just test js unit"),
        "{test}"
    );
    assert!(!test.contains("just build"), "{test}");
    assert_eq!(just(&dir, &["default", "help", "test"]), test);
}

#[test]
fn unknown_help_topics_are_usage_errors() {
    let dir = project();
    for (args, expected) in [
        (&["help", "nope"][..], "Unknown command or group \"nope\"."),
        (
            &["help", "test", "nope"],
            "Unknown command or group \"nope\".",
        ),
        (
            &["test", "help", "nope"],
            "Unknown command or group \"nope\".",
        ),
    ] {
        let error = usage_error(&dir, args);
        assert!(error.starts_with(expected), "{args:?}: {error}");
    }
}

#[test]
fn completions_offer_the_same_paths_after_either_help() {
    let dir = project();
    let dump = just(&dir, &["--dump", "--dump-format", "json"]);
    let mut reader = Command::new(BIN)
        .current_dir(dir.path())
        .arg("--fish-data")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    reader
        .stdin
        .take()
        .unwrap()
        .write_all(dump.as_bytes())
        .unwrap();
    let rows = String::from_utf8(reader.wait_with_output().unwrap().stdout).unwrap();
    let choices = |prefix: &str| {
        rows.lines()
            .filter_map(|row| row.split_once('\t'))
            .filter(|(key, _)| *key == prefix)
            .map(|(_, tail)| tail.split('\t').next().unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(choices("help"), ["test", "check", "lint", "api"]);
    assert_eq!(choices("help test"), ["py", "js"]);
    assert_eq!(choices("help test"), choices("test help"));
    assert_eq!(choices("help test js"), ["unit", "e2e"]);
    assert_eq!(choices("help test js unit"), [""]);
    assert_eq!(choices("help api"), ["docs"]);
    assert_eq!(choices("help api docs"), choices("api docs help"));
    assert_eq!(choices("help api docs build"), ["pdf"]);
    assert!(choices("test").contains(&"help"));
    for prefix in ["test -h", "test --help", "test py help", "help build"] {
        assert!(choices(prefix).is_empty(), "{prefix}");
    }
}

/// A parent takes no argument, so `--` cannot make the next word one.
#[test]
fn a_double_dash_does_not_give_a_parent_an_argument() {
    let dir = project();
    let error = usage_error(&dir, &["check", "--", "help"]);
    assert!(error.starts_with("Unknown command \"help\"."), "{error}");
    let error = usage_error(&dir, &["check", "--", "types"]);
    assert!(error.starts_with("Unknown command \"types\"."), "{error}");
    let error = usage_error(&dir, &["test", "js", "bogus"]);
    assert!(
        error.starts_with("Unknown command \"js bogus\"."),
        "{error}"
    );
}

/// A group with no command of its own lists its commands and exits 0.
#[test]
fn a_group_alone_lists_its_commands() {
    let dir = project();
    let listing = just(&dir, &["test", "js"]);
    assert_eq!(listing, just(&dir, &["test", "help", "js"]));
    assert!(listing.contains("just test js unit [args...]"), "{listing}");
    assert!(!listing.contains("ran "), "{listing}");
    assert_eq!(
        just(&dir, &["api", "docs", "build"]),
        just(&dir, &["api", "docs", "help", "build"])
    );
}
