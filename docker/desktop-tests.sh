#!/usr/bin/env bash
set -euo pipefail
mkdir -p "$HOME" /workspace/state /workspace/screenshots
export DUPLICATE_HUNTER_ACCEPTANCE_OUTPUT=/workspace/acceptance/linux.json
bash /opt/sandbox/check.sh
python3 /opt/sandbox/desktop-fixtures.py
python3 /opt/project/ci/test_evidence_comparison.py
python3 - <<'PY'
import hashlib, json, pathlib
root=pathlib.Path('/workspace/fixtures/desktop-demo')
manifest={str(p.relative_to(root)):hashlib.sha256(p.read_bytes()).hexdigest() for p in root.rglob('*') if p.is_file()}
pathlib.Path('/workspace/source-manifest.json').write_text(json.dumps(manifest))
PY
python3 - <<'PY'
import json, subprocess
for path in json.load(open('/opt/sandbox/desktop-rust-tests.json')):
    subprocess.run([path], check=True)
print('PASS: all Rust test executables in non-root Docker sandbox')
PY
python3 /opt/sandbox/tui-pty-test.py
cp -R /opt/project/apps/desktop /workspace/desktop
cd /workspace/desktop
node node_modules/vite/bin/vite.js build --mode browser-test --outDir /workspace/browser-dist
npm run test:browser
export WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1
export LIBGL_ALWAYS_SOFTWARE=1
export GDK_BACKEND=x11
export DISPLAY=:99
Xvfb :99 -screen 0 1440x1000x24 -nolisten tcp > /workspace/xvfb.log 2>&1 &
xvfb_pid=$!
tauri-driver --native-driver /usr/bin/WebKitWebDriver > /workspace/tauri-driver.log 2>&1 &
driver_pid=$!
trap 'kill "$driver_pid" "$xvfb_pid" 2>/dev/null || true' EXIT
python3 - <<'PY'
import socket, time
for _ in range(100):
    try:
        with socket.create_connection(('127.0.0.1',4444),timeout=.1), socket.create_connection(('127.0.0.1',4445),timeout=.1): break
    except OSError: time.sleep(.05)
else: raise SystemExit('tauri-driver not ready')
PY
python3 /opt/sandbox/desktop-native-test.py
python3 - <<'PY'
import hashlib, json, pathlib
root=pathlib.Path('/workspace/fixtures/desktop-demo')
after={str(p.relative_to(root)):hashlib.sha256(p.read_bytes()).hexdigest() for p in root.rglob('*') if p.is_file()}
assert after==json.loads(pathlib.Path('/workspace/source-manifest.json').read_text()), 'GUI source fixtures changed'
print('PASS: desktop fixture filenames and contents unchanged after browser/native scans')
PY
echo 'PASS: browser adapter and native desktop checks completed in Docker sandbox'
