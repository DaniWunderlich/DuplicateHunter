"""Drive the real Linux WebKit Tauri process using W3C WebDriver, no browser mock."""
import base64, json, os, pathlib, time, urllib.request, urllib.error
BASE='http://127.0.0.1:4444'
SESSION=None
APPLICATION=os.environ.get('DH_NATIVE_BINARY','/opt/gui-target/debug/duplicate-hunter-desktop')
FIXTURE=os.environ.get('DH_NATIVE_FIXTURE','/workspace/fixtures/desktop-demo')
LARGE_FIXTURE=os.environ.get('DH_LARGE_FIXTURE','/workspace/fixtures/desktop-large')
ARTIFACTS=pathlib.Path(os.environ.get('DH_ARTIFACTS_DIR','/workspace/screenshots'))
FORBIDDEN=os.environ.get('WINDIR','/home')
def request(method, path, data=None):
    body = None if data is None else json.dumps(data).encode()
    req=urllib.request.Request(BASE+path, data=body, method=method, headers={'Content-Type':'application/json'})
    try:
        with urllib.request.urlopen(req, timeout=30) as response: value=json.load(response)['value']
    except urllib.error.HTTPError as error:
        raise RuntimeError(error.read().decode()) from error
    return value
def execute(script, args=None, asynchronous=False):
    return request('POST',f'/session/{SESSION}/execute/'+('async' if asynchronous else 'sync'),{'script':script,'args':args or []})
def wait(script):
    deadline=time.monotonic()+20
    while time.monotonic()<deadline:
        try:
            value=execute(script)
            if value: return value
        except RuntimeError: pass
        time.sleep(.1)
    raise AssertionError('Native wait timed out: '+script)
def click(text):
    wait('return [...document.querySelectorAll("button")].some(b=>b.textContent.trim()==='+json.dumps(text)+' && !b.disabled)')
    execute('const b=[...document.querySelectorAll("button")].find(b=>b.textContent.trim()==='+json.dumps(text)+'); b.click();')
def invoke(command, args):
    return execute('const done=arguments[arguments.length-1]; window.__TAURI_INTERNALS__.invoke(arguments[0],arguments[1]).then(value=>done({value})).catch(error=>done({error:String(error)}));',[command,args],True)
try:
    result=request('POST','/session',{'capabilities':{'alwaysMatch':{'tauri:options':{'application':APPLICATION}}}})
    SESSION=result['sessionId']
    wait('return document.querySelector("#roots") !== null && !document.querySelector("#roots").disabled')
    assert not execute('return document.body.textContent.includes("Browser-Testadapter")')
    execute('const e=document.querySelector("#roots"); const setter=Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype,"value").set; setter.call(e,arguments[0]);e.dispatchEvent(new Event("input",{bubbles:true}));',[FIXTURE])
    click('Scan starten ↗')
    wait('return document.querySelector(".treemap svg") !== null')
    assert execute('return document.body.textContent.includes("Vollständig")')
    execute('document.querySelector(".treemap g[role=button]").dispatchEvent(new MouseEvent("click",{bubbles:true}));')
    wait('return document.querySelectorAll(".treemap g[role=button]").length > 1')
    click('Duplikate in diesem Bereich')
    wait('return document.querySelector("tbody button") !== null')
    execute('document.querySelector("tbody button").click()')
    wait('return document.querySelector(".locations button") !== null')
    assert execute('return document.querySelector(".hash").textContent.length===64')
    execute('document.querySelector(".locations button").click()')
    wait('return document.querySelector(".tile.selected") !== null')
    host=invoke('start_scan',{'request':{'roots':[FORBIDDEN],'workers':2,'max_open_files':2,'language':'de'}})
    assert 'error' in host and 'Container-Testverzeichnisse' in host['error'], host
    forbidden=invoke('plugin:fs|read_text_file',{'path':'/etc/passwd'})
    assert 'error' in forbidden, forbidden
    saved=invoke('desktop_status',{})['value']
    invoke('load_report',{'language':'en'})
    wait('return !document.querySelector(".progress-panel")')
    deadline=time.monotonic()+10
    while time.monotonic()<deadline:
        current=invoke('desktop_status',{})['value']
        if not current['busy'] and current['revision']!=saved['revision']: break
        time.sleep(.05)
    else: raise AssertionError('Native saved-report load timed out')
    assert current['has_scan'] and current['error'] is None, current
    screenshot=request('GET',f'/session/{SESSION}/screenshot')
    (ARTIFACTS/'native-tauri.png').write_bytes(base64.b64decode(screenshot))
    assert invoke('start_scan',{'request':{'roots':[LARGE_FIXTURE],'workers':2,'max_open_files':2,'language':'de'}})=={'value':None}
    assert invoke('desktop_status',{})['value']['busy']
    assert invoke('cancel_scan',{})=={'value':None}
    wait('return document.querySelector(".state-pill").textContent === "Abgebrochen"')
    print('PASS native Tauri: real WebKit window, scan IPC, progress/completion, treemap, groups, file reveal, SQLite reload, cancellation and denied host/filesystem access')
finally:
    if SESSION: request('DELETE',f'/session/{SESSION}')
