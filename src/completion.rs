//! Generate shell completions from the same public catalog as help.
//!
//! Project snapshots embed the choices in a shell script. The installed Fish
//! hook instead feeds changed Justfile dumps to the reader and caches its rows.
//! Both paths use the words before the cursor to look up the next choices.

use crate::catalog::{Branch, Catalog, Recipes};
use crate::{Entry, HELP, Menu, Result};
use indexmap::IndexMap;
use std::fmt::Write;
use std::path::PathBuf;
use std::process::ExitCode;
use std::{env, fs};

/// Associate each suggested word with its short description.
///
/// Insertion order keeps suggestions in menu order even when several commands
/// share a word.
type Choices = IndexMap<String, String>;

/// Map complete command prefixes, excluding `just`, to the next choices.
///
/// The empty prefix starts a command. An empty set of choices marks a known
/// endpoint, while a missing prefix lets native completion take over.
type Index = IndexMap<String, Choices>;

/// Fit a description on one line of at most 80 characters.
///
/// Collapse whitespace so tabs and line breaks cannot split a Fish record.
/// When the text runs long, reserve room for an ellipsis after the last
/// whole word that fits.
fn shorten(text: &str) -> String {
    let words: Vec<_> = text.split_whitespace().collect();
    let text = words.join(" ");
    if text.chars().count() <= 80 {
        return text;
    }
    let mut line = String::new();
    for word in words {
        if line.chars().count() + word.chars().count() + usize::from(!line.is_empty()) >= 80 {
            break;
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line += word;
    }
    line.push('…');
    line
}

/// Add each word of a command and return the full path for argument completion.
///
/// Intermediate words get a generic hint until a runnable command supplies
/// its own description. This works whichever command appears first.
fn add_command(index: &mut Index, menu: &str, name: &str, entry: &Entry) -> String {
    let mut prefix = menu.to_owned();
    let mut words = name.split_whitespace().peekable();
    while let Some(word) = words.next() {
        let choices = index.entry(prefix.clone()).or_default();
        if words.peek().is_some() {
            choices
                .entry(word.into())
                .or_insert_with(|| format!("Show {word} commands"));
        } else {
            choices.insert(word.into(), shorten(&entry.help));
        }
        prefix += " ";
        prefix += word;
    }
    prefix
}

/// Suggest literal flags and alternatives from the first argument slot.
///
/// Offer remaining flags after one flag and stop after two when no positional
/// arguments are declared. A sole choice slot such as `<fish|zsh>` also ends
/// completion after its value. Leave free-form continuations to the shell.
fn add_arguments(index: &mut Index, prefix: String, name: &str, entry: &Entry) {
    if entry.args.is_empty() {
        index.entry(prefix.clone()).or_default();
    }
    for flag in &entry.flags {
        let desc = format!("Option for {name}");
        index
            .entry(prefix.clone())
            .or_default()
            .insert(flag.clone(), desc.clone());
        let used = format!("{prefix} {flag}");
        if entry.args.is_empty() {
            index.entry(used.clone()).or_default();
        }
        for other in entry.flags.iter().filter(|s| *s != flag) {
            index
                .entry(used.clone())
                .or_default()
                .insert(other.clone(), desc.clone());
            if entry.args.is_empty() {
                index.entry(format!("{used} {other}")).or_default();
            }
        }
    }
    let first = entry
        .args
        .split(' ')
        .next()
        .unwrap_or("")
        .trim_matches(['[', ']', '<', '>']);
    if first.contains('|') {
        for value in first.split('|') {
            index
                .entry(prefix.clone())
                .or_default()
                .insert(value.into(), format!("Value for {name}"));
            if entry.args.split_whitespace().count() == 1 {
                index.entry(format!("{prefix} {value}")).or_default();
            }
        }
    }
}

/// Build the lookup table shared by snapshots and the installed Fish reader.
///
/// Starting at the empty prefix makes top-level names available immediately
/// after `just`.
fn suggestions(catalog: &Catalog) -> Index {
    let mut index = Index::new();
    // A help recipe that takes a command answers for every menu in the project.
    let helpers: Vec<_> = catalog
        .overview
        .values()
        .flatten()
        .filter(|(name, entry)| {
            matches!(catalog.branches.get(*name), Some(Branch::Help)) && !entry.args.is_empty()
        })
        .map(|(name, _)| name.clone())
        .collect();
    add_catalog(&mut index, "", catalog, &helpers);
    index
}

/// Index the public names under a project or module path.
///
/// Modules extend the path recursively and menus supply their own commands.
/// The completion helper offers shell names. Ordinary recipes leave further
/// argument completion to `just`. After a project help recipe, the same
/// path leads to the menus and nothing else.
fn add_catalog(index: &mut Index, parent: &str, catalog: &Catalog, helpers: &[String]) {
    for (name, entry) in catalog.overview.values().flatten() {
        if let Some(Branch::Module(_) | Branch::Menu(_) | Branch::Command(_)) =
            catalog.branches.get(name)
        {
            for helper in helpers {
                index
                    .entry(format!("{helper} {parent}").trim_end().to_owned())
                    .or_default()
                    .insert(name.clone(), shorten(&entry.help));
            }
        }
        index
            .entry(parent.to_owned())
            .or_default()
            .insert(name.clone(), shorten(&entry.help));
        let path = if parent.is_empty() {
            name.clone()
        } else {
            format!("{parent} {name}")
        };
        match catalog.branches.get(name) {
            Some(Branch::Module(child)) => add_catalog(index, &path, child, helpers),
            Some(Branch::Menu(menu) | Branch::Command(menu)) => {
                add_menu(index, &path, menu, helpers);
            }
            Some(Branch::Completions) => {
                index.insert(
                    path,
                    Choices::from([
                        ("fish".into(), "Fish completion script".into()),
                        ("zsh".into(), "Zsh completion script".into()),
                    ]),
                );
            }
            _ => {}
        }
    }
}

/// Index runnable command paths and the topics accepted after each way to ask for help.
///
/// Group headings are valid only in help paths. Help follows commands down
/// to their leaves without suggesting the arguments used to run them.
fn add_menu(index: &mut Index, menu: &str, entries: &Menu, helpers: &[String]) {
    index
        .entry(menu.to_owned())
        .or_default()
        .insert(HELP.into(), "Show help for a command or group".into());
    let help_paths: Vec<_> = std::iter::once(format!("{menu} {HELP}"))
        .chain(helpers.iter().map(|helper| format!("{helper} {menu}")))
        .collect();
    for (group, commands) in entries {
        for path in &help_paths {
            index
                .entry(path.clone())
                .or_default()
                .entry(group.to_lowercase())
                .or_insert_with(|| format!("Show {group}"));
        }
        for (name, cmd) in commands {
            let prefix = add_command(index, menu, name, cmd);
            // The menu's own command has no name, so describe its options by the menu.
            let label = if name.is_empty() { menu } else { name };
            add_arguments(index, prefix, label, cmd);
            for path in &help_paths {
                let leaf = add_command(index, path, name, cmd);
                index.entry(leaf).or_default();
            }
        }
    }
}

/// Write tab-separated prefix, word and description rows for the Fish hook.
///
/// A prefix followed by a lone tab marks a known endpoint. Projects without
/// menus produce no rows, allowing native completion everywhere. Buffer the
/// result so discovery errors cannot leave Fish with a partial index.
pub fn fish_data(recipes: &Recipes) -> Result<()> {
    if !recipes.has_menu() {
        return Ok(());
    }
    let mut out = String::new();
    for (prefix, choices) in suggestions(&recipes.catalog(None)?) {
        if choices.is_empty() {
            writeln!(out, "{prefix}\t")?;
        }
        for (word, desc) in choices {
            writeln!(out, "{prefix}\t{word}\t{desc}")?;
        }
    }
    print!("{out}");
    Ok(())
}

/// Encode a literal word for a generated Fish script.
///
/// Fish recognizes escapes for backslashes and single quotes even inside
/// single quotes, so both need escaping in paths and descriptions.
fn fish_quote(s: &str) -> String {
    format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"))
}

/// Encode a literal word for a generated Zsh script.
///
/// Leave simple words readable and quote empty strings and shell syntax.
/// An embedded apostrophe needs a separate double-quoted fragment.
fn zsh_quote(s: &str) -> String {
    if !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "@%_+=:,./-".contains(c))
    {
        s.to_owned()
    } else {
        format!("'{}'", s.replace('\'', "'\"'\"'"))
    }
}

