//! Render the overview, grouped help and command tree for the terminal.
//!
//! Help measures plain text in terminal cells before applying color. The tree
//! builds its hierarchy first so each branch can draw the right guide lines.

use crate::catalog::{Branch, Catalog};
use crate::{Entry, Menu};
use std::env;
use std::fmt::Write;
use std::io::{self, IsTerminal};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// Capture layout and color choices for one rendering pass.
///
/// The destination stream determines whether it is appropriate to emit ANSI
/// escapes. Separate shades distinguish descriptions from tree guides.
struct Console {
    width: usize,
    color: bool,
    grey: &'static str,
    guide: &'static str,
}

impl Console {
    /// Detect the output stream's capabilities and choose a wrapping width.
    ///
    /// A valid `COLUMNS` overrides the detected width, with 80 columns as the
    /// final fallback. `NO_COLOR` and a dumb terminal override `FORCE_COLOR`.
    fn new(stderr: bool) -> Self {
        let term = env::var("TERM").unwrap_or_default();
        let tty = if stderr {
            io::stderr().is_terminal()
        } else {
            io::stdout().is_terminal()
        };
        let rich = term.contains("256color") || env::var_os("COLORTERM").is_some();
        let width = env::var("COLUMNS")
            .ok()
            .and_then(|n| n.parse().ok())
            .or_else(|| terminal_size::terminal_size().map(|(w, _)| w.0 as usize))
            .unwrap_or(80);
        Self {
            width,
            color: env::var_os("NO_COLOR").is_none()
                && term != "dumb"
                && (tty || env::var_os("FORCE_COLOR").is_some()),
            grey: if rich { "38;5;248" } else { "90" },
            guide: if rich { "38;5;242" } else { "90" },
        }
    }

    /// Apply a style to one span without affecting adjacent text.
    ///
    /// Empty spans and plain output omit both the style and its reset code.
    fn paint(&self, style: &str, text: &str) -> String {
        if self.color && !text.is_empty() {
            format!("\x1b[{style}m{text}\x1b[0m")
        } else {
            text.to_owned()
        }
    }

    /// Distinguish the words users type from the usage hints that follow.
    ///
    /// Help rows and tree nodes share this label. Callers supply any menu
    /// prefix appropriate to the current level.
    fn label(&self, name: &str, entry: &Entry) -> String {
        self.paint("1;36", name) + &self.paint("1;33", &usage(name, entry))
    }

    /// Wrap a header while preserving styles across line breaks.
    ///
    /// Wrap the combined plain text so escape sequences consume no columns.
    /// Each line must remain a contiguous slice of that text to recover the
    /// original styles by byte offset.
    fn header(&self, out: &mut String, spans: &[(&str, &str)]) {
        let text = spans.iter().map(|(_, s)| *s).collect::<String>();
        let mut offset = 0;
        for line in wrap(&text, self.width) {
            offset += text[offset..].find(&line).unwrap();
            let end = offset + line.len();
            let mut start: usize = 0;
            for (style, part) in spans {
                let left = start.max(offset);
                start += part.len();
                let right = start.min(end);
                if left < right {
                    *out += &self.paint(style, &text[left..right]);
                }
            }
            out.push('\n');
            offset = end;
        }
    }

    /// Keep a usage error and its accompanying help together on stderr.
    fn print_help(&self, text: &str, error: Option<&str>) {
        if let Some(message) = error {
            let mut diagnostic = String::new();
            self.header(&mut diagnostic, &[("1;31", message)]);
            eprint!("{diagnostic}\n{text}");
        } else {
            print!("{text}");
        }
    }
}

/// Fit help text to terminal cells while preserving explicit paragraph breaks.
///
/// Move whole words to the next line when possible. Split oversized words
/// at character boundaries, keeping each character intact even if it occupies
/// more cells than the available width.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for word in paragraph.split_inclusive(' ') {
            if !line.is_empty() && line.width() + word.trim_end().width() > width {
                lines.push(line.trim_end().to_owned());
                line.clear();
            }
            for ch in word.chars() {
                if ch != ' ' && !line.is_empty() && line.width() + ch.width().unwrap_or(0) > width {
                    lines.push(std::mem::take(&mut line));
                }
                line.push(ch);
            }
        }
        lines.push(line.trim_end().to_owned());
    }
    lines
}

