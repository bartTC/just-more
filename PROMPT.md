# Set up just-more in this project

Follow this repository's instructions and use my language for our conversation.
Match the project's language and style in recipes, help text and documentation.
Work in the current checkout, preserve existing edits, and leave Git operations
such as creating branches or worktrees, staging and committing to me.

First inspect the project, then show me one concrete proposal. Wait for my
explicit approval before installing or upgrading tools or editing files. Once
approved, implement the agreed changes and verify them.

## 1. Inspect the project

- Check the OS, PATH, project tool configuration and available package managers.
  Check `just --version` and `just-more --version` if available. just-more
  requires just 1.60.0 or later. Reuse compatible installations. Distinguish a
  missing tool from a PATH problem.
- Consult the
  [just-more README](https://github.com/bartTC/just-more/blob/main/README.md),
  the
  [example Justfile](https://github.com/bartTC/just-more/blob/main/example/Justfile)
  and [CONFIGURATION.md](https://github.com/bartTC/just-more/blob/main/CONFIGURATION.md).
  The last one shows every setting of a menu step by step, with the calls
  that work and those that don't. Read it before you design a menu.
  Prefer local documentation matching the version you plan to use when available.
- Read the project's Justfile, its imports, optional local overrides and native
  modules. If just is available, use `just --dump --dump-format json` and
  `just --summary` to cross-check the inventory. Keep local secrets out of the
  report. If just is missing, start with the source files and verify the inventory
  after installation.
- Identify the current default behavior, public recipes, aliases, arguments,
  dependencies, private helpers, groups and existing menus. Look for callers in
  CI, scripts, documentation, hooks and other recipes, including calls that chain
  multiple recipes. Don't execute project tasks during discovery.
- If there is no Justfile, propose a small one based on commands documented or
  configured in the project. If just-more is already configured, suggest only
  useful gaps or improvements. A recommendation to keep the current layout is
  fine.

## 2. Propose a command layout and stop

- Decide how the menus call just-more, and say which you recommend and why.
  The choice is about what the project depends on, not about speed:
  - If the project already uses uv, for example with a `uv.lock`, `uv run`
    in its recipes or uv in its setup instructions, recommend
    `[script("uvx", "just-more@<version>")]` with the current version. Nobody
    installs anything, and the Justfile pins the version, so everyone runs
    the same one and the project decides when to move to a release that
    changes its menus.
  - Otherwise recommend plain `[script("just-more")]` with an installation.
    `uvx` would only trade one dependency for another there.
  Name the other option in one sentence and ask for my choice with the
  approval. The examples in this prompt show the plain form. Write the form I
  chose wherever they show `[script("just-more")]`, on the `default` recipe
  as well.
- Work out the exact installation commands for missing or incompatible tools.
  If nothing needs installing, one line saying so is enough. Follow project
  conventions. Where just-more has to be installed, prefer
  `uv tool install just-more` if uv is available, or `pip install just-more` in
  a suitable environment. Avoid unrelated upgrades and shell configuration
  changes.
- Show the proposal in your reply in this conversation, where I read it and
  answer. Don't move it into a plan file, a sidebar or another document. It is
  a question to me and not a work plan.
- Keep the proposal short. I want to compare before and after at a glance, so
  put the command layout first and use code blocks and tables for it. Don't
  describe the layout in running text or in one long list. Give each part its
  own heading with a horizontal rule above it, so the parts are easy to tell
  apart. Show these parts in this order:
  1. **Before.** The public commands as `just --list` shows them today, with
     their groups and descriptions. Shorten a long listing, but keep it
     recognizable.
  2. **After.** Every public command after the change, as `just help` will
     print it. Each line has the full command as I would type it, its arguments
     and its short help. Copy the layout of this sample exactly and replace only
     the commands: the first line, the indentation, the blank lines, the
     headings with their rule, the menu names below them and the aligned help
     column.

     ```text
     just <command> [arguments]

       just build                         Compile the project.
       just test                          Run the tests.

     Development ────────────────────────────────────────────────────────────────────

       Docs › Build
         just docs build html             Build the HTML manual.
         just docs build pdf              Build the PDF manual.

       Docs › Check
         just docs check chapter <name>   Check a chapter by name.
         just docs check links            Check all links in the manual.

     Operations ─────────────────────────────────────────────────────────────────────

       Ops
         just ops status                  Show the state of all apps.

       Ops › AWS
         just ops aws templates           Compile the CloudFormation templates.

       Ops › AWS › Data
         just ops aws data sync [app]     Copy the data from another app.

     Tools ──────────────────────────────────────────────────────────────────────────
       just help [command]                List every command, or explain one.
     ```

     The top-level commands come first, then one section per heading of the
     overview, then `Tools` with `just help`. A menu is named below its heading,
     indented two spaces, and a group of the menu follows the name after `›`.
     Their commands are indented four spaces. Mark a new command with a `+` in the first column of its line.
     Below the listing, say in one line what bare `just` and `just help` will
     show and how many lines the listing has. If bare `just` will show the
     compact overview, print that overview below the listing as well, as
     `just-more --overview` will print it: the top-level commands, then the
     headings with one line per menu, its number of commands and its summary.
  3. **Old to new.** A table with one row per renamed or removed command, ordered
     by menu. Sum up the unchanged commands in one line.
  4. **Decisions.** A few lines on what I have to decide or do myself: tools to
     install, breaking changes for callers outside the repository, and risks
     that change how I'd answer.
- Leave everything else out of the proposal: inspection findings, the list of
  files and callers, the wording of detailed help and the verification steps.
  I'll ask if I want to see them.
- Group related tasks by application or workflow. Prefer short paths. Keep
  genuinely project-wide commands at the top level. For example, `just test`
  makes sense there if it runs the whole project's tests.
- Inside a menu, every part of a table's name is a word I type. Write it in
  lowercase: `[build.pdf]` is `just docs build pdf` under the heading
  `Build`. Keep capitals only where the heading needs them, as in
  `[AWS.templates]` for `just ops aws templates` under `AWS`. For a heading
  with spaces or another word, set `label` in the group's table. So use a group only where the extra word
  makes the command clearer. Leave the commands of a small menu ungrouped, as
  in `[load]`. A group must say something the menu name doesn't, so no
  `Dependencies` group in a `deps` menu. Group a larger menu by what the
  commands act on, as in `[build.html]` and `[build.pdf]`. Nest groups, as
  in `[AWS.data.sync]`, only if one level isn't enough. A name is a single
  word without spaces. See steps 4 and 5 of
  [CONFIGURATION.md](https://github.com/bartTC/just-more/blob/main/CONFIGURATION.md).
- A command either takes arguments or has commands below it, never both.
  `just test` can run every suite next to `just test py`, but only `py` can
  declare `args`. A command with commands below it can still take fixed
  words, listed in `flags`, as in `flags = ["--all"]` for `just test --all`.
  just-more refuses a menu that breaks this rule, so give free arguments a
  command of their own, as in `[check.chapter]` next to `[check.links]`.
  Steps 10 to 12 of [CONFIGURATION.md](https://github.com/bartTC/just-more/blob/main/CONFIGURATION.md)
  show each case.
- Put Just's own attribute `[group("Name")]` above each menu, as in
  `[group("Development")]` above `test` and `[group("Operations")]` above
  `ops`, and a one-line comment above the recipe as its summary. The groups
  are the headings of both listings, and `just --list` shows them too. The
  recipes are listed in the order of the Justfile. Group the menus by area of
  work and order them as you would explain the project to a new developer. A
  heading needs at least two menus. With three menus or fewer, use one
  heading that names what they share, or none, which puts the menus next to
  the top-level commands. Never use a catch-all heading such as `Menus` or
  `Commands`. An ordinary recipe can have a group as well. Use that only
  where it clearly belongs to one area. Give a menu a `label` at the top of
  its body where the capitalised recipe name reads badly as a heading, as in
  `label = "Database"` for `db`.
- Rewrite the help of every command so it reads well in the listing. `help`
  is ideally a single line of 80 characters at most. It can be longer and
  can have paragraphs, but put what doesn't fit into `long_help` instead.
  `long_help` can be as long as it needs, with paragraphs, lists, example
  output or ASCII diagrams. Use it where one line isn't enough: flags and
  argument values, defaults, prerequisites, side effects such as overwriting
  local data, and one or two example calls. Take the content from the recipe
  body, its comments, the called script's own help and the project
  documentation. Don't invent behavior. `just <menu> help <command>`
  shows it. Arguments after a command, `-h` and `--help` included, go to the
  wrapped script. They count as arguments, so a command that passes flags on
  declares `args = "[args...]"`. Write these texts during implementation. They
  need no approval, so don't show them in the proposal.
- For each recipe moved into a menu, recommend a single public command and a
  private implementation named `_<menu>_<action>`. If `just test` only tests
  MyApp, propose `just myapp test` backed by `_myapp_test` and retire `just test`.
  This avoids accidental calls to the old name and lets other menus define
  their own `test` commands without recipe name collisions.
- Choose what bare `just` shows by counting the lines of the After listing,
  from `just <command> [arguments]` to the end of `Tools`, blank lines
  included. With 30 lines or fewer, bare `just` shows
  the expanded listing: put `[script("just-more")]` on the default recipe. With
  more than 30 lines, it shows the compact overview: put
  `[script("just-more", "--overview")]` there. In both cases add the README's `help`
  recipe, which takes `*args` and runs `@just default help "$@"`, so `just help`
  lists every command and `just help <command>` explains one. Add the README's
  `completions` recipe next to it as well, which takes `*args` and runs
  `@just default --completions "$@"`. It gives Tab completion for every
  command of the new layout, so show it in the proposed listing.
- just-more needs its recipe named `default` in every project, with an
  empty body. Without it `just help <command>` explains nothing. If an existing `default` or `help` recipe only lists the recipes,
  as `just --list` does, replace it and give it a row in the old-to-new table.
  If bare `just` runs a real task today, such as a build, don't decide that
  for me. If the task is the recipe named `default`, rename it after what it
  does. Then ask me under Decisions which one I want: bare `just` shows the
  listing, which is what you recommend, or it keeps running the task. For the
  second, put `[default]` on the task's recipe and leave it off the just-more
  recipe. `just help` works the same in both. Ask the same way about a `help`
  recipe that prints its own text.
- Decide separately how to organize the files. Keep small projects in one
  Justfile. For many commands across distinct areas, suggest one imported file per
  area, for example `Just/Justfile.mac`, `Just/Justfile.website` and
  `Just/Justfile.release`. Follow the README section
  [Split a large Justfile by menu](https://github.com/bartTC/just-more/blob/main/README.md#split-a-large-justfile-by-menu).
  Name the files in one line under the layout. There is no fixed recipe count.
- Each removed or repurposed command is a breaking change and belongs in the
  old-to-new table. Find the affected callers, including CI, and work out how to
  migrate them. In the proposal, their number and the callers outside the
  repository are enough. Offer compatibility aliases as in the README section
  [Keep an old command name](https://github.com/bartTC/just-more/blob/main/README.md#keep-an-old-command-name) if
  needed, but leave them out of the recommended layout by default.
- For a large migration or breaking changes in a Git repository, briefly
  suggest using a separate branch or worktree so I can review the changes
  in isolation. Leave that choice to me and continue in the current checkout
  unless I tell you otherwise.
- Ask whether I approve the installation, layout and listed breaking changes.
  **Stop and wait for my answer.** If I request revisions, show the revised proposal
  for approval.

## 3. After approval, implement the approved layout

Install only the agreed tools and verify their versions and availability. If the
inventory or required changes differ materially from the proposal, pause and explain
the difference before proceeding.

Use literal TOML in a just-more script recipe. This example shows how to move
`test` under `myapp`. Replace the example's `echo` with the original recipe body.

```just
# Run checks for MyApp.
[positional-arguments]
[script("just-more")]
myapp *args:
    [test]
    recipe = "_myapp_test"
    help = "Run the MyApp tests."

[private]
_myapp_test:
    @echo "Running the MyApp tests"
```

- Users type `just myapp test`. In a group, the table is `[checks.test]`
  and the command `just myapp checks test`. Write each word of a command as
  its own table, as in `[build.html]` for `build html`. A quoted name with
  a space is an error.
- Apply only approved renames. Mark implementation recipes `[private]` and
  prefix their names with the menu name as shown above. Private recipes remain
  callable by their exact names. Renaming `test` to `_myapp_test` is what
  removes the old `just test` entry point.
- Update recipe dependencies and internal references to the renamed targets.
  Use the public menu commands in scripts, CI and documentation. Preserve
  attributes, working directories, environment, quoting, defaults and argument
  forwarding. Add compatibility wrappers only where explicitly agreed.
- Set `args` for the arguments the user still supplies after any fixed arguments
  in `recipe`. Use `<name>`, `[name]`, `<values...>` or `[values...]` as
  appropriate. Use the approved group headings and short `help`, and write
  `long_help` where needed. Use `flags` only for valid suggestions.
- Check command collisions, including longer paths that could consume existing
  argument values. A menu reads `help` as its first word as a request for help. A variadic menu can also
  consume a following recipe in a chained call. `recipe` and
  `help` at the top of a menu, above its first table, keep bare `just test`
  runnable alongside `just test unit`.
  Check the original behavior first.
- For an approved split, keep shared settings, variables, the default view and
  imports in the root Justfile. Use lines like `import 'Just/Justfile.docs'`. Put
  each menu and its specific helpers together in the imported file. Imports share
  a namespace. Preserve existing native modules and optional imports. Don't
  introduce module prefixes just to split files.
- Add the just-more `default`, `help` and `completions` recipes, next to
  each other, and set what bare `just` does exactly as the proposal said. If
  the project has its own `completions` recipe, keep it unless a change was
  approved. Follow the README for the default recipe and the groups. Never
  install shell completions globally as part of this setup. That stays my
  step.
- Update the agreed documentation and callers. Keep the diff focused.

## 4. Verify and report

Run `just --dump --dump-format json`, `just --summary`, `just-more --overview`,
`just-more --expanded` and `just-more --tree`. Compare the result with the
approved mapping. Check that menu targets exist, fixed arguments and signatures
agree, and existing callers still pass the expected arguments. Check the dump
for leftover recipes or aliases under retired names and search the repository
for stale calls. Confirm private targets stay out of public listings. Inspect
the new menus and every command that has `long_help` with
`just <menu> help <command>`, which only shows help.
Count the lines of `just-more --expanded`. If the count is now on the other side
of 30 than in the proposal, tell me and don't change the listing for bare
`just` yourself.
Don't assume bare `just`, a menu without arguments or `just help` is harmless.
Avoid running real project tasks, deployments or destructive commands to test
routing. Use an isolated harmless fixture if needed.

Review the diff, including new files. Summarize installed versions, changed files,
a few useful commands to try, checks performed and anything left unverified.
End with how I turn on Tab completion. Find out which shell I use, from
`$SHELL` or my login shell, and give only the steps for that one, as commands
I can paste. Take them from the README section
[Shell completions](https://github.com/bartTC/just-more/blob/main/README.md#shell-completions):

- Fish: `just completions fish --install`, then a new session. It works in
  every project from then on.
- Zsh: `source <(just completions zsh)` after `compinit`, run in the
  project. It covers that project for the current session.

If I use another shell, say that just-more completes only in Fish and Zsh.
