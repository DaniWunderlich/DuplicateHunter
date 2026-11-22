#!/usr/bin/env bash
set -euo pipefail
mkdir -p /workspace/fixtures/analysis/downloads/small /workspace/fixtures/analysis/downloads/empty /workspace/fixtures/analysis/backup /workspace/state
printf 'Duplicate Hunter demo\n' > /workspace/fixtures/analysis/downloads/source.TXT
cp /workspace/fixtures/analysis/downloads/source.TXT /workspace/fixtures/analysis/backup/renamed.bin
printf 'A unique file with different length\n' > /workspace/fixtures/analysis/downloads/unique.dat
for index in 1 2 3 4; do
    printf 'x' > "/workspace/fixtures/analysis/downloads/small/item-$index.txt"
done
dphunt --quiet scan /workspace/fixtures/analysis > /dev/null
if [[ "${1:-}" == '--json' ]]; then
    dphunt report --analysis --directory /workspace/fixtures/analysis/downloads --min-area 0.1 --format json
else
    dphunt report --analysis --directory /workspace/fixtures/analysis/downloads --extension .txt --min-size 2
fi
