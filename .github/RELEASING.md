# PyPI builds

The [PyPI workflow](workflows/release.yml) accepts stable tags. The version
in Cargo.toml is the source of truth for both the executable and the Python
package. For a zero patch version, either spelling works. For example, `v0.1`
and `v0.1.0` both identify `0.1.0`. Use only one tag per release.

## Rehearse a build

In GitHub Actions, choose **PyPI**, then **Run workflow**. Select the branch
and enter the proposed tag. The input is a label for validation. It does not
create a tag or change which commit is built.

```sh
gh workflow run release.yml --ref main -f tag=v0.5
```

Manual runs skip both PyPI publication and GitHub release creation. They
run CI and build, install and check four native wheels for macOS and Linux
on ARM64 and x86-64. The artifacts remain available for seven days.

To check them locally with Python 3.11+, place only the four wheels in
`dist/`. Run `python3 .github/check_release.py v0.5 dist --notes /tmp/notes.md`
to verify the files and preview the GitHub release text.

## Before the first public release

Set up a [pending Trusted Publisher](https://pypi.org/manage/account/publishing/)
in PyPI with these fields.

| Field | Value |
| --- | --- |
| PyPI project | `just-more` |
| GitHub owner | `bartTC` |
| Repository | `just-more` |
| Workflow filename | `release.yml` |
| Environment | `pypi` |

Use the GitHub environment's deployment rules to limit access to release
tags. The publish job uses OIDC and needs no stored PyPI token. PyPI makes
the wheels and their metadata public even when the repository is private.

## Release trigger

Update the Cargo version and lockfile. In `CHANGELOG.md`, move the changes
from `## [Unreleased]` into a dated [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
entry such as `## [0.5.0] - 2026-12-31`. Use the exact Cargo version without
the tag prefix. Keep the change categories and update the comparison links
at the bottom. The workflow requires exactly one nonempty entry for the
version. Rehearsing the commit on main before tagging it is optional.

Pushing a new matching `vX.Y` or `vX.Y.Z` tag on a commit reachable from
main publishes the four wheels after CI and validation succeed. The
`pypi` environment accepts only tags matching `v*`.

After PyPI publication, GitHub creates a release for the existing tag.
Its body contains only that version's changelog entry. The workflow
attaches no wheels. If that final job fails, retry only the failed job
to avoid uploading the same version twice.
