//! Read a TOML menu from a just script recipe and dispatch the selected command.
//!
//! `just` supplies the menu as a temporary file followed by the user's arguments.
//! Dispatch needs only that file. The top-level overview, tree and completions
//! also consult the Justfile so they can include ordinary recipes and modules.

mod catalog;
mod completion;
mod render;

use catalog::{Branch, Recipes};
use indexmap::IndexMap;
use regex::Regex;
use serde::Deserialize;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, ExitCode};
use std::{env, fs, io};

/// Carry failures from parsing, discovery and process launch to the CLI.
///
/// The caller prints the underlying diagnostic once. Usage errors have their
/// own help output and travel through the success path as an exit code.
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Group commands by heading in the order they appear in the menu.
///
/// A command's name holds the words users type after the menu's name, the
/// words of its groups included. The menu's own command has an empty name.
type Menu = IndexMap<String, IndexMap<String, Entry>>;

/// Join the names of nested groups into one heading, such as `AWS › Data`.
pub const NESTED: &str = " › ";

/// Read a menu and its label from the TOML body of a script recipe.
///
/// Commands outside any group are collected under an empty heading and come
/// first. A group without commands of its own leaves no heading behind. The
/// optional `label` at the top of the menu replaces the recipe's name as the
/// menu's heading in the listing of every command.
fn parse_menu(text: &str) -> Result<(Menu, String)> {
    let mut table: toml::Table = toml::from_str(text)?;
    let label = take_label(&mut table)?.unwrap_or_default();
    let mut menu = Menu::new();
    collect_group(&mut menu, "", "", table)?;
    menu.retain(|_, commands| !commands.is_empty());
    check_parents(&menu)?;
    Ok((menu, label))
}

/// Turn the name of a menu or a group into its heading.
///
/// A lowercase name gets a capital letter. A name that has one already, such
/// as `AWS` or `iOS`, is shown the way it is written.
pub fn title(name: &str) -> String {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) if !name.contains(char::is_uppercase) => {
            first.to_uppercase().chain(chars).collect()
        }
        _ => name.to_owned(),
    }
}

/// Take the heading that a menu or a group sets for itself, which may hold
/// spaces because nobody types it.
fn take_label(table: &mut toml::Table) -> Result<Option<String>> {
    match table.remove("label") {
        Some(toml::Value::String(label)) => Ok(Some(label)),
        Some(_) => Err("Expected a string for label".into()),
        None => Ok(None),
    }
}

/// Tell whether `name` is a command below `parent`. Every other command is
/// below the menu's own, whose name is empty.
fn below(parent: &str, name: &str) -> bool {
    name != parent
        && (parent.is_empty()
            || name
                .strip_prefix(parent)
                .is_some_and(|rest| rest.starts_with(' ')))
}

/// Keep every word after a command unambiguous.
///
/// A command with commands below it takes no free arguments, since a word
/// after it could then be either. It may list fixed words in `flags`, as long
/// as none of them is the next word of a command below it.
fn check_parents(menu: &Menu) -> Result<()> {
    let commands = || menu.values().flatten();
    for (parent, entry) in commands() {
        let mut children = commands()
            .filter(|(name, _)| below(parent, name))
            .map(|(name, _)| {
                name[parent.len()..]
                    .split_whitespace()
                    .next()
                    .unwrap_or_default()
            })
            .peekable();
        if children.peek().is_none() {
            continue;
        }
        let subject = if parent.is_empty() {
            "The menu's own command"
        } else {
            parent
        };
        if !entry.args.is_empty() {
            return Err(format!(
                "{subject} takes arguments and has commands below it, so a word after it could \
                 be either. Give the arguments a command of their own, or list fixed words in flags."
            )
            .into());
        }
        if let Some(flag) = children.find(|word| entry.flags.iter().any(|flag| flag == word)) {
            return Err(format!(
                "{subject} has the flag {flag:?}, which is also a command below it."
            )
            .into());
        }
    }
    Ok(())
}