/// Separate the usage hints from the command name they follow.
///
/// A menu's own command has no name. Its usage follows the menu prefix, which
/// already ends in a space.
fn usage(name: &str, entry: &Entry) -> String {
    let usage = entry.usage();
    if name.is_empty() || usage.is_empty() {
        usage
    } else {
        format!(" {usage}")
    }
}

/// Spell the invocation that opens a menu.
///
/// Bare `just` opens the default menu. Named menus include the recipe name
/// so users can copy a command directly from help.
fn prefix(name: &str) -> String {
    if name == "default" {
        "just".to_owned()
    } else {
        format!("just {name}")
    }
}

/// Print the invocation and detailed description for one command.
///
/// The invocation can use the full terminal width. Limit prose to 80 columns
/// to keep longer explanations readable on wide terminals.
pub fn command_help(menu: &str, name: &str, entry: &Entry, error: Option<&str>) {
    let c = Console::new(error.is_some());
    let mut out = String::new();
    let base = format!("{} ", prefix(menu));
    let usage = usage(name, entry);
    c.header(
        &mut out,
        &[(c.grey, &base), ("1;36", name), ("1;33", &usage)],
    );
    out.push('\n');
    for line in wrap(entry.description(true), c.width.min(80)) {
        writeln!(out, "{}", c.paint(c.grey, &line)).unwrap();
    }
    c.print_help(&out, error);
}

/// The count is display text, separate from the arguments a user can type.
struct Row<'a> {
    name: &'a str,
    entry: &'a Entry,
    width: usize,
    count: String,
}

impl<'a> Row<'a> {
    fn new((name, entry): (&'a String, &'a Entry)) -> Self {
        Self {
            name,
            entry,
            width: name.width() + usage(name, entry).width(),
            count: String::new(),
        }
    }
}

/// Keep the invocation prefix separate so help can color it and measure
/// all command labels together, even across nested modules.
struct Section<'a> {
    title: String,
    group: &'a str,
    base: String,
    commands: Vec<Row<'a>>,
}

/// Expand public menus in catalog order. Keep the module path in each
/// invocation so commands can be copied directly from the listing.
fn expand<'a>(catalog: &'a Catalog, path: &str, sections: &mut Vec<Section<'a>>) {
    for (heading, entries) in &catalog.overview {
        let start = sections.len();
        let mut plain = Section {
            title: format!("{path}{heading}").trim_end().to_owned(),
            group: "",
            base: format!("  just {path}"),
            commands: Vec::new(),
        };
        for (name, entry) in entries {
            let full = format!("{path}{name}");
            match catalog.branches.get(name) {
                Some(Branch::Module(module)) => expand(module, &format!("{full} "), sections),
                Some(Branch::Menu(menu)) if !menu.is_empty() => {
                    let mut chars = full.chars();
                    let title = chars.next().unwrap_or_default().to_uppercase().to_string()
                        + chars.as_str();
                    for (i, (group, commands)) in menu.iter().enumerate() {
                        sections.push(Section {
                            title: if i == 0 { title.clone() } else { String::new() },
                            group,
                            // Commands without a group line up under the menu title.
                            base: if group.is_empty() {
                                format!("  just {full} ")
                            } else {
                                format!("    just {full} ")
                            },
                            commands: commands.iter().map(Row::new).collect(),
                        });
                    }
                }
                _ => plain.commands.push(Row::new((name, entry))),
            }
        }
        // Ordinary recipes stay ahead of a menu the default menu lists without a group.
        if !plain.commands.is_empty() {
            let index = if heading.is_empty() {
                start
            } else {
                sections.len()
            };
            sections.insert(index, plain);
        }
    }
}

/// Show every public command with its short description.
pub fn expanded(catalog: &Catalog) {
    let mut sections = Vec::new();
    expand(catalog, "", &mut sections);
    listing("default", &sections, None, "");
}

fn sections<'a>(name: &str, menu: &'a Menu) -> Vec<Section<'a>> {
    menu.iter()
        .map(|(heading, entries)| Section {
            title: heading.clone(),
            group: "",
            base: format!("  {} ", prefix(name)),
            commands: entries.iter().map(Row::new).collect(),
        })
        .collect()
}

