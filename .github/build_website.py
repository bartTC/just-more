"""Build the static site for a published just-more release."""

import argparse
import re
import shutil
from datetime import date
from html import escape
from pathlib import Path

from check_release import changelog_entries, tag_version

ROOT = Path(__file__).resolve().parents[1]
CATEGORY_ORDER = ("Added", "Changed", "Deprecated", "Removed", "Fixed", "Security")


def render_notes(notes: str) -> str:
    """Render the changelog's category headings, wrapped bullets and inline code."""
    # Custom categories follow the standard ones in their original order.
    groups: dict[str, list[str]] = {name: [] for name in CATEGORY_ORDER}
    category = ""
    for line in notes.splitlines():
        if line.startswith("### "):
            category = line[4:].strip()
        elif line.startswith("- "):
            groups.setdefault(category, []).append(line[2:])
        elif line.strip():
            if not groups.get(category):
                raise ValueError(f"Expected a changelog bullet, got {line!r}")
            groups[category][-1] += " " + line.strip()

    html = []
    for category, items in groups.items():
        if not items:
            continue
        html.append('<div class="changes">')
        if category:
            label = escape(category)
            html.append(f'<h3 data-kind="{label}">{label}</h3>')
        html.append("<ul>")
        for item in items:
            text = re.sub(r"`([^`]+)`", r"<code>\1</code>", escape(item))
            html.append(f"<li>{text}</li>")
        html.append("</ul></div>")
    return "\n".join(html)


def render_changelog(changelog: str) -> str:
    releases = []
    for version, released, notes in changelog_entries(changelog):
        day = date.fromisoformat(released)
        latest = '<span>Latest</span>' if not releases else ""
        expanded = " open" if not releases else ""
        releases.append(f"""<details{expanded}>
          <summary>
            <strong>v{version}</strong>{latest}
            <time datetime="{day.isoformat()}">{day:%b} {day.day}, {day.year}</time>
          </summary>
          {render_notes(notes)}
        </details>""")
    return "\n".join(releases)


SYNTAX = re.compile(
    r"(?P<s>^[ \t]*#.*$)"  # comment
    r'|(?P<i>(?s:""".*?""")|"[^"\n]*")'  # string
    r"|(?P<span>^\[.*\]$)"  # attribute of a recipe
    r"|(?P<b>^[a-z_][\w-]*(?=.*:$))",  # name of a recipe
    re.MULTILINE,
)


def render_justfile(justfile: str) -> str:
    """Color a Justfile like the snippet in the manual. Its text stays the same."""
    text = escape(justfile.strip(), quote=False)
    return SYNTAX.sub(lambda match: f"<{match.lastgroup}>{match[0]}</{match.lastgroup}>", text)


def build(tag: str, output: Path) -> None:
    version = tag_version(tag)
    source = ROOT / "website"
    html = (source / "index.html").read_text(encoding="utf-8")
    html = html.replace("{{TAG}}", tag).replace("{{VERSION}}", version)
    changelog = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
    html = html.replace("{{CHANGELOG}}", render_changelog(changelog))
    justfile = (ROOT / "screenshots" / "Justfile").read_text(encoding="utf-8")
    html = html.replace("{{JUSTFILE}}", render_justfile(justfile))

    shutil.copytree(
        source, output, dirs_exist_ok=True, ignore=shutil.ignore_patterns("index.html", "PROMPT.md")
    )
    shutil.copyfile(ROOT / "PROMPT.md", output / "PROMPT.md")
    (output / "index.html").write_text(html, encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("tag")
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    build(args.tag, args.output)