/// Sort the tables of one level into commands and nested groups.
///
/// Each table name is one word of the command, typed in lowercase:
/// `[build.pdf]` is `build pdf` under the heading `Build`, and
/// `[AWS.console]` is `aws console` under `AWS`. A table that holds other
/// tables is a group, and its `label` replaces its name in the heading. The fields beside those tables, or at the
/// top of the menu, describe the command that the group or the menu runs
/// under its own name. Every other table is a command, so a missing or
/// misspelled field is reported for it. Reserving the heading first keeps a
/// group ahead of its nested groups.
fn collect_group(menu: &mut Menu, heading: &str, path: &str, table: toml::Table) -> Result<()> {
    menu.entry(heading.to_owned()).or_default();
    let mut fields = toml::Table::new();
    let mut groups = Vec::new();
    for (name, value) in table {
        match value {
            toml::Value::Table(child) => groups.push((name, child)),
            value => drop(fields.insert(name, value)),
        }
    }
    if !fields.is_empty() {
        menu[heading].insert(path.to_owned(), command(path, fields)?);
    }
    for (name, mut child) in groups {
        if name.is_empty() {
            return Err(
                "A table needs a name. Put the fields of the menu's own command at the top \
                 of the menu, above the first table."
                    .into(),
            );
        }
        if name.contains(char::is_whitespace) {
            let words: Vec<_> = name.split_whitespace().collect();
            return Err(format!(
                "{name:?} holds a space. Give each word its own table, as in [{}]. For a \
                 heading with spaces, name the group with one word and set its label.",
                words.join(".")
            )
            .into());
        }
        let words = format!("{path} {}", name.to_lowercase());
        if child.values().any(toml::Value::is_table) {
            // The label replaces the name in the heading, not in the command.
            let name = take_label(&mut child)?.unwrap_or_else(|| title(&name));
            let nested = if heading.is_empty() {
                name
            } else {
                format!("{heading}{NESTED}{name}")
            };
            collect_group(menu, &nested, words.trim_start(), child)?;
        } else {
            let words = words.trim_start();
            menu[heading].insert(words.to_owned(), command(words, child)?);
        }
    }
    Ok(())
}

/// Read the fields of one command and name it in the report of a missing or
/// misspelled field.
fn command(path: &str, fields: toml::Table) -> Result<Entry> {
    toml::Value::Table(fields)
        .try_into()
        .map_err(|err: toml::de::Error| {
            let subject = if path.is_empty() {
                "the menu's own command"
            } else {
                path
            };
            format!("{subject}: {}", err.message()).into()
        })
}

/// Reject a menu in the default recipe, which held the headings before
/// recipes named their own group.
const DEFAULT_MENU: &str = "The default recipe no longer holds a menu. Leave its body empty and put \
     [group(\"Name\")] above each recipe that belongs under a heading.";

/// Ask for help with the first word after a menu's name.
///
/// Every later word belongs to the command, so a recipe receives its own
/// `help`, `-h` and `--help` untouched. Completion offers the command paths
/// after this word.
const HELP: &str = "help";

/// Describe a command under its public menu name.
///
/// The enclosing map supplies the name users type. The `recipe` string can
/// point to a private helper and supply fixed arguments. Only the arguments
/// users provide count toward the limits described by `args` and `flags`.
#[derive(Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Entry {
    recipe: String,
    help: String,
    #[serde(default)]
    long_help: String,
    #[serde(default)]
    args: String,
    #[serde(default)]
    flags: Vec<String>,
    #[serde(default)]
    shorthand: String,
    /// The heading of a menu in the listing of every command, taken from the
    /// `label` at the top of that menu and never from a command's table.
    #[serde(skip)]
    label: String,
}

impl Entry {
    /// Choose the text for a listing or a specific help request.
    ///
    /// A runnable parent can show its full explanation alongside short summaries
    /// of its children. Blank detailed text falls back to the short description.
    fn description(&self, detailed: bool) -> &str {
        let detail = self.long_help.trim();
        if detailed && !detail.is_empty() {
            detail
        } else {
            self.help.trim()
        }
    }

    /// Format the part of the invocation that follows the command name.
    ///
    /// Each suggested flag appears as an optional word before the positional
    /// syntax. A command with neither leaves no trailing space in its label.
    fn usage(&self) -> String {
        self.flags
            .iter()
            .map(|f| format!("[{f}]"))
            .chain(std::iter::once(self.args.clone()))
            .collect::<Vec<_>>()
            .join(" ")
            .trim_end()
            .to_owned()
    }