/// Align counts across menu and module rows without widening the gap for
/// long ordinary recipes. The shared prefix has the same width on every row.
pub fn overview(catalog: &Catalog) {
    let mut sections = sections("default", &catalog.overview);
    let mut counts = Vec::new();
    let mut column = 0;
    for row in sections.iter_mut().flat_map(|s| &mut s.commands) {
        if let Some(n) = catalog
            .branches
            .get(row.name)
            .filter(|branch| !matches!(branch, Branch::Command(_)))
            .and_then(Branch::command_count)
        {
            column = column.max(row.width + 2 + n.to_string().len());
            counts.push((row, n));
        }
    }
    for (row, n) in counts {
        let unit = if n == 1 { "command" } else { "commands" };
        row.count = format!("{n:>pad$} {unit}", pad = column - row.width);
        row.width += row.count.len();
    }
    listing("default", &sections, None, "");
}

/// Print grouped help for a menu or a selected branch.
///
/// A runnable branch gets its detailed description and an optional command
/// hint. So does a menu's own command, except in the project listing, where
/// it is one row among many. Stack descriptions below labels when fewer than 40 columns remain
/// beside the widest label. A diagnostic sends the entire listing to stderr.
pub fn help(name: &str, menu: &Menu, error: Option<&str>, branch: &str) {
    listing(name, &sections(name, menu), error, branch);
}

fn listing(name: &str, sections: &[Section], error: Option<&str>, branch: &str) {
    let c = Console::new(error.is_some());
    let root = name == "default";
    let prefix = prefix(name);
    let mut out = String::new();
    let title = if branch.is_empty() {
        prefix.clone()
    } else {
        format!("{prefix} {branch}")
    };
    let selected = |command: &str| command == branch && !(root && branch.is_empty());
    let hint = if sections
        .iter()
        .any(|s| s.commands.iter().any(|row| selected(row.name)))
    {
        " [command] [arguments]"
    } else {
        " <command> [arguments]"
    };
    c.header(&mut out, &[("1", &title), ("36", hint)]);
    if !root && branch.is_empty() {
        c.header(
            &mut out,
            &[
                (c.grey, &prefix),
                ("1;36", " help"),
                ("33", " <command|group>"),
            ],
        );
    }
    let column = sections
        .iter()
        .flat_map(|section| {
            section
                .commands
                .iter()
                .map(|row| section.base.width() + row.width)
        })
        .max()
        .unwrap_or(0)
        + 3;
    let stacked = c.width < column + 40;
    let indent = if stacked { 4 } else { column };
    let width = c.width.saturating_sub(indent).clamp(1, 80);
    for section in sections {
        let heading = &section.title;
        let base = section.base.as_str();
        out.push('\n');
        if !heading.is_empty() {
            let rule = "─".repeat((indent + width).saturating_sub(heading.width() + 1));
            c.header(
                &mut out,
                &[("1;35", heading), (c.guide, " "), (c.guide, &rule)],
            );
        }
        if !section.group.is_empty() {
            if !heading.is_empty() {
                out.push('\n');
            }
            c.header(&mut out, &[("1", "  "), ("1", section.group)]);
        }
        for row in &section.commands {
            let (command, entry) = (row.name, row.entry);
            let mut used = base.width() + row.width;
            if used > c.width {
                let usage = usage(command, entry);
                c.header(
                    &mut out,
                    &[(c.grey, base), ("1;36", command), ("1;33", &usage)],
                );
                if !row.count.is_empty() {
                    c.header(
                        &mut out,
                        &[(c.grey, "    "), (c.grey, row.count.trim_start())],
                    );
                }
                used = 0;
            } else {
                out += &c.paint(c.grey, base);
                out += &c.label(command, entry);
                out += &c.paint(c.grey, &row.count);
                if stacked {
                    out.push('\n');
                    used = 0;
                }
            }
            for line in wrap(entry.description(selected(command)), width) {
                if !line.is_empty() {
                    out += &" ".repeat(indent - used);
                    out += &c.paint(c.grey, &line);
                }
                out.push('\n');
                used = 0;
            }
        }
    }
    c.print_help(&out, error);
}

/// Represent a visible line and its descendants in the command tree.
///
/// Labels already include styling. Headings and shared command prefixes use
/// the same representation as runnable commands.
struct Node {
    label: String,
    children: Vec<Node>,
}

impl Node {
    /// Append the descendants of a node whose label is already in the output.
    ///
    /// Carry vertical guides through a subtree only where an ancestor still
    /// has siblings to draw.
    fn draw(&self, c: &Console, guides: &str, out: &mut String) {
        for (i, child) in self.children.iter().enumerate() {
            let last = i + 1 == self.children.len();
            let branch = c.paint(c.guide, if last { "└── " } else { "├── " });
            writeln!(out, "{guides}{branch}{}", child.label).unwrap();
            let next = c.paint(c.guide, if last { "    " } else { "│   " });
            child.draw(c, &format!("{guides}{next}"), out);
        }
    }
}

