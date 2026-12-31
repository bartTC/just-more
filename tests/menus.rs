//! Exercise the public Justfile interface with this build first on PATH.
mod support;

use std::process::{Command, Output};
use support::{BIN, just_at};

fn invoke(args: &[&str]) -> Output {
    just_at("example")
        .args(args)
        .output()
        .expect("install just to run integration tests")
}

fn just(args: &[&str]) -> String {
    let output = invoke(args);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn readme_matches_the_runnable_example() {
    let readme = include_str!("../README.md");
    let example = include_str!("../example/Justfile");
    for block in readme.split("```just\n").skip(1) {
        let (recipes, _) = block.split_once("```").unwrap();
        assert!(example.contains(recipes), "{recipes}");
    }
    assert!(readme.contains(&just(&["default", "--tree"])));
}

/// The example opens with a comment that shows its own listings.
#[test]
fn example_header_shows_its_listings() {
    let example = include_str!("../example/Justfile");
    for view in ["--overview", "--expanded"] {
        let out = just_at("example")
            .env("COLUMNS", "80")
            .args(["default", view])
            .output()
            .unwrap();
        let shown: Vec<_> = String::from_utf8(out.stdout)
            .unwrap()
            .lines()
            .map(|line| format!("# {line}").trim_end().to_owned())
            .collect();
        assert!(example.contains(&shown.join("\n")), "{view}");
    }
}

#[test]
fn plain_recipes_and_nested_menus_share_the_example() {
    let overview = just(&["default", "--overview"]);
    let tree = just(&["default", "--tree"]);
    assert!(overview.starts_with("just <command> [arguments]\n\n  just build "));
    assert!(tree.starts_with("just\n├── just build "));
    for output in [&overview, &tree] {
        assert!(!output.contains("Recipes"));
        assert!(output.find("just test").unwrap() < output.find("Development").unwrap());
        for name in ["build", "clean", "test", "links", "deploy", "docs"] {
            assert_eq!(
                output.matches(&format!("just {name}")).count(),
                1,
                "{output}"
            );
        }
        assert!(output.contains("Check the project links."));
        assert!(!output.contains("_render"));
    }
    assert!(tree.contains("└── production\n"));
    assert!(tree.contains("├── prepare\n"));
    assert!(tree.contains("└── publish\n"));
    assert_eq!(just(&["links"]), "Checking project links\n");
    assert_eq!(
        just(&["deploy", "production", "prepare"]),
        "Running deploy prepare for production\n"
    );
    // The same word names a command on two levels.
    assert_eq!(
        just(&["deploy", "status"]),
        "Running deploy status for all\n"
    );
    assert_eq!(
        just(&["deploy", "production", "status"]),
        "Running deploy status for production\n"
    );
    let production = just(&["deploy", "help", "production"]);
    assert!(production.contains("production publish"));
    assert!(!production.contains("staging"));
    for shell in ["fish", "zsh"] {
        let script = just(&["completions", shell]);
        assert!(script.contains("Check the project links."));
        assert!(script.contains("deploy production"));
    }
}

#[test]
fn overview_aligns_command_counts_only_for_menus() {
    let overview = just(&["default", "--overview"]);
    assert!(overview.contains("  just docs    4 commands       Build and check the manual."));
    assert!(overview.contains("  just deploy  5 commands       Preview a deployment."));
    assert!(overview.contains("  just ops     3 commands       Operate the cloud setup."));
    assert_eq!(overview.matches(" commands ").count(), 3);
    assert!(
        overview.contains("  just completions <fish|zsh>   Print or install shell completions.")
    );
    assert_eq!(just(&[]), overview);
    for args in [&["help"][..], &["docs"], &["default", "help", "Operations"]] {
        assert!(!just(args).contains("4 commands"));
    }
}

#[test]
fn cli_identifies_itself() {
    let version = Command::new(BIN).arg("--version").output().unwrap();
    assert_eq!(
        String::from_utf8(version.stdout).unwrap().trim(),
        concat!("just-more ", env!("CARGO_PKG_VERSION"))
    );
    let help = Command::new(BIN).arg("-h").output().unwrap();
    for alias in ["help", "--help"] {
        assert_eq!(Command::new(BIN).arg(alias).output().unwrap(), help);
    }
    assert!(String::from_utf8_lossy(&help.stdout).contains("[script(\"just-more\")]"));
}

#[test]
fn overview_tree_and_group_help() {
    assert!(just(&[]).contains("just docs"));
    assert_eq!(just(&["help"]), just(&["default", "--expanded"]));
    let tree = just(&["default", "--tree"]);
    assert!(tree.contains("├── build\n│       │   ├── html\n│       │   └── pdf\n"));
    assert!(!tree.contains("_render"));
    // A heading of the overview comes from `[group]` and answers in any case.
    let menus = just(&["default", "help", "Operations"]);
    assert_eq!(menus, just(&["default", "help", "operations"]));
    assert!(menus.contains("just deploy"));
    assert!(!menus.contains("just docs"));
    assert!(!menus.contains("just test"));
    let group = just(&["docs", "help", "check"]);
    assert!(group.contains("check links"));
    assert!(!group.contains("build html"));
}

#[test]
fn intermediate_help_only_lists_descendants() {
    let branch = just(&["docs", "help", "build"]);
    assert!(branch.contains("just docs build html"));
    assert!(branch.contains("just docs build pdf"));
    assert!(!branch.contains("check"));
    let leaf = just(&["docs", "help", "build", "html"]);
    assert_eq!(
        leaf.trim(),
        "just docs build html\n\nBuild the HTML manual."
    );
}

#[test]
fn long_help_is_only_shown_for_the_requested_command() {
    for args in [
        &["docs"][..],
        &["docs", "help", "build"],
        &["help", "docs", "build"],
    ] {
        let menu = just(args);
        assert!(menu.contains("Build the PDF manual."));
        assert!(!menu.contains("offline reading"));
    }
    let detail = just(&["docs", "help", "build", "pdf"]);
    assert_eq!(detail, just(&["help", "docs", "build", "pdf"]));
    assert!(detail.starts_with("just docs build pdf\n\nBuild a single PDF"));
    assert!(detail.contains("printing.\n\nTo check for broken links"));
    assert!(!detail.contains("Build the PDF manual."));
    assert!(!detail.contains("Rendering pdf"));
}

#[test]
fn groups_list_their_commands_and_pass_arguments_on() {
    let help = just(&["docs", "help", "check"]);
    assert!(help.contains("just docs check chapter <name>"));
    assert!(help.contains("just docs check links"));
    assert_eq!(just(&["docs", "check", "links"]), "Checking links\n");
    assert_eq!(
        just(&["docs", "check", "chapter", "Getting started"]),
        "Checking Getting started\n"
    );
    // A chapter may be named like a command, since a word is never both.
    assert_eq!(
        just(&["docs", "check", "chapter", "links"]),
        "Checking links\n"
    );
    assert_eq!(just(&["docs", "build", "pdf"]), "Rendering pdf\n");
}

#[test]
fn invalid_arguments_never_start_a_target() {
    for (args, message, usage) in [
        (
            &["docs", "check", "chapter"][..],
            "Missing required argument <name>.",
            "just docs check chapter <name>",
        ),
        (
            &["docs", "build", "pdf", "extra"],
            "Unexpected argument \"extra\".",
            "just docs build pdf",
        ),
        (
            &["docs", "typo"],
            "Unknown command \"typo\".",
            "just docs <command> [arguments]",
        ),
    ] {
        let out = invoke(args);
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
        let error = String::from_utf8(out.stderr).unwrap();
        assert!(
            error.starts_with(&format!("{message}\n\n{usage}\n")),
            "{error}"
        );
    }
}

/// A group is a level of the menu and lists its commands as the menu does.
#[test]
fn group_alone_lists_its_commands() {
    let out = invoke(&["docs", "build"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stderr.is_empty());
    let listing = String::from_utf8(out.stdout).unwrap();
    assert!(listing.starts_with("just docs build <command> [arguments]\n"));
    assert!(listing.contains("  just docs build pdf    Build the PDF manual."));
    assert!(!listing.contains("check"));
    assert_eq!(listing, just(&["docs", "help", "build"]));
}

#[test]
fn shell_snapshots_only_expose_public_names() {
    for shell in ["fish", "zsh"] {
        let script = just(&["completions", shell]);
        assert!(script.contains("Build the PDF manual."));
        assert!(!script.contains("offline reading"));
        assert!(!script.contains("_render"));
    }
}

#[test]
fn expanded_lists_full_commands_and_only_short_descriptions() {
    let expanded = just(&["help"]);
    assert_eq!(expanded, just(&["default", "--expanded"]));
    assert_eq!(expanded, just(&["default", "help"]));
    assert!(expanded.starts_with("just <command> [arguments]\n\n  just build "));
    for text in [
        "Development ─",
        "  Docs › Build\n",
        "  Docs › Check\n",
        "Operations ─",
        "  Deploy\n",
        "just docs build pdf",
        "Build the PDF manual.",
        "just docs check chapter <name>",
        "just docs check links",
        "  Deploy › Production\n",
        "  Ops › AWS › Data\n    just ops aws data sync [app] ",
        "just deploy production publish",
        "just completions <fish|zsh>",
    ] {
        assert!(expanded.contains(text), "{text}");
    }
    assert!(!expanded.contains("offline reading"));
    assert!(!expanded.contains("_render"));
    for mode in ["--expanded", "--overview", "--tree"] {
        let listing = Command::new(BIN)
            .current_dir("example")
            .env("NO_COLOR", "1")
            .env("COLUMNS", "112")
            .arg(mode)
            .output()
            .unwrap();
        assert!(listing.status.success());
        assert_eq!(listing.stdout, just(&["default", mode]).as_bytes());
    }
}

#[test]
fn script_options_change_the_default_and_allow_per_call_overrides() {
    let dir = tempfile::tempdir().unwrap();
    for mode in ["--overview", "--tree", "--expanded"] {
        let config = include_str!("../example/Justfile").replacen(
            r#"[script("just-more", "--overview")]"#,
            &format!(r#"[script("just-more", "{mode}")]"#),
            1,
        );
        std::fs::write(dir.path().join("Justfile"), config).unwrap();
        for args in [
            &[][..],
            &["help"],
            &["default", "--expanded"],
            &["docs", "build", "pdf"],
        ] {
            let out = just_at(dir.path()).args(args).output().unwrap();
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
            let expected = if args.is_empty() {
                just(&["default", mode])
            } else {
                just(args)
            };
            assert_eq!(out.stdout, expected.as_bytes());
        }
    }
}