    /// Reject argument counts that could leave a recipe short or start another.
    ///
    /// Slots beginning with `<` are required. Each flag adds one optional slot
    /// and an ellipsis removes the upper bound. The target recipe validates
    /// the actual values. A word that starts with `-` counts like any other.
    fn argument_error(&self, args: &[String]) -> Option<String> {
        let slots = self.args.split_whitespace();
        let mut required = slots.clone().filter(|s| s.starts_with('<'));
        if let Some(missing) = required.nth(args.len()) {
            return Some(format!("Missing required argument {missing}."));
        }
        if self.args.contains("...") {
            return None;
        }
        args.get(slots.count() + self.flags.len())
            .map(|extra| format!("Unexpected argument {extra:?}."))
    }
}

/// Narrow grouped help to a command path with descendants.
///
/// Match whole words across all groups and keep the parent if it is runnable.
/// An empty path or one without descendants leaves the menu intact and returns
/// `false` so the caller can still look up a leaf or group.
fn filter_branch(menu: &mut Menu, path: &[String]) -> bool {
    let matches = |name: &str| name.split_whitespace().take(path.len()).eq(path);
    if path.is_empty()
        || !menu
            .values()
            .flatten()
            .any(|(name, _)| matches(name) && name.split_whitespace().count() > path.len())
    {
        return false;
    }
    menu.retain(|_, entries| {
        entries.retain(|name, _| matches(name));
        !entries.is_empty()
    });
    true
}

/// Find the command a menu runs under its own name, declared by the fields
/// at the top of the menu.
///
/// It runs when no longer command matches, so the menu's argument checks also
/// cover a recipe that has no subcommands at all.
fn root(menu: &Menu) -> Option<&Entry> {
    menu.values().find_map(|group| group.get(""))
}

/// Pair a matched menu entry with the user arguments to forward to its recipe.
///
/// The name comes from the menu even for a shorthand match. In that case the
/// matching word itself is a recipe argument and stays in `rest`.
struct Selection<'a> {
    name: &'a str,
    entry: &'a Entry,
    rest: &'a [String],
}

/// Find the longest command at the start of the invocation.
///
/// A literal path takes precedence over a single argument matching a shorthand
/// in full. An invalid pattern fails lookup when examined. Argument counts are
/// checked later so help works even when required values are missing.
fn match_command<'a>(menu: &'a Menu, args: &'a [String]) -> Result<Option<Selection<'a>>> {
    let mut matched = None;
    let mut length = 0;
    for (name, entry) in menu.values().flatten() {
        let words = name.split_whitespace();
        let size = words.clone().count();
        if size > length && words.eq(args.iter().take(size)) {
            matched = Some((name.as_str(), entry));
            length = size;
        } else if matched.is_none()
            && !entry.shorthand.is_empty()
            && args.len() == 1
            && Regex::new(&format!(r"\A(?:{})\z", entry.shorthand))?.is_match(&args[0])
        {
            matched = Some((name.as_str(), entry));
        }
    }
    Ok(matched.map(|(name, entry)| Selection {
        name,
        entry,
        rest: &args[length..],
    }))
}

