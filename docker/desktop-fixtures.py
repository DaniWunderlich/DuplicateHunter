"""Synthetic GUI data only; this script is run inside the isolated container."""
from pathlib import Path
import os
fixture_base = Path(os.environ.get('DH_FIXTURE_BASE', '/workspace/fixtures'))
base = fixture_base/'desktop-demo'
for name in ['downloads', 'backup', 'photos', 'archive']:
    (base/name).mkdir(parents=True, exist_ok=True)
content = b'Duplicate Hunter sample document\n' * 256
(base/'downloads/original.txt').write_bytes(content)
(base/'backup/renamed.bin').write_bytes(content)
(base/'downloads/unique.dat').write_bytes(b'unique notes\n' * 360)
(base/'photos/landscape.raw').write_bytes(b'landscape\n' * 1800)
(base/'photos/copy.raw').write_bytes(b'landscape\n' * 1800)
(base/'archive/notes.md').write_bytes(b'archived notes\n' * 1100)
(base/'empty-a').touch()
(base/'empty-b').touch()
(base/'downloads/tiny').mkdir(exist_ok=True)
for i in range(12): (base/f'downloads/tiny/item-{i}.txt').write_bytes(b'x')
for i in range(12): (base/f'tiny-direct-{i}.txt').write_bytes(b'x')
large=fixture_base/'desktop-large'
large.mkdir(exist_ok=True)
for i in range(8):
    with (large/f'large-{i}.bin').open('wb') as file: file.truncate(64*1024*1024)
# Enough real directory traversal for a person/browser to request cancellation
# while discovery is still active; no artificial delay in the production engine.
for i in range(30000): (large/f'empty-{i:05}').touch()
Path(os.environ.get('DH_STATE_BASE', '/workspace/state')).mkdir(exist_ok=True)
Path(os.environ.get('DH_ARTIFACTS_DIR', '/workspace/screenshots')).mkdir(exist_ok=True)
