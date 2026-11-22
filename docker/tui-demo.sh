#!/usr/bin/env bash
set -euo pipefail
mkdir -p /workspace/fixtures/tui-demo/downloads/tiny /workspace/fixtures/tui-demo/backup /workspace/state
printf 'Duplicate Hunter terminal demo\n' > /workspace/fixtures/tui-demo/downloads/original.txt
cp /workspace/fixtures/tui-demo/downloads/original.txt /workspace/fixtures/tui-demo/backup/renamed.bin
printf 'This is a unique file with a different length.\n' > /workspace/fixtures/tui-demo/downloads/unique.dat
printf '' > /workspace/fixtures/tui-demo/downloads/empty-a
printf '' > /workspace/fixtures/tui-demo/backup/empty-b
for index in 1 2 3 4 5; do
    printf 'x' > "/workspace/fixtures/tui-demo/downloads/tiny/item-$index.txt"
done
exec dphunt tui /workspace/fixtures/tui-demo "$@"