/// Run the best match or show the most specific usage available.
///
/// The menu's own command runs when no other command starts the words. A
/// command with commands below it takes only its flags, every other command
/// the arguments it declares. Only the configured recipe undergoes shell-style splitting. User arguments
/// retain their original boundaries.
fn dispatch(name: &str, mut menu: Menu, args: &[String]) -> Result<ExitCode> {
    // A group lists its commands, as the menu does for its own name, unless
    // it runs a command itself.
    let runs = |(command, _): (&String, _)| command.split_whitespace().eq(args.iter());
    if !menu.values().flatten().any(runs) && filter_branch(&mut menu, args) {
        render::help(&help_name(name, &menu), &menu, None, &args.join(" "));
        return Ok(ExitCode::SUCCESS);
    }
    let fallback = root(&menu).map(|entry| Selection {
        name: "",
        entry,
        rest: args,
    });
    let Some(selected) = match_command(&menu, args)?.or(fallback) else {
        let error = format!("Unknown command \"{}\".", args.join(" "));
        render::help(&help_name(name, &menu), &menu, Some(&error), "");
        return Ok(ExitCode::from(2));
    };
    // A leading `--` marks the rest as recipe arguments, whatever they spell.
    let rest = match selected.rest {
        [first, rest @ ..] if first == "--" => rest,
        rest => rest,
    };
    // After a command with commands below it, a word is one of its flags or
    // a mistyped command, so list the alternatives.
    let parent = menu
        .values()
        .flatten()
        .any(|(other, _)| below(selected.name, other));
    if parent
        && let Some(word) = rest
            .iter()
            .find(|word| !selected.entry.flags.contains(word))
    {
        let topic = format!("{} {word}", selected.name);
        let error = format!("Unknown command {:?}.", topic.trim_start());
        render::help(&help_name(name, &menu), &menu, Some(&error), "");
        return Ok(ExitCode::from(2));
    }
    if let Some(error) = selected.entry.argument_error(rest) {
        let name = help_name(name, &menu);
        render::command_help(&name, selected.name, selected.entry, Some(&error));
        return Ok(ExitCode::from(2));
    }
    let target = shlex::split(&selected.entry.recipe).ok_or("Invalid recipe quoting")?;
    Err(Command::new("just")
        .arg("--")
        .args(target)
        .args(rest)
        .exec()
        .into())
}

/// Show the menu or the most specific help available for a topic.
///
/// A menu that only runs its own command has nothing to list and shows that
/// command instead.
/// Branches take priority over individual commands so a runnable parent can
/// list its children. Group names are a case-insensitive fallback. An unknown
/// topic prints the full menu with a diagnostic and sets exit status 2.
fn show_help(name: &str, mut menu: Menu, path: &[String]) -> Result<ExitCode> {
    let topic = path.join(" ");
    if path.is_empty()
        && menu.values().flatten().count() == 1
        && let Some(entry) = root(&menu)
    {
        render::command_help(name, "", entry, None);
    } else if path.is_empty() || filter_branch(&mut menu, path) {
        render::help(name, &menu, None, &topic);
    } else if let Some(selected) = match_command(&menu, path)? {
        render::command_help(name, selected.name, selected.entry, None);
    } else {
        // A nested group answers to its own name and to its whole path.
        let key = topic.to_lowercase();
        let named = |heading: &str| {
            let heading = heading.to_lowercase();
            heading.split(NESTED).any(|group| group == key) || heading.replace(NESTED, " ") == key
        };
        if key.is_empty() || !menu.keys().any(|h| named(h)) {
            let error = format!("Unknown command or group \"{topic}\".");
            render::help(name, &menu, Some(&error), "");
            return Ok(ExitCode::from(2));
        }
        menu.retain(|h, _| named(h));
        render::help(name, &menu, None, "");
    }
    Ok(ExitCode::SUCCESS)
}

/// Answer `just help <path>` from the project root.
///
/// Follow the path through modules to a menu and let that menu answer for
/// the remaining words, as `just <menu> help` does. Anything else is a
/// recipe or a group of the listing the path stopped in.
fn project_help(mut catalog: catalog::Catalog, path: &[String]) -> Result<ExitCode> {
    for (depth, word) in path.iter().enumerate() {
        match catalog.branches.shift_remove(word) {
            Some(Branch::Module(module)) if depth + 1 < path.len() => catalog = module,
            Some(Branch::Menu(menu) | Branch::Command(menu)) => {
                return show_help(&path[..=depth].join(" "), menu, &path[depth + 1..]);
            }
            _ if depth == 0 => break,
            _ => return show_help(&path[..depth].join(" "), catalog.overview, &path[depth..]),
        }
    }
    show_help("default", catalog.overview, path)
}

