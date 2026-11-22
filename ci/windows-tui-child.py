"""Run inside ConPTY and check console modes before/after the real Rust TUI."""
import ctypes, os, subprocess, sys
from ctypes import wintypes
kernel=ctypes.WinDLL('kernel32',use_last_error=True)
kernel.GetStdHandle.argtypes=[wintypes.DWORD]; kernel.GetStdHandle.restype=wintypes.HANDLE
kernel.GetConsoleMode.argtypes=[wintypes.HANDLE,ctypes.POINTER(wintypes.DWORD)]; kernel.GetConsoleMode.restype=wintypes.BOOL
def modes():
    result=[]
    for stream in [-10,-11]:
        value=wintypes.DWORD()
        assert kernel.GetConsoleMode(kernel.GetStdHandle(stream),ctypes.byref(value)),ctypes.get_last_error()
        result.append(value.value)
    return result
before=modes()
child=subprocess.run([os.environ['DH_CLI_BINARY'],*sys.argv[1:]])
assert child.returncode==0,child.returncode
assert modes()==before,(before,modes())
print('DH_CONSOLE_RESTORED',flush=True)
