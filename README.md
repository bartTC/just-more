# just-more

Turn a [just](https://just.systems/) recipe into a menu of nested commands
with grouped help and tab completion for Fish and Zsh.

![just with the compact overview](https://raw.githubusercontent.com/bartTC/just-more/main/website/images/just-more-overview.png)

![just help with the expanded listing](https://raw.githubusercontent.com/bartTC/just-more/main/website/images/just-more.png)

## Installation

Install [just](https://just.systems/) 1.60.0 or later and make sure it is on
your PATH. Then install `just-more` from PyPI.

```sh
pip install just-more
just-more --version
# just-more 0.7.0
```

If you use [uv](https://docs.astral.sh/uv/), run `uv tool install just-more`
instead. The package includes prebuilt binaries for both ARM64 and x86-64
on macOS and Linux (manylinux). You don't need Rust on these platforms.

You can also skip the installation and let `uvx` fetch `just-more` on demand.
Write `[script("uvx", "just-more")]` wherever this guide shows
`[script("just-more")]`, or `[script("uvx", "just-more@0.7.0")]` to pin a
version. In a project that uses uv anyway, this is the better choice: nobody
installs anything, and the pinned version is the same for everyone. `uvx`
starts first on each call, which is not noticeable.

See the [changelog](https://github.com/bartTC/just-more/blob/main/CHANGELOG.md)
for release notes.

### Set up with a coding agent

Alternatively, let a coding agent such as Claude Code or Codex do the
installation and move your recipes into menus. Open a terminal in your
project directory, start the agent, and paste the
[setup prompt](https://github.com/bartTC/just-more/blob/main/PROMPT.md).
If your agent can fetch web pages, this line is enough:

```text
Fetch https://raw.githubusercontent.com/bartTC/just-more/main/PROMPT.md and follow it.
```

The agent checks your tools and suggests how to group your recipes. It waits
for your approval before installing anything or editing files.

## Usage

This section walks through one example project. For every setting of a menu
on its own, with the calls that work and those that don't, see
[CONFIGURATION.md](CONFIGURATION.md).

### What the example contains

Save the [example Justfile](https://raw.githubusercontent.com/bartTC/just-more/main/example/Justfile) as `Justfile` in an empty
directory and run `just default --tree` there. The ordinary recipes appear first.
`docs` follows under **Development**, and `deploy` and `ops` under
**Operations**. Each of the three has its own subcommands.
The example only prints what it would do.

```text
just
├── just build  Compile the project.
├── just clean  Remove build artifacts.
├── just links  Check the project links.
├── just test  Run the tests.
├── Development
│   └── just docs
│       ├── build
│       │   ├── html
│       │   └── pdf
│       └── check
│           ├── chapter <name>
│           └── links
└── Operations
    ├── just deploy
    │   ├── status
    │   ├── staging
    │   └── production
    │       ├── status
    │       ├── prepare
    │       └── publish
    └── just ops
        ├── status
        └── aws
            ├── templates
            └── data sync [app]
```

`just links` and `just docs check links` are independent commands. The first
is a regular recipe and the second belongs to the manual. Run
`just deploy help production` to see only the three production commands.

### Start with ordinary recipes

You can adopt `just-more` one menu at a time. Leave existing recipes in
place. The blocks in this and the next two sections go in the same Justfile. With these
blocks alone, typing `just` runs the first recipe, `build`.

```just
# Compile the project.
build:
    @echo "Building project"

# Remove build artifacts.
clean:
    @echo "Cleaning project"

# Check the project links.
links:
    @echo "Checking project links"

# Run the tests.
test:
    @echo "Running tests"
```

`just links` runs the shell command directly. Its comment supplies the
description in both `just --list` and the `just-more` overview.

### Add a menu

```just
# Build and check the manual.
[group("Development")]
[positional-arguments]
[script("just-more")]
docs *args:
    [build.html]
    recipe = "_render html"
    help = "Build the HTML manual."

    [build.pdf]
    recipe = "_render pdf"
    help = "Build the PDF manual."
    long_help = """
    Build a single PDF of the manual for offline reading or printing.

    To check for broken links first, run `just docs check links`.
    """

    [check.chapter]
    recipe = "_check"
    args = "<name>"
    help = "Check a chapter by name."

    [check.links]
    recipe = "_links"
    help = "Check all links in the manual."
```

The menu runs private recipes. The example keeps them at the end of the
Justfile, below everything `just` lists:

```just
# A leading `_` hides the recipe from `just --list`.
# You can still run `just _render pdf` directly.
_render format:
    @echo "Rendering {{format}}"

[positional-arguments]
_check chapter:
    @printf 'Checking %s\n' "$1"

_links:
    @echo "Checking links"
```

Follow `just docs build pdf` through the example.

1. **Enter the menu.** `docs *args:` accepts zero or more arguments.
   `[script("just-more")]` tells `just` to write the recipe body to a temporary
   file and pass its path to `just-more`. With `[positional-arguments]`, the
   words `build` and `pdf` follow the path as separate arguments.
2. **Find the command.** Each part of a table's name is one word of the
   command, typed in lowercase. `[build.pdf]` is `build pdf`, and `Build`
   is also the heading the two build commands share in the help.
   `[group("Development")]` above the recipe is Just's own attribute. It
   names the heading that `docs` is listed under and is never typed.
3. **Run the recipe.** `recipe = "_render pdf"` tells `just-more` to run
   `just -- _render pdf`. The `_render` recipe receives `pdf` as its `format`
   parameter and prints `Rendering pdf`. Menu entries can call both private
   and public recipes.

With no arguments, `just docs` lists its commands by group. To read about one command,
put the word `help` in front of its path. Both calls show the same PDF
description without running the recipe. The second one needs the `help`
recipe from [the default recipe](#add-a-default-recipe) below.

```sh
just docs help build pdf
just help docs build pdf
```

`help` is the only word a menu keeps for itself, and only as its first word.
Everything after a command goes to the recipe unchanged, so a tool behind a
menu keeps its own `help`, `-h` and `--help`. A flag counts as an argument
like any other word, so the command has to declare it in `args`.

| Call | Result |
| --- | --- |
| `just docs help check` | The menu lists the commands of `check`. |
| `just docs check chapter help` | Runs the recipe with the chapter `help`. |
| `just docs check chapter -h` | Runs the recipe with the chapter `-h`. |
| `just docs build pdf -h` | Fails with `Unexpected argument "-h".`, because the command declares no arguments. |
| `just docs -h` | Fails, because the menu has no command `-h`. |

### Extend one branch

Add this second menu anywhere in the Justfile. Only `production` has
subcommands. `just deploy staging` runs immediately. The same word can
name a command on two levels: `just deploy status` covers every
environment and `just deploy production status` only production.

```just
# Preview a deployment.
[group("Operations")]
[positional-arguments]
[script("just-more")]
deploy *args:
    [status]
    recipe = "_deploy status all"
    help = "Show which release runs where."

    [staging]
    recipe = "_deploy release staging"
    help = "Deploy to staging."

    [production.status]
    recipe = "_deploy status production"
    help = "Show the production release."

    [production.prepare]
    recipe = "_deploy prepare production"
    help = "Prepare the production release."

    [production.publish]
    recipe = "_deploy publish production"
    help = "Publish the production release."
```

Its private recipe:

```just
[positional-arguments]
_deploy action environment:
    @echo "Running deploy $1 for $2"
```

### Add a default recipe

To get both listings in the screenshots, the compact overview from `just` and
the expanded listing from `just help`, add this block to your
Justfile. If the Justfile already has a `default` or `help` recipe that only lists the
recipes, as `just --list` does, the block replaces it.

If bare `just` runs a task for you today and you want to keep that, give the
task's recipe a name other than `default`, put `[default]` on it and remove
that line from the block. just-more needs the recipe named `default`, but
`just` doesn't have to run it: `just help` and `just help docs build pdf`
work either way.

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

The `default` recipe has no body. Everything the listings show comes from
the recipes themselves:

| What you see | Where it comes from |
| --- | --- |
| Heading, such as `Operations` | `[group("Operations")]` above the recipe. A recipe without it is listed first, without a heading. |
| Description | The comment above the recipe. |
| Order | The order of the recipes in the Justfile. |

`[group]` is Just's own attribute, so `just --list` shows the same headings.
It works on a menu and on an ordinary recipe alike. If a recipe has several
groups, the first one counts.

Run `just` for a compact overview with one line for each menu. Run
`just help` to list every public command with its arguments and a short
description, and `just help docs build pdf` to read about a single command. Run `just default --tree` for the tree shown above. You can
[choose another listing for bare `just`](#configure-what-bare-just-shows).

All three views and shell completions read `just --dump --dump-format json`,
and `just --summary --unsorted` for the order of the recipes and the public
paths of native modules. Keep menu
bodies as literal TOML so they can be read without running the recipes.

### Split a large Justfile by menu

When you find yourself scrolling past unrelated recipes to edit a menu,
give each menu its own file. Just's `import` lets you move recipes without
changing how you call them. You can start with one menu and leave the
rest in the root Justfile.

Try splitting the [example Justfile](https://raw.githubusercontent.com/bartTC/just-more/main/example/Justfile)
into three files.

```text
Justfile
Just/
├── Justfile.docs
└── Justfile.deploy
```

1. Move the [docs menu](#add-a-menu) and its helpers `_render`, `_check`
   and `_links` into `Just/Justfile.docs`. Include the comment and attributes
   above `docs *args:`.
2. Move the [deploy menu](#extend-one-branch) and `_deploy` into
   `Just/Justfile.deploy` the same way.
3. Keep the default recipe, `help`, `completions` and the ordinary recipes
   in the root Justfile. Add these lines at the end.

```justfile
import 'Just/Justfile.docs'
import 'Just/Justfile.deploy'
```

Imported files share the root Justfile's namespace. Keep shared variables
and helpers in the root file. If two menus each need their own build
recipe, use distinct names like `_docs_build` and `_website_build` and
point each menu's `recipe` field at the right one.

Run `just default --tree` to check that both menus still appear in the tree. Try
`just docs build pdf` and `just deploy help production` from the project root.
The directory and file names add no words to either command. Use a
[native module](#menus-in-native-modules) when you want an extra command
prefix.

### Menus in native modules

For a menu in a Just module, help includes the module path. For example,
`just api docs help build pdf` shows `just api docs build pdf`. If multiple
modules define identical menus with the same name, add
`export JUST_MORE_MODULE := module_path()` to each module's Justfile to
identify the active one. This also skips the lookup during help requests.

## Configure what bare `just` shows

Choose a view on the `default *args:` recipe. Try each one in the project
directory before editing the Justfile.

| Preview | What you see |
| --- | --- |
| `just-more --expanded` (default) | Full commands under the headings of the overview and grouped by menu, with arguments and short descriptions. |
| `just-more --overview` | Top-level summaries with command counts for menus and modules. |
| `just-more --tree` | A compact tree of command paths and arguments. |

The compact overview counts each runnable command once,
including nested commands. For example, `docs check chapter` and `docs check links`
both count. Group headings are excluded.

The default is `[script("just-more")]`, equivalent to
`[script("just-more", "--expanded")]`. For a shorter listing, change only
the script attribute on the default recipe to `[script("just-more", "--overview")]`,
as the example does.
Use `[script("just-more", "--tree")]` for the tree.

To override the setting once, run `just default --expanded`,
`just default --overview` or `just default --tree`. The example's
`just help` always shows the expanded listing. `just docs` still lists just the docs
commands, and `just --list` uses Just's own formatting.

## Menu configuration

Each table with a `recipe` defines one command, and each part of the table's
name is one word of it: `[build.pdf]` is `build pdf`. A command can also
stand [outside any group, and groups can nest](#group-commands-or-leave-them-ungrouped).
Groups appear in declaration order. A name is a single word without spaces.
A command either takes arguments or has commands below it, so a word is
never both. [CONFIGURATION.md](CONFIGURATION.md) shows every setting step by
step, with the calls that work and those that don't. Any remaining
arguments follow the fixed arguments in `recipe`, preserving quoted values
such as `"Getting started"` as a single argument.

| Field | Meaning |
| --- | --- |
| `recipe` | Target recipe and any fixed arguments, e.g. `"_render pdf"`. |
| `help` | Short description for menus and shell completions. Keep it to one line, preferably 80 characters at most. |
| `long_help` | Optional detailed text for `help`, of any length and with several paragraphs if needed. Falls back to `help` if missing or blank. |
| `args` | Optional usage text. Use `<required>`, `[optional]`, `<values...>` (one or more) or `[values...]` (zero or more). |
| `flags` | Optional fixed words, e.g. `["--all", "fast"]`. On a command with commands below it, they are the only words it takes besides those commands. On any other command they are suggestions, and each allows one more word. |
| `shorthand` | Optional regular expression matching a single argument as an alias. |

The menu checks argument counts. If an argument is missing or unexpected,
`just-more` identifies it and shows help for that command. Target recipes
validate the values. Words that start with `-`, such as `--verbose` or `-h`,
count like any other word.
Detailed help preserves paragraphs and wraps at 80 columns or the terminal
width, whichever is smaller. If the command also has subcommands, only the
requested command expands. Its children keep their short descriptions.
`just docs help check` lists the commands of the group `Check`.

Two fields can stand at the top of a menu, above its first table:

| Field | Meaning |
| --- | --- |
| `label` | Optional heading for the menu in `just help`, such as `"Database"` for a recipe named `db`. Without it, the heading is the recipe's name with a capital letter. A group takes a `label` in its own table the same way: `[aws]` with `label = "AWS & Azure"` is typed `aws` and shown under that heading. |
| `recipe`, `help` and the other command fields | The command [the menu runs itself](#let-a-menu-run-a-command-itself). |

### Group commands or leave them ungrouped

A table that holds a command's fields is a command. A table that holds other
tables is a group. A group is a word of its commands and their heading in the
help, so a menu can mix three forms:

- `[status]` is a command without a group: `just ops status`. Use it for a
  small menu where a heading would only repeat the menu's name.
- `[AWS.templates]` is `just ops aws templates` under the heading `AWS`.
- `[AWS.data.sync]` nests the group `Data` in `AWS`:
  `just ops aws data sync`. Groups can nest to any depth.

Write a group the way you type it. Its heading is the name with a capital
letter: `[data]` is shown as `Data`. A name that has a capital letter
already, such as `AWS` or `iOS`, is shown as it is written and still typed
in lowercase. For any other heading, such as one with spaces, give the group
a `label`.

```just
# Operate the cloud setup.
[group("Operations")]
[positional-arguments]
[script("just-more")]
ops *args:
    [status]
    recipe = "_ops status"
    help = "Show the state of all apps."

    [AWS.templates]
    recipe = "_ops templates"
    help = "Compile the CloudFormation templates."

    [AWS.data.sync]
    recipe = "_ops sync"
    args = "[app]"
    help = "Copy the data from another app."
```

Its private recipe:

```just
[positional-arguments]
_ops *args:
    @echo "Running ops $@"
```

```text
$ just ops
just ops <command> [arguments]
just ops help <command|group>

  just ops status                Show the state of all apps.

AWS ────────────────────────────────────────────────────────────────────────────
  just ops aws templates         Compile the CloudFormation templates.

AWS › Data ─────────────────────────────────────────────────────────────────────
  just ops aws data sync [app]   Copy the data from another app.
```

Commands without a group come first. A nested group gets one heading with
its whole path, and the tree in `just default --tree` shows the nesting. A group that
only holds other groups gets no heading of its own.

`just ops help aws` lists the commands of a group, together with those of
its nested groups, and `just ops help aws data` only the nested one.

A group can run a command under its own name as well. Give its table the
fields of a command next to the tables below it: `[check]` with a `recipe`
above `[check.links]` makes both `just docs check` and
`just docs check links` work. Such a command takes no `args`, because a
word after it could then be an argument or a command. In the example the
chapter has a command of its own, `just docs check chapter intro`.

### Let a menu run a command itself

The fields of a command at the top of a menu, above its first table, name
the recipe that the menu runs when no other command matches. Use it for a
recipe that takes no arguments. `just` reads every further word as another recipe, so
with a plain `test` recipe, `just test docs` runs the tests and then `docs`.
As a menu, `test` rejects the extra word with status 2.

```justfile
# Run every test.
[positional-arguments]
[script("just-more")]
test *args:
    recipe = "_test"
    help = "Run every test."

_test:
    @echo "Running every test"
```

```text
$ just test docs
Unexpected argument "docs".

just test

Run every test.
```

A menu with only this command is listed like an ordinary recipe, as
`just test` without arguments. Next to other commands it makes the menu a
runnable parent: `just test` runs every suite next to `just test py`. Such a
parent declares no `args`, and just-more refuses a menu where it does. Its
`flags` list the fixed words it takes, such as `flags = ["--all"]` for
`just test --all`. Every other word after it has to be a command, and free
arguments go to a command of their own, such as `just test py -k login`.

### Keep an old command name

When a recipe moves into a menu, scripts, documentation and habits may still
use its old name. A `just` alias for the private recipe keeps that name
working next to the menu command.

```justfile
# Run the tests.
[positional-arguments]
[script("just-more")]
test *args:
    [py]
    recipe = "_test_py"
    args = "[args...]"
    help = "Run the Python tests."

alias pytest := _test_py

# Run the Python tests.
[private]
[positional-arguments]
_test_py *args:
    @printf 'pytest %s\n' "$@"
```

`just pytest -k name` and `just test py -k name` run the same recipe with the
same arguments. That includes `-h`: both `just pytest -h` and
`just test py -h` pass it on to pytest. `just test help py` shows the
menu's help.

The listings show public aliases in their own `Aliases` section. To keep an
alias working but out of the listings, put `[private]` above it.

## Shell completions

The `completions` recipe above reads the same commands as `just help`. If you
keep your own recipes, substitute `just-more --completions` for
`just completions` in the commands below.

- In Fish, run `just completions fish | source` for the current project.
- For automatic Fish completion across projects, run
  `just completions fish --install` and open a new session. Run it again
  after upgrading just-more. `just completions fish --uninstall` removes it.
  A `just.fish` that just-more didn't write stays untouched.
- In Zsh, run `source <(just completions zsh)` after `compinit`.

## Performance

On an Apple M3 Max, `just docs` displayed the example menu in **8.7 ms**.
Calling the Rust executable directly with the same menu took **5.0 ms**.
Both measurements include looking up the menu’s module path in the Justfile.

| What the benchmark runs | Median |
| --- | ---: |
| `just-more` reading the prepared `docs` menu | 5.0 ms |
| `just` discovering recipes and showing the compact overview | 8.8 ms |
| `just docs` | 8.7 ms |
| `just docs help build pdf` | 8.7 ms |
| `just help` showing the expanded listing | 14.5 ms |
| `just _render pdf` directly | 5.6 ms |
| `just docs build pdf` through the menu | 11.0 ms |

The last two commands both print `Rendering pdf`. Going through the menu
added about 5.4 ms, including the second invocation of `just`.

Run `just bench` with [hyperfine](https://github.com/sharkdp/hyperfine) and
`jq` installed. These numbers come from the [example Justfile](https://raw.githubusercontent.com/bartTC/just-more/main/example/Justfile)
on macOS 27.3 with `just` 1.60.0 and a release build of `just-more`.
Each median covers 100 fresh processes after five warmups. Output went to
`/dev/null` with color disabled and a width of 112 columns. Compilation and
terminal rendering are outside the timed runs.

## Development

### Run the example from source

With Rust and `just` on your PATH, run these commands from the repository
root. `just demo` builds the CLI and runs the example with that binary.

```sh
just demo
just demo help
just demo links
just demo deploy help production
just demo deploy production prepare
just demo docs
just demo docs help build
just demo help docs build pdf
just demo docs build pdf
just demo docs check chapter "Getting started"
```

### Build and test

Run `just test` for integration tests and `just lint` for formatting and Clippy.
`just wheel` packages the native executable with Maturin in `dist/`.
The implementation uses Unix process APIs.

The integration tests require `just` and the Unix `script` utility. Install
Fish and Zsh to run both shell checks. The nested fixture exercises help and
dispatch through six command words, including runnable parents and siblings
such as `blue` and `blueberry`.

To check Rust coverage, install the LLVM tools once and run:

```sh
rustup component add llvm-tools-preview
cargo install cargo-llvm-cov --locked --root ./target/coverage-tools
just coverage
```

The check fails on any uncovered Rust source line or function. LLVM also
reports region coverage separately. The shell templates run in integration
tests and are outside the Rust instrumentation.

## License

MIT. See [LICENSE](https://github.com/bartTC/just-more/blob/main/LICENSE).