/// Group commands that share leading words within a menu section.
///
/// Keep full labels when the heading already names the prefix or the prefix
/// itself runs a command. A lone path also stays together for easy copying.
fn command_nodes<'a>(c: &Console, heading: &str, commands: Vec<(&'a str, &'a Entry)>) -> Vec<Node> {
    let mut groups = indexmap::IndexMap::<_, Vec<_>>::new();
    for (name, entry) in commands {
        let first = name.split_whitespace().next().unwrap_or_default();
        groups.entry(first).or_default().push((name, entry));
    }
    let mut nodes = Vec::new();
    for (word, entries) in groups {
        if entries.len() > 1
            && !word.eq_ignore_ascii_case(heading)
            && entries.iter().all(|(name, _)| *name != word)
        {
            let suffixes = entries
                .into_iter()
                .map(|(name, entry)| (name[word.len()..].trim_start(), entry))
                .collect();
            nodes.push(Node {
                label: c.paint("1;36", word),
                children: command_nodes(c, "", suffixes),
            });
        } else {
            nodes.extend(entries.into_iter().map(|(name, entry)| Node {
                label: c.label(name, entry),
                children: vec![],
            }));
        }
    }
    nodes
}

/// Find the branch for a heading, adding a node for each nested group on the
/// way. Commands without a group hang directly below the menu.
fn group_nodes<'a>(c: &Console, mut nodes: &'a mut Vec<Node>, heading: &str) -> &'a mut Vec<Node> {
    for group in heading.split(crate::NESTED).filter(|g| !g.is_empty()) {
        let label = c.paint("35", group);
        let index = nodes
            .iter()
            .position(|node| node.label == label)
            .unwrap_or_else(|| {
                nodes.push(Node {
                    label,
                    children: vec![],
                });
                nodes.len() - 1
            });
        nodes = &mut nodes[index].children;
    }
    nodes
}

/// Expand the catalog into a tree of project commands in overview order.
///
/// Only top-level entries include `just` in their labels. Ordinary recipes
/// sit directly under their parent. Skip the tree and completion helpers and
/// omit any heading left empty by that choice.
fn tree_nodes(c: &Console, catalog: &Catalog, top: bool) -> Vec<Node> {
    let mut nodes = Vec::new();
    for (category, entries) in &catalog.overview {
        let mut children = Vec::new();
        for (name, entry) in entries {
            let path = if top {
                format!("just {name}")
            } else {
                name.clone()
            };
            let mut label = c.label(&path, entry);
            let nested = match catalog.branches.get(name) {
                Some(Branch::Tree | Branch::Completions) => continue,
                Some(Branch::Module(module)) => tree_nodes(c, module, false),
                Some(Branch::Menu(menu)) => {
                    let mut groups = Vec::new();
                    for (heading, commands) in menu {
                        let group = heading.rsplit(crate::NESTED).next().unwrap_or_default();
                        let children = command_nodes(
                            c,
                            group,
                            commands
                                .iter()
                                .map(|(k, v)| (k.trim(), v))
                                .filter(|(k, _)| !k.is_empty())
                                .collect(),
                        );
                        // The menu's own command is already the label of this node.
                        if !children.is_empty() {
                            group_nodes(c, &mut groups, heading).extend(children);
                        }
                    }
                    groups
                }
                Some(Branch::Command(_)) | None => {
                    if !entry.help.is_empty() {
                        label += &c.paint(c.grey, &format!("  {}", entry.help));
                    }
                    vec![]
                }
            };
            children.push(Node {
                label,
                children: nested,
            });
        }
        if category.is_empty() {
            nodes.extend(children);
        } else if !children.is_empty() {
            nodes.push(Node {
                label: c.paint("1;35", category),
                children,
            });
        }
    }
    nodes
}

/// Print the project's command hierarchy to standard output.
///
/// A single `just` root connects ordinary recipes, menu groups and modules
/// even when the project defines no default menu.
pub fn tree(catalog: &Catalog) {
    let c = Console::new(false);
    let tree = Node {
        label: c.paint("1", "just"),
        children: tree_nodes(&c, catalog, true),
    };
    let mut out = format!("{}\n", tree.label);
    tree.draw(&c, "", &mut out);
    print!("{out}");
}
