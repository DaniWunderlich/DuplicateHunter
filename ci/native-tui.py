"""Regular Linux TUI: scan, restart/load and terminal restoration in a real PTY."""
import fcntl
import os
import select
import struct
import subprocess
import termios
import time

binary = os.environ['DH_NATIVE_CLI']
for args, expected in [(['tui', os.environ['DH_NATIVE_FIXTURE']], b'gespeichert'), (['tui'], b'geladen.')]:
    master, slave = os.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 30, 110, 0, 0))
    original = termios.tcgetattr(slave)
    child = subprocess.Popen([binary, *args], stdin=slave, stdout=slave, stderr=slave,
                             env=dict(os.environ, TERM='xterm-256color'))
    transcript = bytearray()
    try:
        deadline = time.monotonic() + 20
        while expected not in transcript:
            assert child.poll() is None and time.monotonic() < deadline, transcript[-1800:]
            if select.select([master], [], [], .05)[0]:
                transcript.extend(os.read(master, 65536))
        os.write(master, b'\tq')
        child.wait(timeout=10)
        assert child.returncode == 0
        assert termios.tcgetattr(slave) == original
    finally:
        if child.poll() is None:
            child.kill()
            child.wait(timeout=5)
        os.close(master)
        os.close(slave)
print('PASS: native TUI scan, restart with no default roots, shared saved report and terminal restoration')
