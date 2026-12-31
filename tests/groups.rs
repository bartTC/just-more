//! Commands can stand outside any group, and groups can nest.
mod support;
use std::fs;
use std::process::Output;
use support::just_at;
use tempfile::{TempDir, tempdir};

const DB: &str = r#"# Work with the local database.
[positional-arguments]
[script("just-more")]
db *args:
    [load]
    recipe = "_db load"
    args = "[file]"
    help = "Import a database dump."

    [dump]
    recipe = "_db dump"
    help = "Write the database to a file."
"#;

/// The README and the example Justfile show this menu. Keep them in step.
const OPS: &str = r#"# Operate the cloud setup.
[group("Operations")]
[positional-arguments]
[script("just-more")]
ops *args:
    [status]
    recipe = "_ops status"
    help = "Show the state of all apps."

    [AWS.templates]
    recipe = "_ops templates"
    help = "Compile the CloudFormation templates."

    [AWS.data.sync]
    recipe = "_ops sync"
    args = "[app]"
    help = "Copy the data from another app."
"#;

const OTHERS: &str = r#"
[default]
[private]
[positional-arguments]
[script("just-more")]
default *args:

# Run every test.
test:
    @echo "Running tests"

[positional-arguments]
[script("just-more")]
tools *args:
    recipe = "_ops own"
    help = "Run by the menu itself."

    [Network.Only.ping]
    recipe = "_ops ping"
    help = "Ping the apps."

    [late]
    recipe = "_ops late"
    help = "Declared after a group."

[positional-arguments]
_db *args:
    @echo "db $@"

[positional-arguments]
_ops *args:
    @echo "ops $@"
"#;

/// Two menus and two recipes whose headings come from `label` and `[group]`.
/// Recipes are written out of alphabetical order.
const CHECKS: &str = r#"[positional-arguments]
[script("just-more")]
default *args:

[positional-arguments]
[script("just-more")]
db *args:
    label = "Database"

    [load]
    recipe = "_db"
    help = "Load the dump."

# Write the notes.
zeta:
    @echo zeta

# Print the notes.
alpha:
    @echo alpha

# Lint the code.
[group("Checks")]
lint:
    @echo lint

# Check things.
[group("Checks")]
[positional-arguments]
[script("just-more")]
check *args:
    label = "Quality"
    recipe = "_check"
    help = "Run every check."

    [links]
    recipe = "_links"
    help = "Check the links."

[positional-arguments]
_check:
    @echo check

[positional-arguments]
_links:
    @echo links

[positional-arguments]
_db *args:
    @echo "db $@"
"#;

fn project() -> TempDir {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("Justfile"), format!("{DB}\n{OPS}{OTHERS}")).unwrap();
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

#[test]
fn readme_and_example_show_the_tested_menu() {
    assert!(include_str!("../README.md").contains(OPS));
    assert!(include_str!("../example/Justfile").contains(OPS));
}

#[test]
fn commands_run_through_the_words_of_their_tables() {
    let dir = project();
    assert_eq!(just(&dir, &["db", "load", "a.sql"]), "db load a.sql\n");
    assert_eq!(just(&dir, &["ops", "status"]), "ops status\n");
    assert_eq!(just(&dir, &["ops", "aws", "templates"]), "ops templates\n");
    assert_eq!(
        just(&dir, &["ops", "aws", "data", "sync", "a"]),
        "ops sync a\n"
    );
    assert_eq!(
        just(&dir, &["tools", "network", "only", "ping"]),
        "ops ping\n"
    );
    // A group is typed as its lowercase word. Its heading is not part of the command.
    for args in [&["ops", "templates"][..], &["ops", "AWS", "templates"]] {
        assert_eq!(invoke(&dir, args).status.code(), Some(2), "{args:?}");
    }
}

#[test]
fn a_menu_without_groups_lists_its_commands_without_a_heading() {
    let dir = project();
    assert_eq!(
        just(&dir, &["db"]),
        "just db <command> [arguments]\n\
         just db help <command|group>\n\
         \n  \
           just db load [file]   Import a database dump.\n  \
           just db dump          Write the database to a file.\n"
    );
    let expanded = just(&dir, &["default", "--expanded"]);
    // Without a heading the menu keeps its own rule line, and its commands follow directly.
    assert!(
        expanded.contains("\nDb ─") && expanded.contains("─\n  just db load [file] "),
        "{expanded}"
    );
    // Ordinary recipes stay ahead of a menu listed without a heading, which gets the rule.
    assert!(expanded.find("just test").unwrap() < expanded.find("Tools ─").unwrap());
    assert!(expanded.contains("─\n  just tools "), "{expanded}");
}

