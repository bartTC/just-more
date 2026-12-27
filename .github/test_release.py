"""Exercise release validation without uploading artifacts or creating a tag."""

import unittest
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile

from check_release import check_wheels, release_notes, release_version


class ReleaseTests(unittest.TestCase):
    def test_tag_matches_the_package_version(self):
        for tag in ("v0.1", "v0.1.0"):
            self.assertEqual(release_version(tag, "0.1.0"), "0.1.0")
        for tag in ("v0.1", "v0.1.0", "v0.1.1-rc1", "0.1.1"):
            with self.assertRaises(SystemExit):
                release_version(tag, "0.1.1")

    def test_notes_only_include_the_requested_version(self):
        changelog = """# Changelog

## [Unreleased]
- Not ready.

## [0.2.0] - 2026-12-27

### Fixed

- Clearer errors.

## [0.1.0] - 2026-12-27

### Added

- First release.

[Unreleased]: https://example.org/compare/v0.2...HEAD
[0.2.0]: https://example.org/compare/v0.1...v0.2
[0.1.0]: https://example.org/releases/tag/v0.1
"""
        self.assertEqual(
            release_notes(changelog, "0.2.0"), "### Fixed\n\n- Clearer errors."
        )
        self.assertEqual(
            release_notes(changelog, "0.1.0"), "### Added\n\n- First release."
        )

    def test_invalid_release_entries_are_rejected(self):
        entry = "## [0.1.0] - 2026-12-27\n"
        for invalid in (
            "## [0.1.01] - 2026-12-27\nOther",
            "## [0.1.0]\nMissing date",
            "## [0.1.0] - 2026-02-30\nInvalid date",
            entry + "\n[0.1.0]: https://example.org/releases/tag/v0.1",
            (entry + "Duplicate\n") * 2,
        ):
            with self.assertRaises(SystemExit):
                release_notes(invalid, "0.1.0")

    def test_all_four_platforms_are_required(self):
        with TemporaryDirectory() as tmp:
            directory = Path(tmp)
            stem = "just_more-0.1.0"
            for platform in (
                "manylinux2014_x86_64.manylinux_2_17_x86_64",
                "manylinux2014_aarch64.manylinux_2_17_aarch64",
                "macosx_11_0_arm64",
                "macosx_10_12_x86_64",
            ):
                path = directory / f"{stem}-py3-none-{platform}.whl"
                with ZipFile(path, "w") as wheel:
                    wheel.writestr(
                        f"{stem}.dist-info/METADATA", "Name: just-more\nVersion: 0.1.0\n"
                    )
                    wheel.writestr(f"{stem}.data/scripts/just-more", b"test")
            check_wheels(directory, "0.1.0")
            path.unlink()
            with self.assertRaises(SystemExit):
                check_wheels(directory, "0.1.0")
            (directory / "unexpected.whl").touch()
            with self.assertRaises(SystemExit):
                check_wheels(directory, "0.1.0")


if __name__ == "__main__":
    unittest.main()
