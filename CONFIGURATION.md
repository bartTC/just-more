# Configuration

Every setting of a menu, from the simplest Justfile to all of them mixed.
Each step shows how it is configured, how it is shown, which calls work and
which don't. The outputs are real: they come from running each example with
this version of just-more in a terminal 96 columns wide.

For installation and a first tour see the [README](README.md).

1. [Ordinary recipes](#1-ordinary-recipes)
2. [A first menu](#2-a-first-menu)
3. [Headings, summaries and order](#3-headings-summaries-and-order)
4. [Groups are words you type](#4-groups-are-words-you-type)
5. [Nested groups and the label of a menu](#5-nested-groups-and-the-label-of-a-menu)
6. [Three views of the same project](#6-three-views-of-the-same-project)
7. [Arguments](#7-arguments)
8. [Options are arguments too](#8-options-are-arguments-too)
9. [Help for one command](#9-help-for-one-command)
10. [A menu that runs a command itself](#10-a-menu-that-runs-a-command-itself)
11. [Fixed words next to subcommands: flags](#11-fixed-words-next-to-subcommands-flags)
12. [A group that runs a command](#12-a-group-that-runs-a-command)
13. [Flags of a command without subcommands](#13-flags-of-a-command-without-subcommands)
14. [A shorthand for one command](#14-a-shorthand-for-one-command)
15. [Keep an old command name](#15-keep-an-old-command-name)
16. [Everything in one project](#16-everything-in-one-project)
17. [Menus that don't load](#17-menus-that-dont-load)

| Setting | Where it stands | Step |
| --- | --- | --- |
| comment, `[group("Name")]`, position | above a recipe | 3 |
| table name | in a menu | 2, 4, 5 |
| `label` | top of a menu | 5 |
| `--overview`, `--expanded`, `--tree` | script attribute of `default` | 6 |
| `recipe`, `help` | a command | 2 |
| `args` | a command | 7, 8 |
| `long_help` | a command | 9 |
| command fields at the top of a menu or in a group's table | a menu, a group | 10, 12 |
| `flags` | a command | 11, 13 |
| `shorthand` | a command | 14 |
| `alias` of `just` | next to a menu | 15 |

## The frame every example shares

A project needs three recipes once, whatever its menus look like. `default`
shows the overview for bare `just` and stays empty. `help` and `completions`
pass their words on to it.

```just
[default]
[private]
[positional-arguments]
[script("just-more", "--overview")]
default *args:

[positional-arguments]
help *args:
    @just default help "$@"

[positional-arguments]
completions *args:
    @just default --completions "$@"
```

The examples also share one private recipe that prints what it was given, so
you can see which words reach a recipe:

```just
[positional-arguments]
_run *args:
    @echo "ran $*"
```

Every example below shows only what stands between these two blocks.

## 1. Ordinary recipes

Nothing to configure. just-more lists the recipes `just` already has, with the
comment above each as its summary, and `just` runs them as always.

**Configuration**

```just
# Compile the project.
build:
    @echo "Building"
```

**How it is shown**

```text
$ just
just <command> [arguments]

  just build                    Compile the project.

Tools ──────────────────────────────────────────────────────────────────────────────────────────
  just help [command]           List every command, or explain one.
  just completions <fish|zsh>   Print or install shell completions.
```

**What works**

```text
$ just build
Building
```

## 2. A first menu

A recipe becomes a menu with `[script("just-more")]` and a body of TOML tables.
Each table is one command. `recipe` names the recipe it runs, with any fixed
arguments, and `help` is its one-line description. The comment above the
recipe is the menu's summary in the overview.

**Configuration**

```just
# Build the manual.
[positional-arguments]
[script("just-more")]
docs *args:
    [html]
    recipe = "_run render html"
    help = "Build the HTML manual."

    [pdf]
    recipe = "_run render pdf"
    help = "Build the PDF manual."
```

**How it is shown**

```text
$ just
just <command> [arguments]

  just docs  2 commands         Build the manual.

Tools ──────────────────────────────────────────────────────────────────────────────────────────
  just help [command]           List every command, or explain one.
  just completions <fish|zsh>   Print or install shell completions.

$ just docs
just docs <command> [arguments]
just docs help <command|group>

  just docs html   Build the HTML manual.
  just docs pdf    Build the PDF manual.
```

**What works**

```text
$ just docs pdf
ran render pdf
```

**What doesn't**

```text
$ just docs epub
Unknown command "epub".

just docs <command> [arguments]
just docs help <command|group>

  just docs html   Build the HTML manual.
  just docs pdf    Build the PDF manual.
error: recipe `docs` failed with exit code 2

$ just docs pdf a4
Unexpected argument "a4".

just docs pdf

Build the PDF manual.
error: recipe `docs` failed with exit code 2
```

## 3. Headings, summaries and order

`just` has its own attribute for headings, `[group("Name")]`, and just-more
reads it. A recipe without a group is listed first, without a heading,
whether it is a menu or an ordinary recipe. Recipes keep the order of the
Justfile. The heading only sorts the listing. It is not part of the command:
`docs` stays `just docs`, not `just development docs`. That sets it apart
from a group inside a menu, which is a word of the command (step 4).

**Configuration**

```just
# Check formatting and style.
lint:
    @echo "Linting"

# Load and dump the database.
[positional-arguments]
[script("just-more")]
db *args:
    [load]
    recipe = "_run load"
    help = "Load a dump."

# Build the manual.
[group("Development")]
[positional-arguments]
[script("just-more")]
docs *args:
    [pdf]
    recipe = "_run render pdf"
    help = "Build the PDF manual."

# Run the tests.
[group("Development")]
test:
    @echo "Testing"

# Ship a release.
[group("Operations")]
[positional-arguments]
[script("just-more")]
deploy *args:
    [staging]
    recipe = "_run deploy staging"
    help = "Deploy to staging."
```

**How it is shown**

```text
$ just
just <command> [arguments]

  just lint                     Check formatting and style.
  just db      1 command        Load and dump the database.

Development ────────────────────────────────────────────────────────────────────────────────────
  just docs    1 command        Build the manual.
  just test                     Run the tests.

Operations ─────────────────────────────────────────────────────────────────────────────────────
  just deploy  1 command        Ship a release.

Tools ──────────────────────────────────────────────────────────────────────────────────────────
  just help [command]           List every command, or explain one.
  just completions <fish|zsh>   Print or install shell completions.

$ just --list
Available recipes:
    completions *args
    db *args          # Load and dump the database.
    help *args
    lint              # Check formatting and style.

    [Development]
    docs *args        # Build the manual.
    test              # Run the tests.

    [Operations]
    deploy *args      # Ship a release.
```

**What works**

```text
$ just docs pdf
ran render pdf

$ just test
Testing
```

**What doesn't**

```text
$ just development docs pdf
error: justfile does not contain recipe `development`
```

`just --list` shows the same groups, because the attribute is `just`'s own.

## 4. Groups are words you type

Every part of a table's name is a word of the command. `[build.pdf]` is
`just docs build pdf`. Write a group the way you type it. Its heading is the
name with a capital letter, here `Build`. A command without a group, such as
`[links]`, comes first. A group alone lists its commands.

**Configuration**

```just
# Build and check the manual.
[positional-arguments]
[script("just-more")]
docs *args:
    [links]
    recipe = "_run check links"
    help = "Check all links."

    [build.html]
    recipe = "_run render html"
    help = "Build the HTML manual."

    [build.pdf]
    recipe = "_run render pdf"
    help = "Build the PDF manual."
```

**How it is shown**

```text
$ just docs
just docs <command> [arguments]
just docs help <command|group>

  just docs links        Check all links.

Build ──────────────────────────────────────────────────────────────────────────────────────────
  just docs build html   Build the HTML manual.
  just docs build pdf    Build the PDF manual.

$ just docs build
just docs build <command> [arguments]

Build ──────────────────────────────────────────────────────────────────────────────────────────
  just docs build html   Build the HTML manual.
  just docs build pdf    Build the PDF manual.

$ just docs help build
just docs build <command> [arguments]

Build ──────────────────────────────────────────────────────────────────────────────────────────
  just docs build html   Build the HTML manual.
  just docs build pdf    Build the PDF manual.
```

**What works**

```text
$ just docs links
ran check links

$ just docs build pdf
ran render pdf
```

**What doesn't**

```text
$ just docs pdf
Unknown command "pdf".

just docs <command> [arguments]
just docs help <command|group>

  just docs links        Check all links.

Build ──────────────────────────────────────────────────────────────────────────────────────────
  just docs build html   Build the HTML manual.
  just docs build pdf    Build the PDF manual.
error: recipe `docs` failed with exit code 2

$ just docs BUILD pdf
Unknown command "BUILD pdf".

just docs <command> [arguments]
just docs help <command|group>

  just docs links        Check all links.

Build ──────────────────────────────────────────────────────────────────────────────────────────
  just docs build html   Build the HTML manual.
  just docs build pdf    Build the PDF manual.
error: recipe `docs` failed with exit code 2
```

## 5. Nested groups and the label of a menu

Groups nest, one word per level, and a nested group has one heading with its
whole path. A name that has a capital letter already, such as `AWS`, is
shown as it is written and still typed in lowercase. For any other heading,
such as one with spaces, set `label` in the group's table: `[AWS.data]` is
typed `data` and shown as `Data stores`. `label` at the top of a menu,
above its first table, does the same for the menu in the listing of every
command. Without it that heading is the recipe's name with a capital letter,
here `Ops`.

**Configuration**

```just
# Operate the cloud setup.
[group("Maintenance")]
[positional-arguments]
[script("just-more")]
ops *args:
    label = "Operations"

    [status]
    recipe = "_run status"
    help = "Show the state of all apps."

    [AWS.templates]
    recipe = "_run templates"
    help = "Compile the CloudFormation templates."

    [AWS.data]
    label = "Data stores"

    [AWS.data.sync]
    recipe = "_run sync"
    args = "[app]"
    help = "Copy the data from another app."
```

**How it is shown**

```text
$ just
just <command> [arguments]

Maintenance ────────────────────────────────────────────────────────────────────────────────────
  just ops  3 commands          Operate the cloud setup.

Tools ──────────────────────────────────────────────────────────────────────────────────────────
  just help [command]           List every command, or explain one.
  just completions <fish|zsh>   Print or install shell completions.

$ just ops
just ops <command> [arguments]
just ops help <command|group>

  just ops status                Show the state of all apps.

AWS ────────────────────────────────────────────────────────────────────────────────────────────
  just ops aws templates         Compile the CloudFormation templates.

AWS › Data stores ──────────────────────────────────────────────────────────────────────────────
  just ops aws data sync [app]   Copy the data from another app.

$ just help
just <command> [arguments]

Maintenance ────────────────────────────────────────────────────────────────────────────────────

  Operations
    just ops status                Show the state of all apps.

  Operations › AWS
    just ops aws templates         Compile the CloudFormation templates.

  Operations › AWS › Data stores
    just ops aws data sync [app]   Copy the data from another app.

Tools ──────────────────────────────────────────────────────────────────────────────────────────
  just help [command]              List every command, or explain one.
  just completions <fish|zsh>      Print or install shell completions.

$ just ops help aws
just ops aws <command> [arguments]

AWS ────────────────────────────────────────────────────────────────────────────────────────────
  just ops aws templates         Compile the CloudFormation templates.

AWS › Data stores ──────────────────────────────────────────────────────────────────────────────
  just ops aws data sync [app]   Copy the data from another app.

$ just ops help aws data
just ops aws data <command> [arguments]

AWS › Data stores ──────────────────────────────────────────────────────────────────────────────
  just ops aws data sync [app]   Copy the data from another app.
```

**What works**

```text
$ just ops status
ran status

$ just ops aws templates
ran templates

$ just ops aws data sync
ran sync

$ just ops aws data sync app2
ran sync app2
```

**What doesn't**

```text
$ just ops data sync
Unknown command "data sync".

just ops <command> [arguments]
just ops help <command|group>

  just ops status                Show the state of all apps.

AWS ────────────────────────────────────────────────────────────────────────────────────────────
  just ops aws templates         Compile the CloudFormation templates.

AWS › Data stores ──────────────────────────────────────────────────────────────────────────────
  just ops aws data sync [app]   Copy the data from another app.
error: recipe `ops` failed with exit code 2

$ just ops aws data sync app2 app3
Unexpected argument "app3".

just ops aws data sync [app]

Copy the data from another app.
error: recipe `ops` failed with exit code 2
```

## 6. Three views of the same project

The script attribute of `default` picks what bare `just` shows. The frame
uses `--overview`. Without an option it is the listing of every command,
which `just help` always shows. `--tree` draws the paths. Each view can be
asked for once.

**Configuration**

```just
# Operate the cloud setup.
[group("Maintenance")]
[positional-arguments]
[script("just-more")]
ops *args:
    label = "Operations"

    [status]
    recipe = "_run status"
    help = "Show the state of all apps."

    [AWS.templates]
    recipe = "_run templates"
    help = "Compile the CloudFormation templates."

    [AWS.data]
    label = "Data stores"

    [AWS.data.sync]
    recipe = "_run sync"
    args = "[app]"
    help = "Copy the data from another app."
```

**How it is shown**

```text
$ just default --overview
just <command> [arguments]

Maintenance ────────────────────────────────────────────────────────────────────────────────────
  just ops  3 commands          Operate the cloud setup.

Tools ──────────────────────────────────────────────────────────────────────────────────────────
  just help [command]           List every command, or explain one.
  just completions <fish|zsh>   Print or install shell completions.

$ just default --expanded
just <command> [arguments]

Maintenance ────────────────────────────────────────────────────────────────────────────────────

  Operations
    just ops status                Show the state of all apps.

  Operations › AWS
    just ops aws templates         Compile the CloudFormation templates.

  Operations › AWS › Data stores
    just ops aws data sync [app]   Copy the data from another app.

Tools ──────────────────────────────────────────────────────────────────────────────────────────
  just help [command]              List every command, or explain one.
  just completions <fish|zsh>      Print or install shell completions.

$ just default --tree
just
└── Maintenance
    └── just ops
        ├── status
        └── aws
            ├── templates
            └── data sync [app]
```

## 7. Arguments

`args` says how many words a command takes. The names in it are free and
only show up in the help. Their form is what counts:

- `<name>` is required. Without the word the menu reports it as missing.
- `[name]` is optional.
- `...` in a name, as in `<sql...>` or `[args...]`, allows any number of
  words. Without it the command takes as many words as `args` has names.

So `<file>` and `<dump>` mean the same, and `<file>` and `<file...>` don't.
The menu only counts. Every word that passes goes to the recipe unchanged,
after the fixed arguments in `recipe`, and the recipe checks the values. A
quoted argument stays one argument.

**Configuration**

```just
# Load and dump the database.
[positional-arguments]
[script("just-more")]
db *args:
    [migrate]
    recipe = "_run migrate"
    help = "Apply the migrations."

    [load]
    recipe = "_run load --clean"
    args = "<file>"
    help = "Load a dump."

    [dump]
    recipe = "_run dump"
    args = "[file]"
    help = "Write a dump."

    [query]
    recipe = "_run query"
    args = "<sql...>"
    help = "Run SQL statements."
```

**How it is shown**

```text
$ just db
just db <command> [arguments]
just db help <command|group>

  just db migrate          Apply the migrations.
  just db load <file>      Load a dump.
  just db dump [file]      Write a dump.
  just db query <sql...>   Run SQL statements.
```

**What works**

```text
$ just db migrate
ran migrate

$ just db load prod.sql
ran load --clean prod.sql

$ just db dump
ran dump

$ just db dump out.sql
ran dump out.sql

$ just db query "select 1" "select 2"
ran query select 1 select 2
```

**What doesn't**

```text
$ just db load
Missing required argument <file>.

just db load <file>

Load a dump.
error: recipe `db` failed with exit code 2

$ just db load a.sql b.sql
Unexpected argument "b.sql".

just db load <file>

Load a dump.
error: recipe `db` failed with exit code 2

$ just db migrate now
Unexpected argument "now".

just db migrate

Apply the migrations.
error: recipe `db` failed with exit code 2

$ just db query
Missing required argument <sql...>.

just db query <sql...>

Run SQL statements.
error: recipe `db` failed with exit code 2
```

## 8. Options are arguments too

A word that starts with `-` counts like any other word. A command that
passes options on to a tool declares `args = "[args...]"`. A command without
`args` takes none. `help` is the menu's only as its first word, so the tool
behind a command keeps its own `help`, `-h` and `--help`.

**Configuration**

```just
# Run the test suites.
[positional-arguments]
[script("just-more")]
test *args:
    [lint]
    recipe = "_run ruff"
    help = "Lint the tests."

    [py]
    recipe = "_run pytest"
    args = "[args...]"
    help = "Run the Python tests."
```

**How it is shown**

```text
$ just test
just test <command> [arguments]
just test help <command|group>

  just test lint           Lint the tests.
  just test py [args...]   Run the Python tests.

$ just test help py
just test py [args...]

Run the Python tests.
```

**What works**

```text
$ just test lint
ran ruff

$ just test py
ran pytest

$ just test py -k login -x
ran pytest -k login -x

$ just test py --help
ran pytest --help

$ just test py help
ran pytest help
```

**What doesn't**

```text
$ just test lint --fix
Unexpected argument "--fix".

just test lint

Lint the tests.
error: recipe `test` failed with exit code 2

$ just test --help
Unknown command "--help".

just test <command> [arguments]
just test help <command|group>

  just test lint           Lint the tests.
  just test py [args...]   Run the Python tests.
error: recipe `test` failed with exit code 2
```

## 9. Help for one command

`help` is the line in every listing. `long_help` is shown only when someone
asks for that command, inside the menu or from the project root. It keeps
its paragraphs and wraps to the terminal.

**Configuration**

```just
# Build the manual.
[positional-arguments]
[script("just-more")]
docs *args:
    [html]
    recipe = "_run render html"
    help = "Build the HTML manual."

    [pdf]
    recipe = "_run render pdf"
    args = "[paper]"
    help = "Build the PDF manual."
    long_help = """
    Build a single PDF of the manual for offline reading or printing.

    Pass a paper size such as `a4` or `letter`. Without one the PDF uses A4.
    """
```

**How it is shown**

```text
$ just docs
just docs <command> [arguments]
just docs help <command|group>

  just docs html          Build the HTML manual.
  just docs pdf [paper]   Build the PDF manual.

$ just docs help pdf
just docs pdf [paper]

Build a single PDF of the manual for offline reading or printing.

Pass a paper size such as `a4` or `letter`. Without one the PDF uses A4.

$ just help docs pdf
just docs pdf [paper]

Build a single PDF of the manual for offline reading or printing.

Pass a paper size such as `a4` or `letter`. Without one the PDF uses A4.

$ just help docs
just docs <command> [arguments]
just docs help <command|group>

  just docs html          Build the HTML manual.
  just docs pdf [paper]   Build the PDF manual.
```

**What works**

```text
$ just docs pdf
ran render pdf

$ just docs pdf letter
ran render pdf letter
```

**What doesn't**

```text
$ just docs help epub
Unknown command or group "epub".

just docs <command> [arguments]
just docs help <command|group>

  just docs html          Build the HTML manual.
  just docs pdf [paper]   Build the PDF manual.
error: recipe `docs` failed with exit code 2

$ just docs pdf help now
Unexpected argument "now".

just docs pdf [paper]

Build a single PDF of the manual for offline reading or printing.

Pass a paper size such as `a4` or `letter`. Without one the PDF uses A4.
error: recipe `docs` failed with exit code 2
```

## 10. A menu that runs a command itself

The fields of a command at the top of a menu, above its first table, make
the menu run something under its own name. `just test` runs every suite and
`just test py` one of them. The menu's own command takes no `args` here,
because it has commands below it.

**Configuration**

```just
# Run the test suites.
[positional-arguments]
[script("just-more")]
test *args:
    recipe = "_run every suite"
    help = "Run every suite."

    [py]
    recipe = "_run pytest"
    args = "[args...]"
    help = "Run the Python tests."

    [js]
    recipe = "_run vitest"
    args = "[args...]"
    help = "Run the JavaScript tests."
```

**How it is shown**

```text
$ just
just <command> [arguments]

  just test  3 commands         Run the test suites.

Tools ──────────────────────────────────────────────────────────────────────────────────────────
  just help [command]           List every command, or explain one.
  just completions <fish|zsh>   Print or install shell completions.

$ just test help
just test [command] [arguments]
just test help <command|group>

  just test                Run every suite.
  just test py [args...]   Run the Python tests.
  just test js [args...]   Run the JavaScript tests.
```

**What works**

```text
$ just test
ran every suite

$ just test py
ran pytest

$ just test py -k login
ran pytest -k login

$ just test js --watch
ran vitest --watch
```

**What doesn't**

```text
$ just test fast
Unknown command "fast".

just test [command] [arguments]
just test help <command|group>

  just test                Run every suite.
  just test py [args...]   Run the Python tests.
  just test js [args...]   Run the JavaScript tests.
error: recipe `test` failed with exit code 2

$ just test --all
Unknown command "--all".

just test [command] [arguments]
just test help <command|group>

  just test                Run every suite.
  just test py [args...]   Run the Python tests.
  just test js [args...]   Run the JavaScript tests.
error: recipe `test` failed with exit code 2
```

## 11. Fixed words next to subcommands: flags

A command with commands below it takes no free arguments, because a word
after it could then be either. It can take fixed words, listed in `flags`.
Every other word after it has to be a command. This is the menu from the
step before with one more line.

**Configuration**

```just
# Run the test suites.
[positional-arguments]
[script("just-more")]
test *args:
    recipe = "_run every suite"
    flags = ["--all", "--fast"]
    help = "Run every suite."

    [py]
    recipe = "_run pytest"
    args = "[args...]"
    help = "Run the Python tests."

    [js]
    recipe = "_run vitest"
    args = "[args...]"
    help = "Run the JavaScript tests."
```

**How it is shown**

```text
$ just
just <command> [arguments]

  just test [--all] [--fast]  3 commands   Run the test suites.

Tools ──────────────────────────────────────────────────────────────────────────────────────────
  just help [command]                      List every command, or explain one.
  just completions <fish|zsh>              Print or install shell completions.

$ just test help
just test [command] [arguments]
just test help <command|group>

  just test [--all] [--fast]   Run every suite.
  just test py [args...]       Run the Python tests.
  just test js [args...]       Run the JavaScript tests.
```

**What works**

```text
$ just test
ran every suite

$ just test --all
ran every suite --all

$ just test --all --fast
ran every suite --all --fast

$ just test py --slow
ran pytest --slow
```

**What doesn't**

```text
$ just test --slow
Unknown command "--slow".

just test [command] [arguments]
just test help <command|group>

  just test [--all] [--fast]   Run every suite.
  just test py [args...]       Run the Python tests.
  just test js [args...]       Run the JavaScript tests.
error: recipe `test` failed with exit code 2

$ just test --all py
Unknown command "py".

just test [command] [arguments]
just test help <command|group>

  just test [--all] [--fast]   Run every suite.
  just test py [args...]       Run the Python tests.
  just test js [args...]       Run the JavaScript tests.
error: recipe `test` failed with exit code 2
```

## 12. A group that runs a command

A group can run a command under its own name the same way: give its table
the fields of a command next to the tables below it. The same rule applies.
It takes no free arguments, so the chapter has a command of its own, and a
chapter may be named like a command.

**Configuration**

```just
# Build and check the manual.
[positional-arguments]
[script("just-more")]
docs *args:
    [check]
    recipe = "_run check everything"
    help = "Run every check."

    [check.links]
    recipe = "_run check links"
    help = "Check all links."

    [check.chapter]
    recipe = "_run check chapter"
    args = "<name>"
    help = "Check one chapter."
```

**How it is shown**

```text
$ just docs
just docs <command> [arguments]
just docs help <command|group>

Check ──────────────────────────────────────────────────────────────────────────────────────────
  just docs check                  Run every check.
  just docs check links            Check all links.
  just docs check chapter <name>   Check one chapter.

$ just docs help check
just docs check [command] [arguments]

Check ──────────────────────────────────────────────────────────────────────────────────────────
  just docs check                  Run every check.
  just docs check links            Check all links.
  just docs check chapter <name>   Check one chapter.
```

**What works**

```text
$ just docs check
ran check everything

$ just docs check links
ran check links

$ just docs check chapter intro
ran check chapter intro

$ just docs check chapter links
ran check chapter links
```

**What doesn't**

```text
$ just docs check intro
Unknown command "check intro".

just docs <command> [arguments]
just docs help <command|group>

Check ──────────────────────────────────────────────────────────────────────────────────────────
  just docs check                  Run every check.
  just docs check links            Check all links.
  just docs check chapter <name>   Check one chapter.
error: recipe `docs` failed with exit code 2

$ just docs check chapter
Missing required argument <name>.

just docs check chapter <name>

Check one chapter.
error: recipe `docs` failed with exit code 2
```

## 13. Flags of a command without subcommands

On a command with nothing below it, `flags` are suggestions. They show up in
the usage and in the shell completions, and each one allows one more word.
The menu doesn't compare the words there, the recipe does.

**Configuration**

```just
# Build the manual.
[positional-arguments]
[script("just-more")]
docs *args:
    [export]
    recipe = "_run export"
    flags = ["dry", "verbose"]
    args = "<html|pdf>"
    help = "Export the manual."
```

**How it is shown**

```text
$ just docs
just docs <command> [arguments]
just docs help <command|group>

  just docs export [dry] [verbose] <html|pdf>   Export the manual.

$ just docs help export
just docs export [dry] [verbose] <html|pdf>

Export the manual.
```

**What works**

```text
$ just docs export pdf
ran export pdf

$ just docs export dry pdf
ran export dry pdf

$ just docs export dry verbose pdf
ran export dry verbose pdf
```

**What doesn't**

```text
$ just docs export
Missing required argument <html|pdf>.

just docs export [dry] [verbose] <html|pdf>

Export the manual.
error: recipe `docs` failed with exit code 2

$ just docs export dry verbose pdf now
Unexpected argument "now".

just docs export [dry] [verbose] <html|pdf>

Export the manual.
error: recipe `docs` failed with exit code 2
```

## 14. A shorthand for one command

`shorthand` is a regular expression. A single word after the menu that
matches it in full runs the command with that word as its argument.

**Configuration**

```just
# Run the test suites.
[positional-arguments]
[script("just-more")]
test *args:
    [js]
    recipe = "_run vitest"
    help = "Run the JavaScript tests."

    [py]
    recipe = "_run pytest"
    args = "[args...]"
    shorthand = '.+\.py'
    help = "Run the Python tests."
```

**How it is shown**

```text
$ just test
just test <command> [arguments]
just test help <command|group>

  just test js             Run the JavaScript tests.
  just test py [args...]   Run the Python tests.
```

**What works**

```text
$ just test tests/test_login.py
ran pytest tests/test_login.py

$ just test py tests/test_login.py
ran pytest tests/test_login.py
```

**What doesn't**

```text
$ just test tests/app.ts
Unknown command "tests/app.ts".

just test <command> [arguments]
just test help <command|group>

  just test js             Run the JavaScript tests.
  just test py [args...]   Run the Python tests.
error: recipe `test` failed with exit code 2

$ just test tests/a.py tests/b.py
Unknown command "tests/a.py tests/b.py".

just test <command> [arguments]
just test help <command|group>

  just test js             Run the JavaScript tests.
  just test py [args...]   Run the Python tests.
error: recipe `test` failed with exit code 2
```

## 15. Keep an old command name

When a recipe moves into a menu, an alias of `just` for the private recipe
keeps its old name working. Public aliases get a section of their own in the
listings.

**Configuration**

```just
# Run the tests.
[positional-arguments]
[script("just-more")]
test *args:
    [py]
    recipe = "_test_py"
    args = "[args...]"
    help = "Run the Python tests."

alias pytest := _test_py

[private]
[positional-arguments]
_test_py *args:
    @echo "pytest $*"
```

**How it is shown**

```text
$ just
just <command> [arguments]

  just test  1 command          Run the tests.

Aliases ────────────────────────────────────────────────────────────────────────────────────────
  just pytest [args...]

Tools ──────────────────────────────────────────────────────────────────────────────────────────
  just help [command]           List every command, or explain one.
  just completions <fish|zsh>   Print or install shell completions.
```

**What works**

```text
$ just pytest -k login
pytest -k login

$ just test py -k login
pytest -k login
```

## 16. Everything in one project

The settings mix freely. This project has ordinary recipes, three menus under
two headings, a menu and a group that run a command themselves, flags next
to subcommands, free arguments at the end of a path, a shorthand, nested
groups and labels.

**Configuration**

```just
# Compile the project.
build:
    @echo "Building"

# Check formatting and style.
lint:
    @echo "Linting"

# Run the test suites.
[group("Development")]
[positional-arguments]
[script("just-more")]
test *args:
    recipe = "_run every suite"
    flags = ["--all", "--fast"]
    help = "Run every suite."

    [py]
    recipe = "_run pytest"
    args = "[args...]"
    shorthand = '.+\.py'
    help = "Run the Python tests."

    [js]
    recipe = "_run vitest"
    args = "[args...]"
    help = "Run the JavaScript tests."

    [report.coverage]
    recipe = "_run coverage html"
    help = "Show which lines the tests ran."

# Build and check the manual.
[group("Development")]
[positional-arguments]
[script("just-more")]
docs *args:
    [build.html]
    recipe = "_run render html"
    help = "Build the HTML manual."

    [build.pdf]
    recipe = "_run render pdf"
    args = "[paper]"
    help = "Build the PDF manual."

    [check]
    recipe = "_run check everything"
    help = "Run every check."

    [check.links]
    recipe = "_run check links"
    help = "Check all links."

    [check.chapter]
    recipe = "_run check chapter"
    args = "<name>"
    help = "Check one chapter."

# Operate the cloud setup.
[group("Maintenance")]
[positional-arguments]
[script("just-more")]
ops *args:
    label = "Operations"

    [status]
    recipe = "_run status"
    help = "Show the state of all apps."

    [deploy]
    recipe = "_run deploy"
    flags = ["dry"]
    args = "<staging|production>"
    help = "Ship a release."

    [AWS.templates]
    recipe = "_run templates"
    help = "Compile the CloudFormation templates."

    [AWS.data]
    label = "Data stores"

    [AWS.data.sync]
    recipe = "_run sync"
    args = "[app]"
    help = "Copy the data from another app."
```

**How it is shown**

```text
$ just
just <command> [arguments]

  just build                               Compile the project.
  just lint                                Check formatting and style.

Development ────────────────────────────────────────────────────────────────────────────────────
  just test [--all] [--fast]  4 commands   Run the test suites.
  just docs                   5 commands   Build and check the manual.

Maintenance ────────────────────────────────────────────────────────────────────────────────────
  just ops                    4 commands   Operate the cloud setup.

Tools ──────────────────────────────────────────────────────────────────────────────────────────
  just help [command]                      List every command, or explain one.
  just completions <fish|zsh>              Print or install shell completions.

$ just help
just <command> [arguments]

  just build                                     Compile the project.
  just lint                                      Check formatting and style.

Development ────────────────────────────────────────────────────────────────────────────────────

  Test
    just test [--all] [--fast]                   Run every suite.
    just test py [args...]                       Run the Python tests.
    just test js [args...]                       Run the JavaScript tests.

  Test › Report
    just test report coverage                    Show which lines the tests ran.

  Docs › Build
    just docs build html                         Build the HTML manual.
    just docs build pdf [paper]                  Build the PDF manual.

  Docs › Check
    just docs check                              Run every check.
    just docs check links                        Check all links.
    just docs check chapter <name>               Check one chapter.

Maintenance ────────────────────────────────────────────────────────────────────────────────────

  Operations
    just ops status                              Show the state of all apps.
    just ops deploy [dry] <staging|production>   Ship a release.

  Operations › AWS
    just ops aws templates                       Compile the CloudFormation templates.

  Operations › AWS › Data stores
    just ops aws data sync [app]                 Copy the data from another app.

Tools ──────────────────────────────────────────────────────────────────────────────────────────
  just help [command]                            List every command, or explain one.
  just completions <fish|zsh>                    Print or install shell completions.

$ just default --tree
just
├── just build  Compile the project.
├── just lint  Check formatting and style.
├── Development
│   ├── just test [--all] [--fast]
│   │   ├── py [args...]
│   │   ├── js [args...]
│   │   └── report coverage
│   └── just docs
│       ├── build
│       │   ├── html
│       │   └── pdf [paper]
│       ├── check
│       ├── check links
│       └── check chapter <name>
└── Maintenance
    └── just ops
        ├── status
        ├── deploy [dry] <staging|production>
        └── aws
            ├── templates
            └── data sync [app]

$ just test help
just test [command] [arguments]
just test help <command|group>

  just test [--all] [--fast]   Run every suite.
  just test py [args...]       Run the Python tests.
  just test js [args...]       Run the JavaScript tests.

Report ─────────────────────────────────────────────────────────────────────────────────────────
  just test report coverage    Show which lines the tests ran.

$ just docs help check
just docs check [command] [arguments]

Check ──────────────────────────────────────────────────────────────────────────────────────────
  just docs check                  Run every check.
  just docs check links            Check all links.
  just docs check chapter <name>   Check one chapter.

$ just help ops aws
just ops aws <command> [arguments]

AWS ────────────────────────────────────────────────────────────────────────────────────────────
  just ops aws templates         Compile the CloudFormation templates.

AWS › Data stores ──────────────────────────────────────────────────────────────────────────────
  just ops aws data sync [app]   Copy the data from another app.
```

**What works**

```text
$ just test
ran every suite

$ just test --fast
ran every suite --fast

$ just test py -k login -x
ran pytest -k login -x

$ just test tests/test_login.py
ran pytest tests/test_login.py

$ just test report
just test report <command> [arguments]

Report ─────────────────────────────────────────────────────────────────────────────────────────
  just test report coverage   Show which lines the tests ran.

$ just test report coverage
ran coverage html

$ just docs build pdf letter
ran render pdf letter

$ just docs check
ran check everything

$ just docs check chapter links
ran check chapter links

$ just ops deploy dry production
ran deploy dry production

$ just ops aws data sync app2
ran sync app2
```

**What doesn't**

```text
$ just test login
Unknown command "login".

just test [command] [arguments]
just test help <command|group>

  just test [--all] [--fast]   Run every suite.
  just test py [args...]       Run the Python tests.
  just test js [args...]       Run the JavaScript tests.

Report ─────────────────────────────────────────────────────────────────────────────────────────
  just test report coverage    Show which lines the tests ran.
error: recipe `test` failed with exit code 2

$ just test report coverage --open
Unexpected argument "--open".

just test report coverage

Show which lines the tests ran.
error: recipe `test` failed with exit code 2

$ just docs check intro
Unknown command "check intro".

just docs <command> [arguments]
just docs help <command|group>

Build ──────────────────────────────────────────────────────────────────────────────────────────
  just docs build html             Build the HTML manual.
  just docs build pdf [paper]      Build the PDF manual.

Check ──────────────────────────────────────────────────────────────────────────────────────────
  just docs check                  Run every check.
  just docs check links            Check all links.
  just docs check chapter <name>   Check one chapter.
error: recipe `docs` failed with exit code 2

$ just docs build pdf a4 extra
Unexpected argument "extra".

just docs build pdf [paper]

Build the PDF manual.
error: recipe `docs` failed with exit code 2

$ just ops deploy
Missing required argument <staging|production>.

just ops deploy [dry] <staging|production>

Ship a release.
error: recipe `ops` failed with exit code 2

$ just ops aws sync
Unknown command "aws sync".

just ops <command> [arguments]
just ops help <command|group>

  just ops status                              Show the state of all apps.
  just ops deploy [dry] <staging|production>   Ship a release.

AWS ────────────────────────────────────────────────────────────────────────────────────────────
  just ops aws templates                       Compile the CloudFormation templates.

AWS › Data stores ──────────────────────────────────────────────────────────────────────────────
  just ops aws data sync [app]                 Copy the data from another app.
error: recipe `ops` failed with exit code 2
```

## 17. Menus that don't load

Some menus are refused as a whole, whatever is called. The message names
the way out.

### Free arguments and commands below

A word after `check` could be an argument or `links`.

```just
# A broken menu.
[positional-arguments]
[script("just-more")]
x *args:
    [check]
    recipe = "_run check"
    args = "<chapter>"
    help = "Check a chapter."

    [check.links]
    recipe = "_run links"
    help = "Check all links."
```

```text
$ just x check links
check takes arguments and has commands below it, so a word after it could be either. Give the arguments a command of their own, or list fixed words in flags.
error: recipe `x` failed with exit code 1
```

### Free arguments of the menu itself next to commands

The same rule for the command at the top of a menu.

```just
# A broken menu.
[positional-arguments]
[script("just-more")]
x *args:
    recipe = "_run pytest"
    args = "[args...]"
    help = "Run the tests."

    [py]
    recipe = "_run pytest python"
    help = "Run the Python tests."
```

```text
$ just x py
The menu's own command takes arguments and has commands below it, so a word after it could be either. Give the arguments a command of their own, or list fixed words in flags.
error: recipe `x` failed with exit code 1
```

### A flag named like a command below

Then the word would again be either.

```just
# A broken menu.
[positional-arguments]
[script("just-more")]
x *args:
    recipe = "_run every suite"
    flags = ["py"]
    help = "Run every suite."

    [py]
    recipe = "_run pytest"
    help = "Run the Python tests."
```

```text
$ just x py
The menu's own command has the flag "py", which is also a command below it.
error: recipe `x` failed with exit code 1
```

### A name with a space

A name is one word, like the name of a recipe.

```just
# A broken menu.
[positional-arguments]
[script("just-more")]
x *args:
    [build."build pdf"]
    recipe = "_run render pdf"
    help = "Build the PDF manual."
```

```text
$ just x
"build pdf" holds a space. Give each word its own table, as in [build.pdf]. For a heading with spaces, name the group with one word and set its label.
error: recipe `x` failed with exit code 1
```

### An empty name

It was the way to give a menu its own command before the fields moved to the top.

```just
# A broken menu.
[positional-arguments]
[script("just-more")]
x *args:
    [""]
    recipe = "_run every suite"
    help = "Run every suite."
```

```text
$ just x
A table needs a name. Put the fields of the menu's own command at the top of the menu, above the first table.
error: recipe `x` failed with exit code 1
```

### A table without a recipe

A table that holds no other table is a command and needs its fields.

```just
# A broken menu.
[positional-arguments]
[script("just-more")]
x *args:
    [pdf]
    help = "Build the PDF manual."
```

```text
$ just x
pdf: missing field `recipe`
error: recipe `x` failed with exit code 1
```

### A menu in the default recipe

The default recipe once held the headings. They are groups of `just` now.

```just
[default]
[private]
[positional-arguments]
[script("just-more", "--overview")]
default *args:
    [Development.docs]
    help = "Build the manual."
```

```text
$ just
The default recipe no longer holds a menu. Leave its body empty and put [group("Name")] above each recipe that belongs under a heading.
error: recipe `default` failed with exit code 1
```
