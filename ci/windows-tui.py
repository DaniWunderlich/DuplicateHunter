"""Real ConPTY sessions; this is not a captured noninteractive CLI invocation."""
import os, pathlib, select, sqlite3, sys, time
from winpty import Backend, PtyProcess
root=pathlib.Path(os.environ['DH_WINDOWS_ROOT'])
binary=os.environ['DH_CLI_BINARY']
database=root/'state'/'tui.sqlite'
source=root/'fixtures'/'desktop-demo'
def session(name,args,marker,keys):
    child=PtyProcess.spawn([sys.executable,str(pathlib.Path(__file__).with_name('windows-tui-child.py')),'--database',str(database),*args],env=dict(os.environ),dimensions=(30,110),backend=Backend.ConPTY)
    transcript=''; acted=False; deadline=time.monotonic()+30
    try:
        while child.isalive() or select.select([child.fileobj],[],[],0)[0]:
            if time.monotonic()>deadline: raise AssertionError((name,'timeout',transcript[-1000:]))
            if select.select([child.fileobj],[],[],.05)[0]:
                try: transcript+=child.read(65536)
                except EOFError: break
            if not acted and marker in transcript:
                child.write(keys); acted=True
        assert acted,(name,transcript[-1500:])
        assert child.wait()==0,(name,child.exitstatus,transcript[-1500:])
        assert 'DH_CONSOLE_RESTORED' in transcript,(name,transcript[-1000:])
        print('PASS Windows ConPTY:',name)
    finally: child.close(force=True)
session('scan and quit',['tui',str(source)],'gespeichert','q')
session('saved English report',['--language','en','tui'],'loaded.','q')
session('active cancellation',['tui',str(root/'fixtures'/'desktop-large')],'Esc/Ctrl+C','\x03q')
with sqlite3.connect(database) as db: assert db.execute('SELECT status FROM scans ORDER BY rowid DESC LIMIT 1').fetchone()[0]=='"cancelled"'
