#!/usr/bin/env bash
set -euo pipefail
mkdir -p "$HOME" /workspace/screenshots /workspace/native-data
export DH_NATIVE_CLI=/opt/native-preview/bin/dphunt
mkdir -p /workspace/bin
cat > /workspace/bin/xdg-open <<'SH'
#!/bin/sh
# Record the adapter invocation without requiring a personal desktop/file manager.
printf '%s\n' "$#" "$1" > /workspace/filemanager-args
SH
chmod 700 /workspace/bin/xdg-open
export PATH="/workspace/bin:$PATH"
python3 /opt/project/ci/native-preview.py
# Deliberately outside the Docker fixture allowlist: the regular runtime is tested.
export DH_NATIVE_APP=1
export DH_FIXTURE_BASE=/workspace/native-fixtures
export DH_NATIVE_FIXTURE=$DH_FIXTURE_BASE/desktop-demo
export DH_LARGE_FIXTURE=$DH_FIXTURE_BASE/desktop-large
export DH_NATIVE_BINARY=/opt/native-preview/bin/duplicate-hunter-desktop
export XDG_DATA_HOME=/workspace/native-data
unset DUPLICATE_HUNTER_SANDBOX
python3 /opt/sandbox/desktop-fixtures.py
python3 /opt/project/ci/native-tui.py
python3 - <<'PY'
import hashlib, json, os, pathlib
root=pathlib.Path(os.environ['DH_NATIVE_FIXTURE'])
pathlib.Path('/workspace/native-source-manifest.json').write_text(json.dumps({str(p.relative_to(root)):hashlib.sha256(p.read_bytes()).hexdigest() for p in root.rglob('*') if p.is_file()}))
PY
export WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1 LIBGL_ALWAYS_SOFTWARE=1 GDK_BACKEND=x11 DISPLAY=:99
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
import hashlib, json, os, pathlib
root=pathlib.Path(os.environ['DH_NATIVE_FIXTURE'])
assert {str(p.relative_to(root)):hashlib.sha256(p.read_bytes()).hexdigest() for p in root.rglob('*') if p.is_file()} == json.loads(pathlib.Path('/workspace/native-source-manifest.json').read_text())
print('PASS: native GUI source filenames and contents unchanged')
PY
echo 'PASS: regular native application checked only in isolated Docker with synthetic data'