/// Resolve the command prefix only for help and diagnostics. An explicit
/// module_path() export disambiguates modules with identical menu bodies.
fn help_name(name: &str, menu: &Menu) -> String {
    let path = env::var("JUST_MORE_MODULE")
        .map(|path| path.replace("::", " "))
        .ok()
        .or_else(|| Recipes::dump().ok()?.menu_path(name, menu))
        .unwrap_or_default();
    format!("{path} {name}").trim_start().to_owned()
}

/// Select the listing for the default recipe or a standalone project query.
#[derive(Default)]
enum View {
    #[default]
    Expanded,
    Overview,
    Tree,
}

impl View {
    fn parse(arg: &str) -> Option<Self> {
        match arg {
            "--expanded" => Some(Self::Expanded),
            "--overview" => Some(Self::Overview),
            "--tree" => Some(Self::Tree),
            _ => None,
        }
    }

    fn show(self, catalog: &catalog::Catalog) -> ExitCode {
        match self {
            Self::Expanded => render::expanded(catalog),
            Self::Overview => render::overview(catalog),
            Self::Tree => render::tree(catalog),
        }
        ExitCode::SUCCESS
    }
}

/// Handle standalone options or interpret the script file supplied by `just`.
///
/// The script's filename identifies the menu. The `default` menu also exposes
/// project-wide views. A successful dispatch replaces this process with `just`
/// so the calling shell observes the recipe's exit status and signals directly.
fn run() -> Result<ExitCode> {
    let mut argv = env::args().skip(1);
    let usage = [HELP, "-h", "--help"];
    let Some(path) = argv.next().filter(|arg| !usage.contains(&arg.as_str())) else {
        println!("just-more <recipe-file> [command] [arguments...]");
        println!("just-more --expanded | --overview | --tree");
        println!("just-more --completions <fish|zsh>");
        println!("Use [script(\"just-more\")] on a just recipe containing a TOML menu.");
        return Ok(ExitCode::SUCCESS);
    };
    if path == "--version" || path == "-V" {
        println!("just-more {}", env!("CARGO_PKG_VERSION"));
        return Ok(ExitCode::SUCCESS);
    }
    // Just inserts interpreter options before the temporary recipe file.
    let mut view = View::default();
    let path = if let Some(selected) = View::parse(&path) {
        let Some(file) = argv.next() else {
            return Ok(selected.show(&Recipes::dump()?.catalog()?));
        };
        view = selected;
        file
    } else {
        path
    };
    let mut args: Vec<_> = argv.collect();
    if path == "--fish-data" && args.is_empty() {
        let recipes = serde_json::from_reader(io::stdin().lock())?;
        completion::fish_data(&recipes)?;
        return Ok(ExitCode::SUCCESS);
    }
    if path == "--completions" {
        return completion::dispatch(&args);
    }
    let name = Path::new(&path)
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("Missing recipe name")?;
    let text = fs::read_to_string(&path)?;
    if name == "default" && !text.trim().is_empty() {
        return Err(DEFAULT_MENU.into());
    }
    let (menu, _) = parse_menu(&text)?;
    let first = args.first().map(String::as_str);
    if name == "default" && first == Some("--completions") {
        return completion::dispatch(&args[1..]);
    }
    if name == "default"
        && let [arg] = args.as_slice()
        && let Some(selected) = View::parse(arg)
    {
        view = selected;
        args.clear();
    }
    let asks_help = args.first().is_some_and(|arg| arg == HELP);
    let runs_bare = name != "default" && root(&menu).is_some();
    if asks_help || (args.is_empty() && !runs_bare) {
        let topic = args.get(1..).unwrap_or_default();
        if name == "default" {
            let catalog = Recipes::dump()?.catalog()?;
            return match topic {
                [] if asks_help => Ok(View::Expanded.show(&catalog)),
                [] => Ok(view.show(&catalog)),
                _ => project_help(catalog, topic),
            };
        }
        return show_help(&help_name(name, &menu), menu, topic);
    }
    dispatch(name, menu, &args)
}

/// Report operational failures on standard error and exit with status 1.
///
/// Preserve explicit exit codes from the CLI, including status 2 for usage
/// errors whose diagnostics already include the relevant help.
fn main() -> ExitCode {
    run().unwrap_or_else(|err| {
        eprintln!("{err}");
        ExitCode::FAILURE
    })
}
