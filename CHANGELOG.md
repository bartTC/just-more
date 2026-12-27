# Changelog

## 0.1.0

- Organize Just recipes into menus with nested commands and short descriptions.
- Show full commands by default. Choose `--overview` for top-level summaries
  or `--tree` for a compact command tree.
- Use `help`, `-h` or `--help` to inspect a group, a branch or one command.
  Add `long_help` to give a command a more detailed explanation.
- Complete commands in Fish and Zsh. The optional Fish integration follows
  changes to the current project's Justfile.
- Install with `pip install just-more` or `uv tool install just-more` on macOS
  and Linux, on both x86-64 and ARM64. Requires Just 1.60.0 or later.
