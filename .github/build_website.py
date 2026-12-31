"""Build the static site for a published just-more release."""

import argparse
import shutil
from pathlib import Path

from check_release import tag_version

ROOT = Path(__file__).resolve().parents[1]


def build(tag: str, output: Path) -> None:
    version = tag_version(tag)
    source = ROOT / "website"
    html = (source / "index.html").read_text(encoding="utf-8")
    html = html.replace("{{TAG}}", tag).replace("{{VERSION}}", version)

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
