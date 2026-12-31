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
  [just-more README](https://github.com/bartTC/just-more/blob/main/README.md)
  and the
  [example Justfile](https://github.com/bartTC/just-more/blob/main/example/Justfile).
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

- Show what is installed and the exact installation commands you recommend for
  missing or incompatible tools. Follow project conventions. For just-more, prefer
  `uv tool install just-more` if uv is already used, or `pip install just-more` in
  a suitable environment. Avoid unrelated upgrades and shell configuration
  changes.
- Show a compact tree of the proposed commands as I would type them. Include a
  short old-to-new mapping for changed commands, what bare `just` will do, and a
  list of files to create or change. Explain any compatibility risks and how you
  will handle them, including how other developers and CI will get just-more.
- Group related tasks by application or workflow. Prefer short paths. Keep
  genuinely project-wide commands at the top level. For example, `just test`
  makes sense there if it runs the whole project's tests.
- For each recipe moved into a menu, recommend a single public command and a
  private implementation named `_<menu>_<action>`. If `just test` only tests
  MyApp, propose `just myapp test` backed by `_myapp_test` and retire `just test`.
  This avoids accidental calls to the old name and lets other menus define
  their own `test` commands without recipe name collisions.
- Decide separately how to organize the files. Keep small projects in one
  Justfile. For many commands across distinct areas, suggest one imported file per
  area, for example `Just/Justfile.mac`, `Just/Justfile.website` and
  `Just/Justfile.release`. Follow the README section
  [Split a large Justfile by menu](https://github.com/bartTC/just-more/blob/main/README.md#split-a-large-justfile-by-menu).
  Explain why the split helps. There is no fixed recipe count.
- Flag each removed or repurposed command as a breaking change. List affected
  callers and how to migrate them, including CI. Mention that external callers
  may also need updates. Offer compatibility aliases as in the README section
  [Keep an old command name](https://github.com/bartTC/just-more/blob/main/README.md#keep-an-old-command-name) if
  needed, but leave them out of the recommended layout by default.
- For a large migration or breaking changes in a Git repository, briefly
  suggest using a separate branch or worktree so I can review the changes
  in isolation. Leave that choice to me and continue in the current checkout
  unless I tell you otherwise.
- Ask whether I approve the installation, layout and listed breaking changes.
  **Stop and wait for my answer.** If I request revisions, show the revised plan
  for approval.

## 3. After approval, implement the plan

Install only the agreed tools and verify their versions and availability. If the
inventory or required changes differ materially from the plan, pause and explain
the difference before proceeding.

Use literal TOML in a just-more script recipe. This example shows how to move
`test` under `myapp`. Replace the example's `echo` with the original recipe body.

```just
# Run checks for MyApp.
[positional-arguments]
[script("just-more")]
myapp *args:
    [Checks.test]
    recipe = "_myapp_test"
    help = "Run the MyApp tests."

[private]
_myapp_test:
    @echo "Running the MyApp tests"
```

- The group heading (`Checks`) is for display. Users type `just myapp test`.
  Keep command paths unique within each menu. For multi-word paths, quote the
  command name as in `[Build."build html"]`.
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
  appropriate. Write concise `help`. Add `long_help` for examples or important
  caveats. Use `flags` only for valid suggestions.
- Check command collisions, including longer paths that could consume existing
  argument values and help words such as `help` or `-h`. A variadic menu can also
  consume a following recipe in a chained call. Where supported, an entry like
  `[Tests.""]` can keep bare `just test` runnable alongside `just test unit`.
  Check the original behavior first.
- For an approved split, keep shared settings, variables, the default view and
  imports in the root Justfile. Use lines like `import 'Just/Justfile.docs'`. Put
  each menu and its specific helpers together in the imported file. Imports share
  a namespace. Preserve existing native modules and optional imports. Don't
  introduce module prefixes just to split files.
- Keep existing default, help and completions behavior unless a change was
  approved. For a large project, consider a compact `--overview` for bare `just`
  and `--expanded` for `just help`. For a small project, `--expanded` may suffice.
  Follow the README for the default recipe, menu summaries and optional
  completions. Never install shell completions globally as part of this setup.
- Update the agreed documentation and callers. Keep the diff focused.

## 4. Verify and report

Run `just --dump --dump-format json`, `just --summary`, `just-more --overview`,
`just-more --expanded` and `just-more --tree`. Compare the result with the
approved mapping. Check that menu targets exist, fixed arguments and signatures
agree, and existing callers still pass the expected arguments. Check the dump
for leftover recipes or aliases under retired names and search the repository
for stale calls. Confirm private targets stay out of public listings. Inspect
representative new menu help paths with `-h` after confirming they only show help.
Don't assume bare `just`, a menu without arguments or `just help` is harmless.
Avoid running real project tasks, deployments or destructive commands to test
routing. Use an isolated harmless fixture if needed.

Review the diff, including new files. Summarize installed versions, changed files,
a few useful commands to try, checks performed and anything left unverified.
