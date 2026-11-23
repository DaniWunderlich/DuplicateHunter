"""Native-mode process checks; callers supply a disposable synthetic workspace."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

binary = os.environ['DH_NATIVE_CLI']
with tempfile.TemporaryDirectory(prefix='native-preview-') as temporary:
    home = Path(temporary)
    sources = home / 'documents'
    sources.mkdir()
    for name, content in [('original.txt', b'same'), ('anders 東京.bin', b'same'), ('unique', b'other size')]:
        (sources / name).write_bytes(content)
    before = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in sources.iterdir()}
    env = dict(os.environ, XDG_DATA_HOME=str(home / 'data'), LOCALAPPDATA=str(home / 'data'))
    env.pop('DUPLICATE_HUNTER_SANDBOX', None)
    state = home / 'data' / 'DuplicateHunter'

    def run(*args, expected=0):
        result = subprocess.run([binary, '--language', 'en', '--quiet', '--format', 'json', *map(str, args)],
                                env=env, capture_output=True, text=True, encoding='utf-8', timeout=30)
        assert result.returncode == expected, (args, result.returncode, result.stderr)
        return json.loads(result.stdout) if expected == 0 else result

    first = run('scan', home)
    assert first['total_files'] == 3 and first['potential_savings'] == 4, first
    assert len(first['duplicate_groups']) == 1
    assert (state / 'scans.sqlite').is_file()
    # A fresh process loads persisted data even when the sources are unavailable.
    moved = home / 'unavailable'
    sources.rename(moved)
    assert run('report') == first
    moved.rename(sources)
    second = run('scan', home)
    assert second['total_files'] == 3 and second['id'] != first['id']
    assert second['stats']['full_hashed'] > 0, second['stats']
    # Both saved scans remain selectable. The active database is never scanned.
    assert run('report', '--id', first['id']) == first
    run('scan', state, expected=2)
    run('--database', sources / 'must-not-create.sqlite', 'scan', sources, expected=4)
    assert not (sources / 'must-not-create.sqlite').exists()
    alias = state / 'alias.sqlite'
    os.link(sources / 'original.txt', alias)
    run('--database', alias, 'scan', sources, expected=4)
    alias.unlink()
    assert {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in sources.iterdir()} == before
    print('PASS: native CLI without sandbox flag, shared persistent database, restart/report history, state exclusion, hardlink protection and unchanged sources')
