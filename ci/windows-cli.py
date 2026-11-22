"""Native Windows process and sharing semantics; only invoked on hosted CI."""
import ctypes, hashlib, json, os, pathlib, subprocess
from ctypes import wintypes
assert os.name=='nt' and os.environ.get('RUNNER_ENVIRONMENT')=='github-hosted'
root=pathlib.Path(os.environ['DH_WINDOWS_ROOT'])
binary=pathlib.Path(os.environ['DH_CLI_BINARY'])
source=root/'fixtures'/'windows-cli'; source.mkdir()
for name in ['original.txt','renamed.bin']: (source/name).write_bytes(b'same')
database=root/'state'/'cli.sqlite'
def run(*args, code=0):
    result=subprocess.run([str(binary),'--database',str(database),*args],capture_output=True,text=True,encoding='utf-8',timeout=30)
    assert result.returncode==code,(result.returncode,result.stderr,result.stdout)
    return result
first=json.loads(run('--format','json','scan',str(source)).stdout)
assert first['total_files']==2 and first['potential_savings']==4
assert json.loads(run('--format','json','report').stdout)==first
assert 'files' in run('--language','en','report').stdout.lower()
run('scan',os.environ['WINDIR'],code=2)
run('tui',str(source),code=4)  # redirected output is not an interactive terminal
alias=root/'state'/'source-alias.sqlite'; os.link(source/'original.txt',alias)
denied=subprocess.run([str(binary),'--database',str(alias),'scan',str(source)],capture_output=True,timeout=30)
assert denied.returncode!=0
assert (source/'original.txt').read_bytes()==b'same'
# A genuine Windows sharing violation must remain a controlled partial scan.
kernel=ctypes.WinDLL('kernel32',use_last_error=True)
kernel.CreateFileW.argtypes=[wintypes.LPCWSTR,wintypes.DWORD,wintypes.DWORD,ctypes.c_void_p,wintypes.DWORD,wintypes.DWORD,wintypes.HANDLE]
kernel.CreateFileW.restype=wintypes.HANDLE
kernel.CloseHandle.argtypes=[wintypes.HANDLE]; kernel.CloseHandle.restype=wintypes.BOOL
handle=kernel.CreateFileW(str(source/'original.txt'),0x80000000,0,None,3,0,None)
assert handle!=ctypes.c_void_p(-1).value,ctypes.get_last_error()
try:
    partial=json.loads(run('--format','json','scan',str(source),code=1).stdout)
    assert partial['status']=='partial' and partial['errors'],partial
finally: kernel.CloseHandle(handle)
assert all(hashlib.sha256(p.read_bytes()).hexdigest()==hashlib.sha256(b'same').hexdigest() for p in source.iterdir())
print('PASS Windows CLI: real scan/report, localisation, sandbox rejection, non-TTY guard, hardlink state protection, sharing violation and unchanged source bytes')
