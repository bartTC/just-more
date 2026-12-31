# Changelog

All notable changes to this project are documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Changed

- `just completions fish --install` replaces the reader of an older
  just-more, so running it again after an upgrade is enough. It no longer
  needs the old version to uninstall first.
- When the Fish completion file is not just-more's own, the error says so
  and tells you to remove it.
- The setup prompt always adds the `completions` recipe and ends with the
  command that turns on Tab completion.

## [0.7.0] - 2026-12-31

### Added

- `CONFIGURATION.md` shows every setting step by step, each with its
  Justfile, its listing and the calls that work and that don't.
- Headings come from Just's own `[group("Name")]` attribute on a recipe, a
  menu or an ordinary one. `just`, `just help`, the tree and `just --list`
  show the same headings. A recipe without a group is listed first, without
  a heading.
- A group or a menu runs a command under its own name when its fields stand
  next to its tables: `recipe` and `help` at the top of the menu `test` run
  as `just test`, and in `[Check]` above `[Check.links]` as
  `just docs check`.
- `label` at the top of a menu sets its heading in `just help`, such as
  `label = "Database"` for a recipe named `db`. A group takes one in its
  own table: `[aws]` with `label = "AWS & Azure"` is typed `aws`.

### Changed

- The heading of a group is its name with a capital letter, so `[build.pdf]`
  is shown under `Build`. A name with a capital letter of its own, such as
  `AWS` or `iOS`, is shown as written.
- Every part of a table's name is a word of the command, typed in lowercase.
  `[AWS.console]` in the menu `ops` is `just ops aws console` under the
  heading `AWS`. Until now a group was only a heading and the command was
  `just ops console`. Remove a group to keep a command as short as before.
- The `default` recipe has no body. A menu in it is an error that names the
  replacement: `[group("Name")]` above each recipe. The summary of a menu is
  the comment above its recipe.
- Recipes are listed in the order of the Justfile and no longer by name.
- `just help` shows the headings of the overview. A heading such as
  `Operations` has the rule, and the menus below it are named in bold:
  `Ops`, then `Ops › AWS` for a group of that menu. Their commands are
  indented four spaces. A menu without a heading still has a rule of its own.
- The tree nests the commands of a menu by their words.
- A command either takes arguments or has commands below it. A menu where a
  command, or the menu itself, declares `args` next to commands below it no
  longer loads, and the error names the way out. Until now the longest
  command won and `--` forced an argument, so `just docs check links` could
  never check a chapter named `links`. Give the arguments a command of their
  own, as in `[Check.chapter]`.
- A command with commands below it takes the fixed words in its `flags` and
  nothing else: `flags = ["--all"]` at the top of `test` allows
  `just test --all` next to `just test py`. A flag named like a command
  below it is an error.
- A word that starts with `-` counts as an argument like any other. A
  command without `args` answers `just docs build pdf --foo` with
  `Unexpected argument "--foo".` and its help, where `just` used to report
  a missing recipe `--foo`. Declare `args = "[args...]"` for a command that
  passes flags on.
- A group alone, such as `just docs build`, lists its commands like the menu
  does and no longer ends with `Missing subcommand.` and exit code 2.

### Removed

- Names with a space, such as `[Build."build html"]`. Write `[Build.html]`.
  The error names the replacement.
- The empty table name for a menu's own command, `[Tests.""]`. Put its
  fields at the top of the menu.
- The heading `Menus` for menus that the default recipe didn't list. They
  are listed without a heading unless they have a group.

## [0.6.0] - 2026-12-31

### Added

- `just help <command>` explains a command from the project root, through
  modules and menus: `just help docs build pdf` shows the same as
  `just docs help build pdf`. Shell completions offer the same paths.
- A leading `--` after a command marks the rest as arguments and is not
  passed on. `just check -- help` hands `help` to a menu's own command.

### Changed

- Only the word `help` asks a menu for help, and only as the first word:
  `just docs help build pdf`. A menu no longer answers `-h` and `--help`,
  and no longer looks for `help` after a command. Everything after a command
  goes to its recipe unchanged, so `just test py -h` and
  `just test py -k help` reach pytest. `just docs build pdf -h` used to show the menu's
  help and now passes `-h` to the recipe.
- A word that starts with `-` is never an unexpected argument. Flags such as
  `--verbose` reach the recipe even when the command declares no arguments.
  Other surplus words are still rejected.
- The recommended `help` recipe now takes arguments and runs
  `@just default help "$@"`. A `help` recipe that runs
  `@just default --expanded` or `@just default --tree` keeps working, but
  takes no command.

## [0.5.0] - 2026-12-31

### Added

- A menu command no longer needs a group. `[status]` defines a command that
  is listed without a heading, ahead of the grouped commands.
- Groups can nest. `[AWS.Data.sync]` puts the command `sync` in the group
  `Data` inside `AWS`. Listings show the heading `AWS › Data`, the tree
  shows the nesting, and `just <menu> help data` lists the nested group.
- Menus work without installing `just-more`. A launcher in the script
  attribute, such as `[script("uvx", "just-more")]` or
  `[script("uvx", "just-more@0.5.0")]`, is now recognized as a menu in the
  listings, the tree and shell completions.

### Changed

- The recommended `help` recipe now runs `@just default --expanded`, so
  `just help` lists every command with its arguments and description
  instead of the tree. just-more lists such a recipe under `Tools`. A
  `help` recipe that runs `@just default --tree` keeps working, and
  `just default --tree` still shows the tree.

## [0.4.0] - 2026-12-30

### Added

- A menu can run a command itself. A table with an empty command name, such
  as `[Tests.""]`, names the recipe that bare `just test` runs. The menu
  rejects surplus arguments, so `just test docs` fails instead of running
  `docs` as a second recipe. A menu with only this command is listed like an
  ordinary recipe.

## [0.3.0] - 2026-12-27

### Added

- `--overview` shows how many commands each menu and module contains,
  including nested commands.

## [0.2.0] - 2026-12-27

### Fixed

- A missing or unexpected argument now shows the argument name or value
  and help for the matching command. For example, `just docs check` reports
  that `<chapter>` is required.
- An incomplete command such as `just docs build` now lists the available
  subcommands instead of reporting an unknown command.

## [0.1.0] - 2026-12-27

### Added

- Nested menus for Just recipes with grouped help and short descriptions.
- Three ways to list commands. The default view shows full commands,
  `--overview` shows top-level summaries and `--tree` shows a compact tree.
- Help for groups, branches and individual commands via `help`, `-h` or
  `--help`. Menu authors can add a detailed description with `long_help`.
- Fish and Zsh completions. The optional Fish integration follows changes
  to the current project's Justfile.
- Prebuilt packages for macOS and Linux on x86-64 and ARM64, installable
  with `pip` or `uv`. Requires Just 1.60.0 or later.

[Unreleased]: https://github.com/bartTC/just-more/compare/v0.7...HEAD
[0.7.0]: https://github.com/bartTC/just-more/compare/v0.6...v0.7
[0.6.0]: https://github.com/bartTC/just-more/compare/v0.5...v0.6
[0.5.0]: https://github.com/bartTC/just-more/compare/v0.4...v0.5
[0.4.0]: https://github.com/bartTC/just-more/compare/v0.3...v0.4
[0.3.0]: https://github.com/bartTC/just-more/compare/v0.2...v0.3
[0.2.0]: https://github.com/bartTC/just-more/compare/v0.1...v0.2
[0.1.0]: https://github.com/bartTC/just-more/releases/tag/v0.1
