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
[positional-arguments]
[script("just-more")]
ops *args:
    [status]
    recipe = "_ops status"
    help = "Show the state of all apps."

    [AWS.templates]
    recipe = "_ops templates"
    help = "Compile the CloudFormation templates."

    [AWS.Data.sync]
    recipe = "_ops sync"
    args = "[source] [dest]"
    help = "Copy the data between apps."
"#;

const OTHERS: &str = r#"
[default]
[private]
[positional-arguments]
[script("just-more")]
default *args:
    [tools]
    recipe = "tools"
    help = "Listed next to the ordinary recipes."

# Run every test.
test:
    @echo "Running tests"

[positional-arguments]
[script("just-more")]
tools *args:
    [Network.Only.ping]
    recipe = "_ops ping"
    help = "Ping the apps."

    [late]
    recipe = "_ops late"
    help = "Declared after a group."

    [Empty]

    [Own.""]
    recipe = "_ops own"
    help = "Run by the menu itself."

[positional-arguments]
_db *args:
    @echo "db $@"

[positional-arguments]
_ops *args:
    @echo "ops $@"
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
fn commands_run_whatever_their_group() {
    let dir = project();
    assert_eq!(just(&dir, &["db", "load", "a.sql"]), "db load a.sql\n");
    assert_eq!(just(&dir, &["ops", "status"]), "ops status\n");
    assert_eq!(just(&dir, &["ops", "templates"]), "ops templates\n");
    assert_eq!(just(&dir, &["ops", "sync", "a", "b"]), "ops sync a b\n");
    // Group names are for display and never part of the command.
    assert_eq!(
        invoke(&dir, &["ops", "AWS", "templates"]).status.code(),
        Some(2)
    );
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
    let db = expanded.split("\nDb ─").nth(1).unwrap();
    assert!(db.contains("─\n  just db load [file] "), "{expanded}");
    // Ordinary recipes stay ahead of a menu listed without a group.
    assert!(expanded.find("just test").unwrap() < expanded.find("Tools ─").unwrap());
}

#[test]
fn nested_groups_share_one_heading() {
    let dir = project();
    let menu = just(&dir, &["ops"]);
    let lines: Vec<_> = menu.lines().filter(|l| !l.is_empty()).collect();
    assert!(lines[2].starts_with("  just ops status "), "{menu}");
    assert!(lines[3].starts_with("AWS ─"), "{menu}");
    assert!(lines[5].starts_with("AWS › Data ─"), "{menu}");
    assert!(
        lines[6].starts_with("  just ops sync [source] [dest]"),
        "{menu}"
    );

    let expanded = just(&dir, &["default", "--expanded"]);
    assert!(expanded.contains("\n  just ops status "), "{expanded}");
    assert!(
        expanded.contains("\n  AWS\n    just ops templates "),
        "{expanded}"
    );
    assert!(
        expanded.contains("\n  AWS › Data\n    just ops sync [source] [dest] "),
        "{expanded}"
    );
}

#[test]
fn the_tree_nests_the_groups() {
    let dir = project();
    let tree = just(&dir, &["default", "--tree"]);
    let expected = [
        "    ├── just db",
        "    │   ├── load [file]",
        "    │   └── dump",
        "    └── just ops",
        "        ├── status",
        "        └── AWS",
        "            ├── templates",
        "            └── Data",
        "                └── sync [source] [dest]",
    ];
    assert!(tree.contains(&expected.join("\n")), "{tree}");
    // A group that only holds the menu's own command has nothing to show.
    assert!(!tree.contains("Own"), "{tree}");
}

#[test]
fn help_finds_a_nested_group_by_name_or_path() {
    let dir = project();
    let data = just(&dir, &["ops", "help", "data"]);
    assert!(data.contains("AWS › Data ─"), "{data}");
    assert!(!data.contains("templates"), "{data}");
    assert_eq!(just(&dir, &["ops", "help", "aws", "data"]), data);

    let aws = just(&dir, &["ops", "help", "AWS"]);
    assert!(aws.contains("templates") && aws.contains("sync"), "{aws}");
    assert!(!aws.contains("status"), "{aws}");

    let out = invoke(&dir, &["ops", "help", "nope"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("Unknown command or group"));
}

#[test]
fn ungrouped_commands_come_first_and_empty_groups_leave_no_heading() {
    let dir = project();
    let menu = just(&dir, &["tools", "help"]);
    assert!(
        menu.find("just tools late").unwrap() < menu.find("Network › Only").unwrap(),
        "{menu}"
    );
    assert!(
        !menu.contains("Network ─") && !menu.contains("Empty"),
        "{menu}"
    );
    // The default menu's own commands join the ordinary recipes.
    let overview = just(&dir, &["default", "--overview"]);
    assert!(
        overview.starts_with("just <command> [arguments]\n\n  just test"),
        "{overview}"
    );
    assert!(
        overview.contains("Listed next to the ordinary recipes."),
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
    assert!(String::from_utf8_lossy(&out.stderr).contains("Expected a table for \"title\""));
}
