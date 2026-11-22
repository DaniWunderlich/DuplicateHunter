#!/usr/bin/env bash
set -euo pipefail
bash /opt/sandbox/check.sh
cp -R /opt/project /workspace/project
cd /workspace/project
cargo fmt --all --check
cargo test --workspace --exclude duplicate-hunter-desktop --offline --locked
cargo clippy --workspace --exclude duplicate-hunter-desktop --all-targets --offline --locked -- -D warnings
python3 /opt/sandbox/tui-pty-test.py
echo 'PASS: application formatting, Clippy and workspace tests in isolated container'