/// Embed the current project's completion index in a Fish or Zsh script.
///
/// The template checks the nearest Justfile directory against the directory
/// captured here. Known endpoints return immediately to suppress unrelated
/// suggestions. Regenerate the script to pick up menu changes.
fn snapshot(root: Option<Menu>, fish: bool) -> Result<String> {
    let quote = if fish { fish_quote } else { zsh_quote };
    let template = if fish {
        include_str!("snapshot.fish")
    } else {
        include_str!("snapshot.zsh")
    };
    let separator = if fish { "\t" } else { ":" };
    let mut cases = Vec::new();
    for (prefix, choices) in suggestions(&Recipes::dump()?.catalog(root)?) {
        let key = quote(&prefix);
        let rows = choices
            .iter()
            .map(|(k, v)| quote(&format!("{k}{separator}{v}")))
            .collect::<Vec<_>>()
            .join(" ");
        cases.push(match (fish, choices.is_empty()) {
            (true,true) => format!("            case {key}\n                return 0"),
            (true,false) => format!("            case {key}\n                printf '%s\\n' {rows}\n                return"),
            (false,true) => format!("            {key}) return 0 ;;"),
            (false,false) => format!("            {key}) candidates=({rows}) ;;"),
        });
    }
    Ok(template
        .replacen("@ROOT@", &quote(&env::current_dir()?.to_string_lossy()), 1)
        .replace("@CASES@", &cases.join("\n")))
}

