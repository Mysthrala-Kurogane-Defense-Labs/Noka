#!/usr/bin/env bash
set -euo pipefail
case "$1" in dtolnay/rust-toolchain|erlef/setup-beam) ;; *) exit 2 ;; esac
dir=".ci-actions/$1"
test ! -e "$dir"
git init -q "$dir"
git -C "$dir" fetch --no-tags --depth=1 "https://github.com/$1.git" "$2"
test "$(git -C "$dir" rev-parse FETCH_HEAD)" = "$2"
git -C "$dir" checkout -q --detach FETCH_HEAD
