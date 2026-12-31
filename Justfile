default:
    @just --list

# Build the native executable.
build:
    cargo build --locked --release

# Run the example with the locally built executable.
[positional-arguments]
demo *args: build
    @cd example && PATH="$PWD/../target/release:$PATH" just "$@"

# Open the website locally and reload it when files change.
[positional-arguments]
[script("uv", "run", "--no-project", "--with", "livereload==2.7.1", "python")]
website port="8000":
    import subprocess
    import sys
    from livereload import Server
    from livereload.handlers import LiveReloadHandler

    def build_site():
        tag = subprocess.check_output(["git", "describe", "--tags", "--abbrev=0"], text=True).strip()
        subprocess.run([sys.executable, "-B", ".github/build_website.py", tag, "target/website"], check=True)

    build_site()
    # Don't drop saves within three seconds of the previous reload.
    LiveReloadHandler.DEFAULT_RELOAD_TIME = 0
    server = Server()
    server.setHeader("Cache-Control", "no-store")
    for path in ("PROMPT.md", "CHANGELOG.md", "website", "screenshots/Justfile", ".github/build_website.py", ".github/check_release.py"):
        server.watch(path, build_site)
    server.serve(root="target/website", port=int(sys.argv[1]), open_url_delay=0.3)

# Render the Open Graph preview with librsvg, Georgia and JetBrains Mono.
social-image:
    rsvg-convert website/images/just-more-social.svg -o website/images/just-more-social.png

# Render the website screenshots from screenshots/Justfile.
screenshots: build
    PATH="$PWD/target/release:$PATH" python3 screenshots/render.py

# Measure median startup and dispatch times in the example project.
bench: build
    #!/usr/bin/env bash
    set -euo pipefail
    export PATH="$PWD/target/release:$PATH" NO_COLOR=1 COLUMNS=112
    cd example
    mkdir -p ../target/bench
    just --dump --dump-format json | \
        jq -er '.recipes.docs.body | map(join("")) | join("\n")' > ../target/bench/docs
    hyperfine -N --style none --warmup 5 --runs 100 --export-json ../target/bench/results.json \
        'just-more ../target/bench/docs' 'just' 'just docs' 'just docs help build pdf' \
        'just help' 'just _render pdf' 'just docs build pdf'
    jq -r '.results[] | (.median // .summary.time_wall_clock.median) as $seconds |
        "\(($seconds * 10000 | round) / 10) ms\t\(.command)"' ../target/bench/results.json

# Test the CLI against example and nested Justfiles, then exercise the built executable.
test: build
    cargo test --locked
    PATH="$PWD/target/release:$PATH" sh .github/exercise.sh

# Require full line and function coverage, including calls made through just.
coverage:
    PATH="$PWD/target/coverage-tools/bin:$PATH" cargo llvm-cov --locked --show-missing-lines --fail-uncovered-lines 0 --fail-uncovered-functions 0

# Check formatting and lint all targets.
lint:
    cargo fmt --check
    cargo clippy --locked --all-targets -- -D warnings

# Build a local wheel for the current platform.
wheel:
    uvx "maturin>=1.8,<2" build --release --locked --compatibility pypi --out dist
