//! Build a shared view of the Justfile for help, the tree and completions.
//!
//! The JSON dump describes recipes and module contents. Projects with modules
//! also need `just --summary` to identify paths visible from the project root.

use crate::{Entry, Menu, Result};
use indexmap::IndexMap;
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use std::process::Command;

/// Hold the part of a Justfile dump that belongs to one module.
///
/// Each child has its own recipe and alias names. Its full module path ties
/// those local names to the paths reported by `just --summary`.
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Recipes {
    recipes: BTreeMap<String, Recipe>,
    modules: BTreeMap<String, Recipes>,
    module_path: String,
    aliases: BTreeMap<String, Value>,
    doc: Option<String>,
}

/// Retain the recipe metadata and body fragments needed for discovery.
///
/// Keeping the fragments as JSON lets ordinary recipes contain arbitrary
/// expressions. Only menu bodies need to be readable as literal TOML.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Recipe {
    attributes: Vec<Value>,
    body: Vec<Value>,
    parameters: Vec<Value>,
    private: bool,
    doc: Option<String>,
}

/// Tell `just-more` from tools whose names only start the same way.
///
/// Anything after the name has to begin a version, so `just-more-notes` is
/// a different program.
fn names_just_more(word: &str) -> bool {
    Path::new(word)
        .file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_prefix("just-more"))
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(['@', '=', '<', '>', '~', '!']))
}

impl Recipe {
    /// Identify menus by the script interpreter declared on the recipe.
    ///
    /// Matching the final path component also recognizes installations where
    /// the Justfile names the executable by its absolute path. A launcher
    /// such as `uvx` names it in an argument instead, with an optional
    /// version as in `just-more@0.4.0` or `just-more==0.4.0`.
    fn is_menu(&self) -> bool {
        self.attributes.iter().any(|a| {
            let script = &a["script"];
            let arguments = script["arguments"].as_array().into_iter().flatten();
            std::iter::once(&script["command"])
                .chain(arguments)
                .filter_map(Value::as_str)
                .any(names_just_more)
        })
    }

    /// Reconstruct a menu from the literal lines in the dump.
    ///
    /// Restoring line breaks preserves multiline descriptions. A malformed
    /// line, an unevaluated expression or invalid TOML stops discovery without
    /// having to run the recipe.
    fn menu(&self) -> Result<Menu> {
        let mut body = String::new();
        for line in &self.body {
            for part in line.as_array().ok_or("Expected a recipe line")? {
                body.push_str(part.as_str().ok_or("Expected literal TOML")?);
            }
            body.push('\n');
        }
        crate::parse_menu(&body)
    }

    /// Classify a menu and describe the command it runs under its own name.
    ///
    /// That command supplies the usage, and the description when neither the
    /// recipe's comment nor the default menu provides one.
    fn branch(&self, entry: &mut Entry) -> Result<Branch> {
        let menu = self.menu()?;
        let Some(root) = crate::root(&menu) else {
            return Ok(Branch::Menu(menu));
        };
        entry.args.clone_from(&root.args);
        entry.flags.clone_from(&root.flags);
        if entry.help.is_empty() {
            entry.help.clone_from(&root.help);
        }
        Ok(if menu.values().flatten().count() == 1 {
            Branch::Command(menu)
        } else {
            Branch::Menu(menu)
        })
    }

    /// Derive a listing from the recipe's own documentation and parameters.
    ///
    /// Aliases can reuse the same description and usage under a different
    /// public name while retaining the original recipe as their target.
    fn entry(&self, name: &str) -> Entry {
        Entry {
            recipe: name.to_owned(),
            help: self.doc.clone().unwrap_or_default(),
            args: self.args(),
            ..Entry::default()
        }
    }

