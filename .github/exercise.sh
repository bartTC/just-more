#!/bin/sh
# Exercise the just-more on PATH in the example project. The wheel workflow
# runs this against the installed package and `just test` against the local
# build, so a change that breaks one of these calls already fails locally.
set -eu
cd "$(dirname "$0")/../example"
just-more --tree | grep -F 'just links'
just docs help build
test "$(just docs build pdf)" = "Rendering pdf"
