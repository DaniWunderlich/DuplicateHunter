#!/usr/bin/env bash
set -euo pipefail

mkdir -p "$HOME"
test "$(id -u)" = 10001
test "$(awk '/^CapEff:/ {print $2}' /proc/self/status)" = 0000000000000000
test "$(awk '/^NoNewPrivs:/ {print $2}' /proc/self/status)" = 1
test ! -e /var/run/docker.sock
test ! -e /mnt/host
test ! -e /host
if awk 'NR > 1 && $2 == "00000000" {found=1} END {exit !found}' /proc/net/route; then
    echo 'FAIL: unexpected default network route' >&2
    exit 1
fi
echo 'PASS: non-root, no capabilities, no privilege escalation, no default route'

expect_denied() {
    if "$@" >/dev/null 2>&1; then
        echo "FAIL: forbidden operation succeeded: $*" >&2
        exit 1
    fi
}

before=$(sha256sum /opt/fixtures/original.txt /opt/fixtures/nested/renamed.txt)
expect_denied bash -c 'printf changed >> /opt/fixtures/original.txt'
expect_denied rm /opt/fixtures/original.txt
expect_denied mv /opt/fixtures/original.txt /opt/fixtures/moved.txt
expect_denied touch /opt/fixtures/new.txt
expect_denied touch /opt/sandbox/host-write-attempt
expect_denied cat /opt/fixtures/unreadable.txt
after=$(sha256sum /opt/fixtures/original.txt /opt/fixtures/nested/renamed.txt)
test "$before" = "$after"
test -L /opt/fixtures/symlink.txt
test "$(stat -c %i /opt/fixtures/original.txt)" = "$(stat -c %i /opt/fixtures/hardlink.txt)"
echo 'PASS: fixture modification/deletion/rename/creation denied; hashes unchanged'

rustc --version
cargo --version
cargo fmt --version
cargo clippy --version
rust-analyzer --version
node --version
npm --version
cc --version | head -n 1
pkg-config --modversion webkit2gtk-4.1 gtk+-3.0 openssl
command -v WebKitWebDriver

# Compile, lint and run a throwaway crate in tmpfs, without downloading packages.
# This checks the development tools, not any Duplicate Hunter functionality.
cargo init --quiet --name sandbox_probe --vcs none /workspace/probe
cd /workspace/probe
cp /opt/sandbox/rust-toolchain.toml .
cargo fmt --check
cargo clippy --offline -- -D warnings
cargo build --offline --locked
test "$(cargo run --quiet --offline --locked)" = 'Hello, world!'
node -e 'if (2 + 2 !== 4) process.exit(1); console.log("PASS: Node execution")'
sqlite3 /workspace/probe.sqlite 'CREATE TABLE probe (id INTEGER); INSERT INTO probe VALUES (1);'
test "$(sqlite3 /workspace/probe.sqlite 'SELECT id FROM probe;')" = 1
xvfb-run -a bash -c 'test -n "$DISPLAY"'
echo 'PASS: offline Rust compile/lint/run, Node, SQLite, headless display and GUI libraries'
echo 'Sandbox readiness checks passed. No application scan has been executed.'
