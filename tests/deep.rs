//! Imported menus with runnable parents and up to six command words.
mod support;
use std::process::Command;
use support::just_at;
use tempfile::tempdir;
use unicode_width::UnicodeWidthStr;

const PROJECT: &str = "tests/fixtures/deep";

fn cloud(args: &[&str]) -> Command {
    let mut cmd = just_at(PROJECT);
    cmd.arg("cloud").args(args);
    cmd
}

fn stdout(cmd: &mut Command) -> String {
    let out = cmd.output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn native_modules_keep_their_path_in_help_and_errors() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    std::fs::write(root.join("Justfile"), "mod api\nmod other\n").unwrap();
    std::fs::write(root.join("api.just"), "mod v2 'v2.just'\n").unwrap();
    let docs = r#"[positional-arguments]
[script("just-more")]
docs *args:
    [Build.pdf]
    recipe = "api::v2::_render"
    help = "Render PDF."
_render:
    @echo rendered
"#;
    std::fs::write(root.join("v2.just"), docs).unwrap();
    std::fs::write(root.join("other.just"), docs.replace("PDF", "book")).unwrap();
    let expanded = stdout(
        Command::new(support::BIN)
            .current_dir(root)
            .arg("--expanded")
            .env("COLUMNS", "112")
            .env("NO_COLOR", "1"),
    );
    assert!(expanded.contains("just api v2 docs build pdf"));
    assert!(expanded.contains("just other docs build pdf"));
    let overview = stdout(
        Command::new(support::BIN)
            .current_dir(root)
            .arg("--overview")
            .env("COLUMNS", "112")
            .env("NO_COLOR", "1"),
    );
    assert!(overview.contains("just api    1 command\n"), "{overview}");
    assert!(overview.contains("just other  1 command\n"), "{overview}");
    let run = |args: &[&str]| {
        let mut cmd = just_at(root);
        cmd.env_remove("JUST_MORE_MODULE")
            .args(["api", "v2", "docs"])
            .args(args);
        cmd
    };
    for args in [&[][..], &["help", "build"], &["help", "build", "pdf"]] {
        assert!(stdout(&mut run(args)).contains("just api v2 docs build pdf"));
    }
    let error = run(&["typo"]).output().unwrap();
    assert_eq!(error.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&error.stderr).contains("just api v2 docs build pdf"));
    assert_eq!(stdout(&mut run(&["build", "pdf"])), "rendered\n");
    std::fs::write(root.join("other.just"), docs).unwrap();
    std::fs::write(
        root.join("v2.just"),
        format!("export JUST_MORE_MODULE := module_path()\n{docs}"),
    )
    .unwrap();
    assert!(stdout(&mut run(&["help", "build", "pdf"])).starts_with("just api v2 docs build pdf"));
}

#[test]
fn overview_counts_nested_commands_and_wraps_in_narrow_terminals() {
    let overview = |width: &str| {
        stdout(
            just_at(PROJECT)
                .args(["default", "--overview"])
                .env("COLUMNS", width),
        )
    };
    assert!(overview("80").contains("just cloud  8 commands"));
    let narrow = overview("18");
    assert!(narrow.lines().all(|line| line.width() <= 18), "{narrow}");
    assert!(
        narrow.contains("  just cloud\n    8 commands\n"),
        "{narrow}"
    );
}

#[test]
fn every_level_limits_help_to_whole_words_in_its_branch() {
    let path = ["deploy", "region", "eu", "blue", "publish", "preview"];
    for depth in 0..=path.len() {
        let args = &path[..depth];
        let text = stdout(cloud(&["help"]).args(args));
        assert!(text.contains("just cloud deploy region eu blue publish preview <name>"));
        assert_eq!(text.contains("just cloud version"), depth == 0);
        assert_eq!(text.contains("Deploy all regions."), depth <= 1);
        assert_eq!(text.contains("region us status"), depth <= 2);
        assert_eq!(text.contains("Deploy to all European regions"), depth == 3);
        assert_eq!(text.contains("Deploy Europe."), depth < 3);
        assert_eq!(text.contains("Preview the named release"), depth == 6);
        assert_eq!(text.contains("Preview a release."), depth < 6);
        assert_eq!(text.contains("region eu blueberry"), depth <= 3);
        assert_eq!(text.contains("blue status"), depth <= 4);
        assert_eq!(text.contains("publish [fast] [dry-run]"), depth <= 5);
    }
    let expanded = stdout(&mut just_at(PROJECT));
    assert!(expanded.contains("just cloud deploy region eu blue publish preview <name>"));
    assert!(expanded.contains("publish [fast] [dry-run]"));
    assert!(!expanded.contains("Preview the named release"));
    let narrow = stdout(just_at(PROJECT).env("COLUMNS", "32"));
    assert!(narrow.lines().all(|line| line.width() <= 32), "{narrow}");
    let tree = stdout(just_at(PROJECT).arg("help"));
    assert!(tree.contains("deploy region eu blue publish preview <name>"));
    assert!(!tree.contains("_echo"));
    assert!(!tree.contains("Preview the named release"));
    let detail = stdout(cloud(&["help"]).args(path));
    assert!(detail.contains("Preview the named release"));
    assert!(detail.lines().all(|line| line.width() <= 80));
}

