#!/usr/bin/env bash
set -euo pipefail
test "$(uname -sm)" = "Linux x86_64"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cd "$tmp"
fetch() {
  curl -fsSL --retry 3 "$1" -o pkg
  echo "$2  pkg" | sha256sum -c -
}
fetch https://github.com/anchore/syft/releases/download/v1.58.0/syft_1.58.0_linux_amd64.tar.gz 8bf6b1b9f1cd0b9eaca595f8f4b45f5d2815850a5b0f78d31fac0023772d24e8
tar xzf pkg syft
install syft /usr/local/bin/
case "$1" in
 rust)
   if command -v mix; then exit 1; fi
   fetch https://github.com/rustsec/rustsec/releases/download/cargo-audit/v0.23.0/cargo-audit-x86_64-unknown-linux-gnu-v0.23.0.tgz b77993532b253fcbf550996d7716465ec3d734d4e74e7f87bfb65a19add0fb59
   tar xzf pkg
   find . -name cargo-audit -type f -exec install {} /usr/local/bin/ \;
   cargo audit --version ;;
 elixir)
   if command -v cargo; then exit 1; fi
   fetch https://github.com/google/osv-scanner/releases/download/v2.8.0/osv-scanner_linux_amd64 8ef2f8645e489d8801cfa658c6e7baca2a51e8972170a09e80bedd4ccb768494
   install pkg /usr/local/bin/osv-scanner
   mix --version ;;
 *) exit 2 ;;
esac