/// Install or remove the Fish hook and its standalone reader in user data.
///
/// Copying the executable lets Fish keep reading menus after the checkout
/// moves. Before changing either file, reject symlinks, unmarked scripts and
/// readers that differ from this executable. Uninstall with the original
/// binary before upgrading.
fn install(remove: bool) -> Result<()> {
    const MARKER: &str = "# Managed by just-more for Fish completion.\n";
    let data = env::var_os("XDG_DATA_HOME")
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|dir| dir.join(".local/share")))
        .ok_or("Missing data directory")?;
    let target = data.join("fish/vendor_completions.d/just.fish");
    let reader = data.join("just-more/just-more");
    let binary = env::current_exe()?;
    let command = format!("{} --fish-data", fish_quote(&reader.to_string_lossy()));
    let body = format!(
        "{MARKER}{}",
        include_str!("autoload.fish").replace("@READ_MENU@", &command)
    );
    for path in [&target, &reader] {
        if path.is_symlink()
            || (path.try_exists()?
                && (!path.is_file()
                    || if path == &target {
                        !fs::read(path)?.starts_with(MARKER.as_bytes())
                    } else {
                        fs::read(path)? != fs::read(&binary)?
                    }))
        {
            return Err(format!("Leaving existing file untouched: {}", path.display()).into());
        }
    }
    if remove {
        for path in [&target, &reader] {
            if path.try_exists()? {
                fs::remove_file(path)?;
            }
        }
        println!("Removed {}", target.display());
    } else {
        fs::create_dir_all(reader.parent().unwrap())?;
        fs::create_dir_all(target.parent().unwrap())?;
        if !reader.try_exists()? {
            fs::copy(binary, reader)?;
        }
        fs::write(&target, body)?;
        println!("Installed {}", target.display());
    }
    println!("Open a new Fish session to apply the change.");
    Ok(())
}

/// Print a project snapshot or manage the user-wide Fish installation.
///
/// Only explicit Fish install and uninstall requests change files. Invalid
/// combinations print usage on standard error and return status 2.
pub fn dispatch(root: Option<Menu>, args: &[String]) -> Result<ExitCode> {
    match args {
        [shell, action]
            if shell == "fish" && matches!(action.as_str(), "--install" | "--uninstall") =>
        {
            install(action == "--uninstall")?
        }
        [shell] if matches!(shell.as_str(), "fish" | "zsh") => {
            print!("{}", snapshot(root, shell == "fish")?)
        }
        _ => {
            eprintln!(
                "Usage: just completions fish [--install|--uninstall] or just completions zsh"
            );
            return Ok(ExitCode::from(2));
        }
    }
    Ok(ExitCode::SUCCESS)
}
