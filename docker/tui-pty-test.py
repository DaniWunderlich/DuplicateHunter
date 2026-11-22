"""Exercise the real binary and terminal restoration inside the Linux sandbox."""
import errno
import fcntl
import os
import pathlib
import select
import signal
import sqlite3
import struct
import subprocess
import tempfile
import termios
import time

BASE = pathlib.Path('/workspace/fixtures')
STATE = pathlib.Path('/workspace/state')
BASE.mkdir(exist_ok=True)
STATE.mkdir(exist_ok=True)


def run_case(name, args, expected, action, command=None):
    master, slave = os.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 30, 110, 0, 0))
    original = termios.tcgetattr(slave)
    env = dict(os.environ, TERM='xterm-256color')
    child = subprocess.Popen([*(command or ['/usr/local/bin/dphunt']), *args], stdin=slave, stdout=slave, stderr=slave, env=env)
    transcript = bytearray()
    acted = False
    deadline = time.monotonic() + 15
    try:
        while child.poll() is None or select.select([master], [], [], 0)[0]:
            if time.monotonic() > deadline:
                raise AssertionError(f'{name}: TUI timed out: {transcript[-1500:]!r}')
            if select.select([master], [], [], 0.05)[0]:
                try:
                    chunk = os.read(master, 65536)
                except OSError as error:
                    if error.errno == errno.EIO:
                        break
                    raise
                if not chunk:
                    break
                transcript.extend(chunk)
            if not acted and expected in transcript:
                action(master, child)
                acted = True
            if child.poll() is not None:
                break
        child.wait(timeout=5)
        assert acted, f'{name}: expected frame not observed: {transcript[-1800:]!r}'
        assert child.returncode == 0, (name, child.returncode, transcript[-1500:])
        assert termios.tcgetattr(slave) == original, f'{name}: terminal attributes were not restored'
        assert b'\x1b[?1049h' in transcript and b'\x1b[?1049l' in transcript, f'{name}: alternate screen not restored'
        assert b'\x1b[?25h' in transcript, f'{name}: cursor not restored'
        print(f'PASS PTY: {name}')
    finally:
        if child.poll() is None:
            child.kill()
            child.wait(timeout=5)
        os.close(master)
        os.close(slave)


with tempfile.TemporaryDirectory(dir=BASE) as root, tempfile.TemporaryDirectory(dir=STATE) as state:
    root = pathlib.Path(root)
    state = pathlib.Path(state)
    (root / 'original.txt').write_bytes(b'same')
    (root / 'copy.bin').write_bytes(b'same')
    database = state / 'scans.sqlite'
    common = ['--database', str(database)]
    run_case('scan and normal quit', [*common, 'tui', str(root)], b'gespeichert', lambda fd, child: os.write(fd, b'q'))
    assert (root / 'original.txt').read_bytes() == b'same'
    run_case('load saved scan and signal exit', [*common, '--language', 'en', 'tui'], b'loaded.', lambda fd, child: child.send_signal(signal.SIGTERM))
    run_case('worker error leaves TUI usable', [*common, 'tui', str(root / 'missing')], b'fehlgeschlagen', lambda fd, child: os.write(fd, b'q'))
    run_case('interactive demo bootstrap', ['--database', str(state / 'demo.sqlite')], b'gespeichert', lambda fd, child: os.write(fd, b'q'), command=['bash', '/opt/sandbox/tui-demo.sh'])
    for index in range(8):
        with (root / f'large-{index}').open('wb') as file:
            file.truncate(64 * 1024 * 1024)
    run_case('cancel active scan and quit', [*common, 'tui', str(root)], b'Esc/Ctrl+C', lambda fd, child: os.write(fd, b'\x03q'))
    with sqlite3.connect(database) as connection:
        status = connection.execute('SELECT status FROM scans ORDER BY rowid DESC LIMIT 1').fetchone()[0]
        assert status == '"cancelled"', status

print('PASS: real TUI processes, saved report, errors, signal exit, cancellation and terminal restoration')
