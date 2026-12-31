"""Check a release tag and, optionally, the tested wheels before publishing."""

import argparse
import re
import tomllib
from collections.abc import Iterator
from datetime import date
from email.parser import BytesParser
from pathlib import Path
from zipfile import ZipFile


PLATFORMS = ("macosx_*_arm64", "macosx_*_x86_64", "manylinux*_x86_64", "manylinux*_aarch64")


def tag_version(tag: str) -> str:
    """Expand a stable release tag to its three-part package version."""
    if not re.fullmatch(r"v[0-9]+\.[0-9]+(?:\.[0-9]+)?", tag):
        raise SystemExit("Expected a stable tag like v0.1 or v0.1.1")
    return tag[1:] + (".0" if tag.count(".") == 1 else "")


def release_version(tag: str, version: str) -> str:
    """Permit vX.Y only when the package's patch version is zero."""
    if tag_version(tag) != version:
        raise SystemExit(f"Tag {tag} does not match Cargo.toml version {version}")
    return version


def changelog_entries(changelog: str) -> Iterator[tuple[str, str, str]]:
    """Yield version numbers, dates and notes without the comparison links."""
    sections = re.split(r"^##[ \t]+(.+)$", changelog, flags=re.MULTILINE)
    for heading, body in zip(sections[1::2], sections[2::2]):
        label, _, released = heading.strip().partition(" - ")
        if not re.fullmatch(r"\[\d+\.\d+\.\d+\]", label):
            continue
        notes = re.sub(r"^\[(?:Unreleased|\d+\.\d+\.\d+)\]:.*$", "", body, flags=re.MULTILINE)
        yield label[1:-1], released, notes.strip()


def release_notes(changelog: str, version: str) -> str:
    """Extract one dated Keep a Changelog entry without the comparison links."""
    entries = []
    for number, released, notes in changelog_entries(changelog):
        if number != version:
            continue
        try:
            if date.fromisoformat(released).isoformat() != released:
                raise ValueError
        except ValueError:
            raise SystemExit(f"Expected '## [{version}] - YYYY-MM-DD' in CHANGELOG.md") from None
        entries.append(notes)
    if len(entries) != 1 or not entries[0]:
        raise SystemExit(f"Expected one nonempty '## [{version}] - YYYY-MM-DD' in CHANGELOG.md")
    return entries[0]


def check_wheels(directory: Path, version: str) -> None:
    """Require one native wheel per supported platform and no other uploads."""
    files = list(directory.iterdir())
    if len(files) != len(PLATFORMS):
        raise SystemExit(f"Expected exactly {len(PLATFORMS)} release wheels")
    stem = f"just_more-{version}"
    for platform in PLATFORMS:
        matches = list(directory.glob(f"{stem}-py3-none-{platform}.whl"))
        if len(matches) != 1:
            raise SystemExit(f"Expected one wheel for {platform} at version {version}")
        path = matches[0]
        with ZipFile(path) as wheel:
            metadata = BytesParser().parsebytes(
                wheel.read(f"{stem}.dist-info/METADATA")
            )
            if metadata["Name"] != "just-more" or metadata["Version"] != version:
                raise SystemExit(f"Unexpected package metadata in {path.name}")
            if f"{stem}.data/scripts/just-more" not in wheel.namelist():
                raise SystemExit(f"Missing just-more executable in {path.name}")
        print(f"Verified {path.name}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("tag")
    parser.add_argument("directory", nargs="?", type=Path)
    parser.add_argument("--notes", type=Path, help="Write the release body to this file")
    args = parser.parse_args()
    version = release_version(
        args.tag, tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
    )
    notes = release_notes(Path("CHANGELOG.md").read_text(encoding="utf-8"), version)
    if args.notes:
        args.notes.write_text(notes + "\n", encoding="utf-8")
    print(f"{args.tag} matches just-more {version}")
    if args.directory:
        check_wheels(args.directory, version)
