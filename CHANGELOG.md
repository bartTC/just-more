# Changelog

All notable changes to this project are documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.5.0] - 2026-12-31

### Changed

- The recommended `help` recipe now runs `@just default --expanded`, so
  `just help` lists every command with its arguments and description
  instead of the tree. just-more lists such a recipe under `Tools`. A
  `help` recipe that runs `@just default --tree` keeps working, and
  `just default --tree` still shows the tree.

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

[Unreleased]: https://github.com/bartTC/just-more/compare/v0.5...HEAD
[0.5.0]: https://github.com/bartTC/just-more/compare/v0.4...v0.5
[0.4.0]: https://github.com/bartTC/just-more/compare/v0.3...v0.4
[0.3.0]: https://github.com/bartTC/just-more/compare/v0.2...v0.3
[0.2.0]: https://github.com/bartTC/just-more/compare/v0.1...v0.2
[0.1.0]: https://github.com/bartTC/just-more/releases/tag/v0.1