    /// Translate native recipe parameters into the menu's usage notation.
    ///
    /// Prefer long option names and show a value slot only when the caller
    /// supplies the value. Variadic parameters distinguish zero or more
    /// arguments (`*`) from one or more (`+`).
    fn args(&self) -> String {
        self.parameters
            .iter()
            .map(|p| {
                let name = p["name"].as_str().unwrap_or_default();
                let flag = p["long"]
                    .as_str()
                    .map(|s| format!("--{s}"))
                    .or_else(|| p["short"].as_str().map(|s| format!("-{s}")));
                if let Some(mut flag) = flag {
                    if p["value"].is_null() {
                        flag += &format!(" <{name}>");
                    }
                    return if p["default"].is_null() {
                        flag
                    } else {
                        format!("[{flag}]")
                    };
                }
                match p["kind"].as_str() {
                    Some("star") => format!("[{name}...]"),
                    Some("plus") => format!("<{name}...>"),
                    _ if p["default"].is_null() => format!("<{name}>"),
                    _ => format!("[{name}]"),
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// Identify overview entries that need special handling beyond their label.
///
/// Menus and modules expose children. A menu that only runs its own command
/// is listed like an ordinary recipe but keeps the menu's help and argument
/// checks. The help and completion helpers have their own completion rules
/// and stay out of the rendered command tree.
pub enum Branch {
    Menu(Menu),
    Command(Menu),
    Module(Catalog),
    Help,
    Completions,
}

impl Branch {
    /// Count runnable paths, including runnable parents but excluding headings
    /// and the help and completion helpers.
    pub fn command_count(&self) -> Option<usize> {
        match self {
            Self::Menu(menu) => Some(menu.values().map(IndexMap::len).sum()),
            Self::Command(_) => Some(1),
            Self::Module(module) => Some(
                module
                    .overview
                    .values()
                    .flatten()
                    .map(|(name, _)| match module.branches.get(name) {
                        Some(branch) => branch.command_count().unwrap_or(0),
                        None => 1,
                    })
                    .sum(),
            ),
            Self::Help | Self::Completions => None,
        }
    }
}

/// Keep a module's ordered overview and the branches reachable by public name.
///
/// Ordinary recipes need only an overview entry. Consumers can walk the same
/// order and consult `branches` when they need to expand a name.
#[derive(Default)]
pub struct Catalog {
    pub overview: Menu,
    pub branches: IndexMap<String, Branch>,
}

impl Recipes {
    /// Find a menu by its name and body because Just's temporary script
    /// filename drops the module path. Never guess between identical menus.
    pub fn menu_path(&self, name: &str, menu: &Menu) -> Option<String> {
        let mut matches = Vec::new();
        self.find_menu(name, menu, &mut matches);
        match matches.as_slice() {
            [path] => Some(path.replace("::", " ")),
            _ => None,
        }
    }

    fn find_menu<'a>(&'a self, name: &str, menu: &Menu, matches: &mut Vec<&'a str>) {
        if let Some(recipe) = self.recipes.get(name)
            && recipe.is_menu()
            && recipe.menu().as_ref().ok() == Some(menu)
        {
            matches.push(&self.module_path);
        }
        for module in self.modules.values() {
            module.find_menu(name, menu, matches);
        }
    }

    /// Query `just` without loading dotenv files or opting into private listings.
    ///
    /// Removing `JUST_INCLUDE_PRIVATE` keeps the public view independent of
    /// that shell setting. A failed query passes along the child's diagnostic.
    fn just(args: &[&str]) -> Result<Vec<u8>> {
        let output = Command::new("just")
            .arg("--no-dotenv")
            .args(args)
            .env_remove("JUST_INCLUDE_PRIVATE")
            .output()?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).into_owned().into());
        }
        Ok(output.stdout)
    }

    /// Ask `just` to locate and parse the project in the current directory.
    ///
    /// One dump supplies the entire module hierarchy. Empty or malformed
    /// output is an error even if the child process exits successfully.
    pub fn dump() -> Result<Self> {
        Ok(serde_json::from_slice(&Self::just(&[
            "--dump",
            "--dump-format",
            "json",
        ])?)?)
    }

    /// Check whether any recipe in the dump uses the menu interpreter.
    ///
    /// Fish can skip catalog construction for unrelated projects. This check
    /// includes nested modules before their visibility is known.
    pub fn has_menu(&self) -> bool {
        self.recipes.values().any(Recipe::is_menu) || self.modules.values().any(Self::has_menu)
    }

    /// Resolve public module paths before building the project overview.
    ///
    /// The dump omits module visibility. Each path in `just --summary` exposes
    /// all its ancestor modules, even when only a deeply nested recipe is
    /// public. A supplied root menu takes precedence over the dumped default.
    pub fn catalog(&self, root: Option<Menu>) -> Result<Catalog> {
        let mut public = HashSet::new();
        if !self.modules.is_empty() {
            let paths = String::from_utf8(Self::just(&["--summary"])?)?;
            for path in paths.split_whitespace() {
                public.extend(path.match_indices("::").map(|(i, _)| path[..i].to_owned()));
            }
        }
        self.collect(root, &public)
    }

    /// Merge one module's configured menus with its public recipes and children.
    ///
    /// Explicit entries keep their order and wording and reserve both their
    /// public names and targets to avoid duplicates. Missing or unreadable
    /// menus fail the whole catalog. Ordinary recipes appear first, followed
    /// by the grouped entries.
    fn collect(&self, root: Option<Menu>, public: &HashSet<String>) -> Result<Catalog> {
        let config = self.recipes.get("default").filter(|r| r.is_menu());
        let overview = match (root, config) {
            (Some(menu), _) => menu,
            (None, Some(recipe)) => recipe.menu()?,
            _ => Menu::new(),
        };
        let mut catalog = Catalog {
            overview,
            ..Catalog::default()
        };
        let mut configured = HashSet::new();
        for (name, entry) in catalog.overview.values_mut().flatten() {
            configured.insert(name.clone());
            configured.insert(entry.recipe.clone());
            let recipe = self
                .recipes
                .get(&entry.recipe)
                .ok_or_else(|| format!("Missing menu: {}", entry.recipe))?;
            catalog.branches.insert(name.clone(), recipe.branch(entry)?);
        }

        let mut plain = IndexMap::new();
        let mut tools = IndexMap::new();
        for (name, recipe) in &self.recipes {
            if recipe.private
                || (name == "default" && config.is_some())
                || configured.contains(name)
            {
                continue;
            }
            let mut entry = recipe.entry(name);
            if recipe.is_menu() {
                entry.args.clear();
                let branch = recipe.branch(&mut entry)?;
                if matches!(branch, Branch::Command(_)) {
                    plain.insert(name.clone(), entry);
                } else {
                    catalog.add("Menus", name, entry);
                }
                catalog.branches.insert(name.clone(), branch);
                continue;
            }

            // Recognize the forwarding recipes by their single command. Projects
            // can keep unrelated recipes named help or completions.
            let command = match recipe.body.as_slice() {
                [line] => line[0].as_str(),
                _ => None,
            };
            match command {
                Some("@just default --expanded" | "@just-more --expanded") => {
                    catalog.branches.insert(name.clone(), Branch::Help);
                    entry.help = "List every command with its description.".into();
                    tools.shift_insert(0, name.clone(), entry);
                }
                Some("@just default help \"$@\"") => {
                    catalog.branches.insert(name.clone(), Branch::Help);
                    entry.help = "List every command, or explain one.".into();
                    entry.args = "[command]".into();
                    tools.shift_insert(0, name.clone(), entry);
                }
                Some("@just default --tree" | "@just-more --tree") => {
                    catalog.branches.insert(name.clone(), Branch::Help);
                    entry.help = "Show the complete command tree with arguments.".into();
                    tools.shift_insert(0, name.clone(), entry);
                }
                Some("@just default --completions \"$@\"" | "@just-more --completions \"$@\"") => {
                    catalog.branches.insert(name.clone(), Branch::Completions);
                    entry.help = "Print or install shell completions.".into();
                    entry.args = "<fish|zsh>".into();
                    tools.insert(name.clone(), entry);
                }
                _ => {
                    plain.insert(name.clone(), entry);
                }
            }
        }
        // The default menu can list commands without a group next to the recipes.
        plain.extend(catalog.overview.shift_remove("").unwrap_or_default());
        if !plain.is_empty() {
            catalog.overview.shift_insert(0, String::new(), plain);
        }
        for (name, alias) in &self.aliases {
            if name.starts_with('_')
                || alias["attributes"]
                    .as_array()
                    .is_some_and(|a| a.iter().any(|v| v == "private"))
            {
                continue;
            }
            let target = alias["target"].as_str().unwrap_or_default();
            // Just omits the module path for aliases into a submodule.
            let entry = match self.recipes.get(target) {
                Some(recipe) => recipe.entry(target),
                None => Entry {
                    help: format!("Alias for {target}."),
                    ..Entry::default()
                },
            };
            catalog.add("Aliases", name, entry);
        }
        for (name, module) in &self.modules {
            if !public.contains(&module.module_path) {
                continue;
            }
            let entry = Entry {
                recipe: name.clone(),
                help: module.doc.clone().unwrap_or_default(),
                ..Entry::default()
            };
            catalog.add("Modules", name, entry);
            catalog
                .branches
                .insert(name.clone(), Branch::Module(module.collect(None, public)?));
        }
        for (name, entry) in tools {
            catalog.add("Tools", &name, entry);
        }
        Ok(catalog)
    }
}

impl Catalog {
    /// Add a discovered command to its overview section.
    ///
    /// Creating sections on first use preserves discovery order and keeps
    /// empty categories out of help.
    fn add(&mut self, section: &str, name: &str, entry: Entry) {
        self.overview
            .entry(section.into())
            .or_default()
            .insert(name.into(), entry);
    }
}