#[test]
fn nested_groups_show_their_path_under_the_heading() {
    let dir = project();
    let menu = just(&dir, &["ops"]);
    let lines: Vec<_> = menu.lines().filter(|l| !l.is_empty()).collect();
    assert!(lines[2].starts_with("  just ops status "), "{menu}");
    assert!(lines[3].starts_with("AWS ─"), "{menu}");
    assert!(lines[4].starts_with("  just ops aws templates "), "{menu}");
    assert!(lines[5].starts_with("AWS › Data ─"), "{menu}");
    assert!(
        lines[6].starts_with("  just ops aws data sync [app]"),
        "{menu}"
    );

    let expanded = just(&dir, &["default", "--expanded"]);
    assert!(expanded.contains("Operations ─"), "{expanded}");
    assert!(
        expanded.contains("\n  Ops\n    just ops status "),
        "{expanded}"
    );
    assert!(
        expanded.contains("\n  Ops › AWS\n    just ops aws templates "),
        "{expanded}"
    );
    assert!(
        expanded.contains("\n  Ops › AWS › Data\n    just ops aws data sync [app] "),
        "{expanded}"
    );
    // A group of a menu listed without a heading keeps its own name.
    assert!(
        expanded.contains("\n  Network › Only\n    just tools network only ping "),
        "{expanded}"
    );
}

#[test]
fn the_tree_nests_the_words_of_each_menu() {
    let dir = project();
    let tree = just(&dir, &["default", "--tree"]);
    let expected = [
        "├── just db\n│   ├── load [file]\n│   └── dump",
        "├── just tools\n│   ├── late\n│   └── network only ping",
        "└── Operations\n    └── just ops\n        ├── status\n        └── aws\n            ├── templates\n            └── data sync [app]",
    ];
    for part in expected {
        assert!(tree.contains(part), "{tree}");
    }
}

#[test]
fn help_finds_a_nested_group_by_name_or_path() {
    let dir = project();
    let data = just(&dir, &["ops", "help", "data"]);
    assert!(data.contains("AWS › Data ─"), "{data}");
    assert!(!data.contains("templates"), "{data}");
    let path = just(&dir, &["ops", "help", "aws", "data"]);
    assert!(path.contains("AWS › Data ─"), "{path}");
    assert!(!path.contains("templates"), "{path}");

    let aws = just(&dir, &["ops", "help", "AWS"]);
    assert!(aws.contains("templates") && aws.contains("sync"), "{aws}");
    assert!(!aws.contains("status"), "{aws}");

    let out = invoke(&dir, &["ops", "help", "nope"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("Unknown command or group"));
}

#[test]
fn ungrouped_commands_come_first_and_the_menus_own_help_describes_it() {
    let dir = project();
    let menu = just(&dir, &["tools", "help"]);
    assert!(
        menu.find("just tools late").unwrap() < menu.find("Network › Only").unwrap(),
        "{menu}"
    );
    assert!(menu.contains("Run by the menu itself."), "{menu}");
    // Without a comment above it, the menu's own command describes it in the overview.
    let overview = just(&dir, &["default", "--overview"]);
    assert!(
        overview.find("just test").unwrap() < overview.find("just tools").unwrap(),
        "{overview}"
    );
    assert!(
        overview.contains("just tools  3 commands   Run by the menu itself."),
        "{overview}"
    );
}

#[test]
fn a_value_outside_a_command_is_rejected() {
    let dir = tempdir().unwrap();
    let menu =
        "[positional-arguments]\n[script(\"just-more\")]\ndb *args:\n    title = 'Database'\n";
    fs::write(dir.path().join("Justfile"), menu).unwrap();
    let out = just_at(dir.path()).args(["db", "x"]).output().unwrap();
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr)
            .contains("the menu's own command: unknown field `title`")
    );
}

