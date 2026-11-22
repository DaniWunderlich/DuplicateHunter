#!/usr/bin/env bash
set -euo pipefail
mkdir -p /workspace/fixtures/demo/nested /workspace/state
printf 'Duplicate Hunter demo\n' > /workspace/fixtures/demo/original.txt
cp /workspace/fixtures/demo/original.txt /workspace/fixtures/demo/nested/renamed.bin
printf 'A unique file with different length\n' > /workspace/fixtures/demo/unique.txt
dphunt scan /workspace/fixtures/demo
printf '\n--- Saved report, same container, English ---\n'
dphunt report --language en