#[test]
fn longest_match_keeps_user_arguments_intact_and_rejects_bad_arity() {
    let parent = ["deploy", "region", "eu", "blue", "publish"];
    assert_eq!(
        stdout(&mut cloud(&["deploy", "--plan"])),
        "deploy\n--plan\n"
    );
    // Deploy takes no free words, so a word after it is an unknown command.
    let unknown = cloud(&["deploy", "a", "b", "c"]).output().unwrap();
    assert_eq!(unknown.status.code(), Some(2));
    assert!(unknown.stdout.is_empty());
    let error = String::from_utf8(unknown.stderr).unwrap();
    assert_eq!(error.lines().next(), Some("Unknown command \"deploy a\"."));
    assert_eq!(stdout(&mut cloud(&parent[..3])), "eu\n");
    assert_eq!(
        stdout(cloud(&parent).args(["dry-run", "fast"])),
        "publish\ndry-run\nfast\n"
    );
    assert_eq!(
        stdout(cloud(&parent).args(["preview", "two words"])),
        "preview only\ntwo words\n"
    );
    for extra in [&["preview"][..], &["preview", "name", "extra"]] {
        let out = cloud(&parent).args(extra).output().unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
    }
}

#[test]
fn a_parent_passes_its_flags_and_rejects_other_words() {
    assert_eq!(
        stdout(&mut cloud(&["deploy", "--", "--plan"])),
        "deploy\n--plan\n"
    );
    let unknown = cloud(&["deploy", "--plan", "extra"]).output().unwrap();
    assert_eq!(unknown.status.code(), Some(2));
    assert!(unknown.stdout.is_empty());
    let error = String::from_utf8(unknown.stderr).unwrap();
    assert_eq!(
        error.lines().next(),
        Some("Unknown command \"deploy extra\".")
    );
    // A command without commands below it still checks its words as arguments.
    let extra = cloud(&["deploy", "region", "us", "status", "--foo"])
        .output()
        .unwrap();
    assert_eq!(extra.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&extra.stderr).contains("Unexpected argument \"--foo\"."));
}

#[test]
fn shorthand_matches_only_a_complete_argument() {
    assert_eq!(stdout(&mut cloud(&["v12.3"])), "version\nv12.3\n");
    assert_eq!(
        stdout(&mut cloud(&["help", "v12.3"])),
        stdout(&mut cloud(&["help", "version"]))
    );
    for args in [&["v12.3x"][..], &["v12.3", "extra"]] {
        assert_eq!(cloud(args).output().unwrap().status.code(), Some(2));
    }
}

#[test]
fn narrow_terminals_wrap_long_words_and_preserve_paragraphs() {
    let text =
        stdout(cloud(&["help", "deploy", "region", "eu", "blue", "publish"]).env("COLUMNS", "32"));
    assert!(text.lines().all(|line| line.width() <= 32), "{text}");
    assert!(text.contains("tests.\n\n    This operation"));
    let tiny = stdout(cloud(&["help", "version"]).env("COLUMNS", "6"));
    assert!(tiny.lines().all(|line| line.width() <= 6), "{tiny}");
    assert!(tiny.contains("versio\nn."));
}

#[test]
fn terminal_width_without_columns_stacks_descriptions() {
    let dir = tempdir().unwrap();
    std::fs::write(
        dir.path().join("docs"),
        "[Local.build]\nrecipe = 'build'\nhelp = 'Build the manual.'",
    )
    .unwrap();
    // Let the OS report a real terminal size rather than relying on COLUMNS.
    let line = r#"stty rows 24 cols 48 && unset COLUMNS && exec "$CLI" docs"#;
    let mut pty = Command::new("script");
    #[cfg(target_os = "linux")]
    pty.args(["-qec", line, "/dev/null"]);
    #[cfg(not(target_os = "linux"))]
    pty.args(["-q", "/dev/null", "sh", "-c", line]);
    let text = stdout(
        pty.current_dir(dir.path())
            .env("NO_COLOR", "1")
            .env("CLI", support::BIN),
    )
    .replace('\r', "");
    let rule = text
        .lines()
        .find(|line| line.starts_with("Local "))
        .unwrap();
    assert_eq!(rule.width(), 48);
    assert!(text.contains("just docs local build\n    Build the manual."));
}

#[test]
fn color_respects_terminal_capabilities_and_no_color() {
    let mut cmd = cloud(&[]);
    cmd.env_remove("NO_COLOR")
        .env_remove("COLORTERM")
        .env("TERM", "xterm-256color")
        .env("FORCE_COLOR", "1");
    let rich = stdout(&mut cmd);
    assert!(rich.contains("\x1b[1;36mdeploy\x1b[0m"));
    assert!(rich.contains("\x1b[38;5;248mDeploy all regions."));
    assert!(stdout(cmd.env("TERM", "xterm")).contains("\x1b[90m"));
    assert!(!stdout(cmd.env("TERM", "dumb")).contains('\x1b'));
    assert!(!stdout(cmd.env("TERM", "xterm").env("NO_COLOR", "1")).contains('\x1b'));
}
