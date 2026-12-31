"""Exercise release validation without uploading artifacts or creating a tag."""

import json
import re
import unittest
from html import unescape
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile

from build_website import build, render_changelog
from check_release import check_wheels, release_notes, release_version


class ReleaseTests(unittest.TestCase):
    def test_website_uses_the_published_tag_and_package_version(self):
        for tag, version in (("v1.2", "1.2.0"), ("v1.2.3", "1.2.3")):
            with self.subTest(tag=tag), TemporaryDirectory() as tmp:
                site = Path(tmp)
                build(tag, site)
                html = (site / "index.html").read_text(encoding="utf-8")
                data = html.split('<script type="application/ld+json">')[1].split("</script>")[0]
                website, app = json.loads(data)["@graph"]
                self.assertEqual(website["mainEntity"]["@id"], app["@id"])
                self.assertEqual(app["softwareVersion"], version)
                notes = f"https://github.com/bartTC/just-more/releases/tag/{tag}"
                self.assertEqual(app["releaseNotes"], notes)
                self.assertIn(f'href="{notes}">just-more {version}</a>', html)
                self.assertIn(f'property="og:image" content="{app["image"]}"', html)
                self.assertIn(f'name="twitter:image" content="{app["image"]}"', html)
                for url in [app["image"], *app["screenshot"]]:
                    self.assertTrue(url.startswith(website["url"]))
                    self.assertTrue((site / url.removeprefix(website["url"])).is_file())
                self.assertIn("{{suite}}", html)
                self.assertIn('id="changelog"', html)
                self.assertNotIn("{{CHANGELOG}}", html)
                self.assertNotIn("Unreleased", html)
                # The dialog holds the Justfile of the screenshots, colored but unchanged.
                shown = html.split('<code id="justfile">')[1].split("</code>")[0]
                self.assertIn("<b>test</b> *args:", shown)
                self.assertIn('<span>[group("Development")]</span>', shown)
                source = Path(__file__).resolve().parents[1] / "screenshots" / "Justfile"
                plain = unescape(re.sub(r"</?(?:s|i|b|span)>", "", shown))
                self.assertEqual(plain, source.read_text(encoding="utf-8").strip())
                prompt = Path(__file__).resolve().parents[1] / "PROMPT.md"
                self.assertEqual((site / "PROMPT.md").read_bytes(), prompt.read_bytes())

    def test_website_groups_numbered_releases_and_opens_only_the_latest(self):
        html = render_changelog("""## [Unreleased]

### Added

- Not ready.

## [1.2.3] - 2026-12-31

### Changed

- Run `just help
  <command>` for details.

### Fixed

- Escape <tags> & quotes.

## [1.2.0] - 2026-12-30

### Added

- First version.

[Unreleased]: https://example.org/compare/v1.2.3...HEAD
[1.2.0]: https://example.org/releases/tag/v1.2
""")
        self.assertNotIn("Not ready", html)
        self.assertNotIn("example.org", html)
        self.assertEqual(html.count("<details"), 2)
        self.assertEqual(html.count("<details open>"), 1)
        latest, older, _ = html.split("</details>")
        self.assertIn("<details open>", latest)
        self.assertIn("v1.2.3", latest)
        self.assertIn('datetime="2026-12-31"', latest)
        self.assertIn(">Changed</h3>", latest)
        self.assertIn("<li>Run <code>just help &lt;command&gt;</code> for details.</li>", latest)
        self.assertIn(">Fixed</h3>", latest)
        self.assertIn("Escape &lt;tags&gt; &amp; quotes.", latest)
        self.assertIn("v1.2.0", older)
        self.assertIn(">Added</h3>", older)
        self.assertIn("<li>First version.</li>", older)

    def test_website_orders_categories_and_keeps_custom_ones_at_the_end(self):
        categories = ["Tools", "Security", "Removed", "Changed", "Docs", "Fixed", "Added", "Deprecated"]
        notes = "\n".join(f"### {name}\n\n- A change.\n" for name in categories)
        html = render_changelog(f"## [1.0.0] - 2026-12-31\n{notes}\n### Empty\n")
        self.assertEqual(
            re.findall(r'data-kind="([^"]+)"', html),
            ["Added", "Changed", "Deprecated", "Removed", "Fixed", "Security", "Tools", "Docs"],
        )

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