#[test]
fn groups_and_labels_set_the_headings() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("Justfile"), CHECKS).unwrap();
    let expanded = just(&dir, &["default", "--expanded"]);
    // A menu's label replaces its recipe name as the heading. Its group keeps the Checks heading.
    assert!(expanded.contains("Database ─"), "{expanded}");
    assert!(expanded.contains("Checks ─"), "{expanded}");
    assert!(
        expanded.contains("\n  Quality\n    just check "),
        "{expanded}"
    );
    assert!(
        expanded.contains("    just check links   Check the links."),
        "{expanded}"
    );
    assert!(expanded.contains("  just lint "), "{expanded}");
    assert_eq!(just(&dir, &["check"]), "check\n");
    assert_eq!(just(&dir, &["check", "links"]), "links\n");
    assert_eq!(just(&dir, &["lint"]), "lint\n");
}

/// A group's label is its heading. Its name stays the word that is typed.
#[test]
fn a_label_names_a_group_without_changing_its_command() {
    let dir = tempdir().unwrap();
    let source = r#"[positional-arguments]
[script("just-more")]
ops *args:
    [aws]
    label = "AWS & Azure"
    recipe = "_run cloud"
    help = "Show both clouds."

    [aws.data]
    label = "Data stores"

    [aws.data.sync]
    recipe = "_run sync"
    help = "Copy the data."

    [plain.status]
    recipe = "_run status"
    help = "Show the status."

    [iOS.build]
    recipe = "_run ios"
    help = "Build the app."

[positional-arguments]
_run *args:
    @echo "ran $*"
"#;
    fs::write(dir.path().join("Justfile"), source).unwrap();
    let menu = just(&dir, &["ops"]);
    assert!(menu.contains("\nAWS & Azure ─"), "{menu}");
    assert!(menu.contains("\nAWS & Azure › Data stores ─"), "{menu}");
    // A lowercase name gets a capital letter, and one with a capital keeps it.
    assert!(menu.contains("\nPlain ─"), "{menu}");
    assert!(menu.contains("\niOS ─"), "{menu}");
    assert_eq!(just(&dir, &["ops", "ios", "build"]), "ran ios\n");
    assert!(menu.contains("  just ops aws data sync "), "{menu}");
    assert_eq!(just(&dir, &["ops", "aws"]), "ran cloud\n");
    assert_eq!(just(&dir, &["ops", "aws", "data", "sync"]), "ran sync\n");
    let data = just(&dir, &["ops", "aws", "data"]);
    assert!(data.starts_with("just ops aws data <command> [arguments]\n"));
    // The label has to be a string, and a name with a space points to it.
    for (table, message) in [
        ("[aws]\n    label = 1", "Expected a string for label"),
        (
            "[\"AWS & Azure\"]\n    label = \"x\"",
            "name the group with one word and set its label",
        ),
    ] {
        let broken = source.replacen("[aws]\n    label = \"AWS & Azure\"", table, 1);
        assert_ne!(broken, source);
        fs::write(dir.path().join("Justfile"), broken).unwrap();
        let out = just_at(dir.path()).args(["ops"]).output().unwrap();
        assert!(!out.status.success());
        let error = String::from_utf8(out.stderr).unwrap();
        assert!(error.contains(message), "{error}");
    }
}

#[test]
fn recipes_keep_the_order_of_the_justfile() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("Justfile"), CHECKS).unwrap();
    let overview = just(&dir, &["default", "--overview"]);
    assert!(
        overview.find("just zeta").unwrap() < overview.find("just alpha").unwrap(),
        "{overview}"
    );
}

#[test]
fn a_group_alone_lists_its_commands_and_succeeds() {
    let dir = project();
    let aws = just(&dir, &["ops", "aws"]);
    assert!(aws.contains("just ops aws templates"), "{aws}");
    assert!(aws.contains("just ops aws data sync [app]"), "{aws}");
    assert!(!aws.contains("status"), "{aws}");
    assert!(!aws.contains("Missing subcommand"), "{aws}");
    let data = just(&dir, &["ops", "aws", "data"]);
    assert!(data.contains("just ops aws data sync [app]"), "{data}");
    assert!(!data.contains("templates"), "{data}");
}
