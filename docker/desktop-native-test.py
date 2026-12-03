"""Drive real Tauri/WebKit or Tauri/WebView2 using W3C WebDriver."""
import base64, hashlib, json, os, pathlib, subprocess, time, urllib.request, urllib.error
# Talk directly to the native driver. The tauri-driver HTTP proxy keeps pooled
# connections that WebKitWebDriver can reset; mutations must never be replayed.
BASE='http://127.0.0.1:'+('4444' if os.name=='nt' else '4445')
SESSION=None
APPLICATION=os.environ.get('DH_NATIVE_BINARY','/opt/gui-target/debug/duplicate-hunter-desktop')
FIXTURE=os.environ.get('DH_NATIVE_FIXTURE','/workspace/fixtures/desktop-demo')
LARGE_FIXTURE=os.environ.get('DH_LARGE_FIXTURE','/workspace/fixtures/desktop-large')
ARTIFACTS=pathlib.Path(os.environ.get('DH_ARTIFACTS_DIR','/workspace/screenshots'))
FORBIDDEN=os.environ.get('WINDIR','/home')
NATIVE_APP=os.environ.get('DH_NATIVE_APP')=='1'
def source_manifest():
    return {str(p):hashlib.sha256(p.read_bytes()).hexdigest()
            for root in (FIXTURE,LARGE_FIXTURE) for p in pathlib.Path(root).rglob('*') if p.is_file()}
WINDOWS_SOURCES=source_manifest() if os.name=='nt' else None
SESSION_CAPABILITIES={'capabilities':{'alwaysMatch':{'webkitgtk:browserOptions':{'binary':APPLICATION,'args':[]}}}}
if os.name=='nt':
    # Attach to the real, explicitly launched hosted app. This also preserves
    # its guarded environment and exposes startup errors before WebDriver.
    SESSION_CAPABILITIES={'capabilities':{'alwaysMatch':{
        'browserName':'webview2','ms:edgeChromium':True,
        'ms:edgeOptions':{'debuggerAddress':os.environ['DH_NATIVE_DEBUGGER']}
    }}}
def request(method, path, data=None):
    body = None if data is None else json.dumps(data).encode()
    req=urllib.request.Request(BASE+path, data=body, method=method, headers={'Content-Type':'application/json'})
    try:
        # A first WebView2 environment on a fresh VM can outlast an ordinary IPC call.
        with urllib.request.urlopen(req, timeout=120 if path=='/session' else 30) as response: value=json.load(response)['value']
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
        # Only these read-only DOM probes may be repeated after a dropped
        # keep-alive connection. Mutating IPC/WebDriver requests still fail once.
        except (RuntimeError, ConnectionError, TimeoutError, urllib.error.URLError): pass
        time.sleep(.1)
    raise AssertionError('Native wait timed out: '+script)
def click(text):
    wait('return [...document.querySelectorAll("button")].some(b=>b.textContent.trim()==='+json.dumps(text)+' && !b.disabled)')
    execute('const b=[...document.querySelectorAll("button")].find(b=>b.textContent.trim()==='+json.dumps(text)+'); b.click();')
def invoke(command, args):
    return execute('const done=arguments[arguments.length-1]; window.__TAURI_INTERNALS__.invoke(arguments[0],arguments[1]).then(value=>done({value})).catch(error=>done({error:String(error)}));',[command,args],True)
try:
    result=request('POST','/session',SESSION_CAPABILITIES)
    SESSION=result['sessionId']
    wait('return document.querySelector("#roots") !== null && !document.querySelector("#roots").disabled')
    assert not execute('return document.body.textContent.includes("Browser-Testadapter")')
    if NATIVE_APP:
        environment=invoke('desktop_environment',{})['value']
        assert environment['native'] and environment['default_roots']==[], environment
        assert execute('return [...document.querySelectorAll("button")].some(b => b.textContent.includes("Ordner hinzufügen"))')
        FORBIDDEN=str(pathlib.Path(environment['database']).parent)
        if os.name != 'nt':
            # Exercise the real GTK folder chooser through the virtual X display.
            import ctypes
            xdo=ctypes.CDLL('libxdo.so.3')
            xdo.xdo_new.argtypes=[ctypes.c_char_p]; xdo.xdo_new.restype=ctypes.c_void_p
            xdo.xdo_send_keysequence_window.argtypes=[ctypes.c_void_p,ctypes.c_ulong,ctypes.c_char_p,ctypes.c_uint]
            xdo.xdo_enter_text_window.argtypes=[ctypes.c_void_p,ctypes.c_ulong,ctypes.c_char_p,ctypes.c_uint]
            xdo.xdo_move_mouse.argtypes=[ctypes.c_void_p,ctypes.c_int,ctypes.c_int,ctypes.c_int]
            xdo.xdo_click_window.argtypes=[ctypes.c_void_p,ctypes.c_ulong,ctypes.c_int]
            xdo.xdo_free.argtypes=[ctypes.c_void_p]
            # Xvfb has no window manager to focus newly mapped GTK dialogs.
            x11=ctypes.CDLL('libX11.so.6')
            x11.XOpenDisplay.argtypes=[ctypes.c_char_p]; x11.XOpenDisplay.restype=ctypes.c_void_p
            x11.XDefaultRootWindow.argtypes=[ctypes.c_void_p]; x11.XDefaultRootWindow.restype=ctypes.c_ulong
            x11.XQueryTree.argtypes=[ctypes.c_void_p,ctypes.c_ulong,ctypes.POINTER(ctypes.c_ulong),ctypes.POINTER(ctypes.c_ulong),ctypes.POINTER(ctypes.POINTER(ctypes.c_ulong)),ctypes.POINTER(ctypes.c_uint)]
            x11.XFetchName.argtypes=[ctypes.c_void_p,ctypes.c_ulong,ctypes.POINTER(ctypes.c_char_p)]
            x11.XSetInputFocus.argtypes=[ctypes.c_void_p,ctypes.c_ulong,ctypes.c_int,ctypes.c_ulong]
            x11.XRaiseWindow.argtypes=[ctypes.c_void_p,ctypes.c_ulong]
            x11.XFlush.argtypes=[ctypes.c_void_p]
            x11.XFree.argtypes=[ctypes.c_void_p]
            x11.XCloseDisplay.argtypes=[ctypes.c_void_p]
            class XWindowAttributes(ctypes.Structure):
                _fields_=[('x',ctypes.c_int),('y',ctypes.c_int),('width',ctypes.c_int),('height',ctypes.c_int),('border_width',ctypes.c_int),('depth',ctypes.c_int),('visual',ctypes.c_void_p),('root',ctypes.c_ulong),('window_class',ctypes.c_int),('bit_gravity',ctypes.c_int),('win_gravity',ctypes.c_int),('backing_store',ctypes.c_int),('backing_planes',ctypes.c_ulong),('backing_pixel',ctypes.c_ulong),('save_under',ctypes.c_int),('colormap',ctypes.c_ulong),('map_installed',ctypes.c_int),('map_state',ctypes.c_int),('all_event_masks',ctypes.c_long),('your_event_mask',ctypes.c_long),('do_not_propagate_mask',ctypes.c_long),('override_redirect',ctypes.c_int),('screen',ctypes.c_void_p)]
            x11.XGetWindowAttributes.argtypes=[ctypes.c_void_p,ctypes.c_ulong,ctypes.POINTER(XWindowAttributes)]
            display=x11.XOpenDisplay(None)
            assert display
            def focus_folder_dialog():
                deadline=time.monotonic()+5
                while time.monotonic()<deadline:
                    root=ctypes.c_ulong(); parent=ctypes.c_ulong(); count=ctypes.c_uint()
                    children=ctypes.POINTER(ctypes.c_ulong)()
                    assert x11.XQueryTree(display,x11.XDefaultRootWindow(display),ctypes.byref(root),ctypes.byref(parent),ctypes.byref(children),ctypes.byref(count))
                    titles=[]
                    target=None
                    for i in range(count.value):
                        title=ctypes.c_char_p()
                        if x11.XFetchName(display,children[i],ctypes.byref(title)) and title.value:
                            name=title.value.decode(errors='replace'); titles.append(name)
                            attributes=XWindowAttributes()
                            if name=='Select Folder' and x11.XGetWindowAttributes(display,children[i],ctypes.byref(attributes)) and attributes.map_state==2:
                                target=children[i]
                            x11.XFree(title)
                    if children: x11.XFree(children)
                    if target:
                        x11.XRaiseWindow(display,target)
                        x11.XSetInputFocus(display,target,1,0)
                        x11.XFlush(display)
                        return
                    time.sleep(.05)
                raise AssertionError(f'GTK folder dialog not found: {titles}')
            connection=xdo.xdo_new(None)
            assert connection
            try:
                click('Ordner hinzufügen ↗')
                focus_folder_dialog()
                # The fixed virtual GTK display exposes /workspace as a sidebar location.
                assert xdo.xdo_move_mouse(connection,70,134,0)==0
                assert xdo.xdo_click_window(connection,0,1)==0
                time.sleep(.4)
                assert xdo.xdo_move_mouse(connection,300,85,0)==0
                assert xdo.xdo_click_window(connection,0,1)==0
                assert xdo.xdo_enter_text_window(connection,0,b'native-fixtures',12000)==0
                time.sleep(.3)
                assert xdo.xdo_move_mouse(connection,300,85,0)==0
                assert xdo.xdo_click_window(connection,0,1)==0
                assert xdo.xdo_move_mouse(connection,1045,799,0)==0
                assert xdo.xdo_click_window(connection,0,1)==0
                wait('return document.querySelector("#roots").value.includes("native-fixtures")')
                selected=execute('return document.querySelector("#roots").value')
                click('Ordner hinzufügen ↗')
                focus_folder_dialog()
                assert xdo.xdo_send_keysequence_window(connection,0,b'Escape',12000)==0
                wait('return !document.querySelector("#roots").disabled')
                assert execute('return document.querySelector("#roots").value')==selected
                print('PASS: real native folder chooser selected a synthetic directory')
            finally:
                xdo.xdo_free(connection)
                x11.XCloseDisplay(display)
    execute('const e=document.querySelector("#roots"); const setter=Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype,"value").set; setter.call(e,arguments[0]);e.dispatchEvent(new Event("input",{bubbles:true}));',[FIXTURE])
    click('Scan starten ↗')
    wait('return document.querySelector(".treemap svg") !== null')
    assert execute('return document.body.textContent.includes("Vollständig")')
    execute('document.querySelector(".treemap g[role=button]").dispatchEvent(new MouseEvent("click",{bubbles:true}));')
    wait('return document.querySelectorAll(".treemap g[role=button]").length > 1')
    click('Duplikate in diesem Bereich')
    wait('return document.querySelector(".groups-panel tbody button") !== null')
    execute('document.querySelector(".groups-panel tbody button").click()')
    wait('return document.querySelector(".locations button") !== null')
    assert execute('return document.querySelector(".hash").textContent.length===64')
    execute('document.querySelector(".locations button").click()')
    wait('return document.querySelector(".tile.selected") !== null')
    host=invoke('start_scan',{'request':{'roots':[FORBIDDEN],'workers':2,'max_open_files':2,'language':'de'}})
    assert 'error' in host and ('Anwendungsdaten' if NATIVE_APP else 'Container-Testverzeichnisse') in host['error'], host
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
    explorer=invoke('explorer_view',{'options':{'query':{'search':'unique.dat','min_size':'0'}}})['value']
    assert explorer['match_count']=='1', explorer
    assert explorer['matches'][0]['node']['label']=='unique.dat'
    assert sum(int(s['logical_bytes']) for s in explorer['by_type']) == int(explorer['directory']['node']['total_size'])
    sources=invoke('mounted_sources',{})['value']
    assert isinstance(sources,list) and sources, sources
    columns={'allocated':True,'files':True,'directories':True,'share':False}
    assert invoke('explorer_columns',{'columns':columns})=={'value':columns}
    execute('const b=[...document.querySelectorAll(".sidebar nav button")].find(b=>b.textContent.includes("Speicherexplorer")); b.click();')
    wait('return document.querySelector(".storage-page").offsetParent !== null && document.querySelector(".storage-page .metrics") !== null')
    execute('[...document.querySelectorAll(".storage-tabs button")].find(b=>b.textContent.trim()==="Dateitypen").click()')
    wait('return document.querySelectorAll(".statistics svg circle").length > 0')
    execute('[...document.querySelectorAll(".statistics table button")].find(b=>b.textContent.trim()==="Dokumente").click()')
    wait('return document.querySelector(".storage-table").textContent.includes("notes.md")')
    (ARTIFACTS/'native-storage.png').write_bytes(base64.b64decode(request('GET',f'/session/{SESSION}/screenshot')))
    if NATIVE_APP and os.name!='nt':
        entry=explorer['matches'][0]['node']
        assert invoke('file_path_action',{'fileId':entry['file_id'],'action':'copy'})=={'value':None}
        copied=subprocess.check_output(['xclip','-selection','clipboard','-o'],timeout=5).decode('utf-8')
        assert copied == entry['path']['display'], copied
        assert invoke('file_path_action',{'fileId':entry['file_id'],'action':'show_parent'})=={'value':None}
        arguments=pathlib.Path('/workspace/filemanager-args').read_text().splitlines()
        assert arguments==['1',str(pathlib.Path(entry['path']['display']).parent)], arguments
        print('PASS: native clipboard text and file-manager adapter arguments, no source modification')
    print('PASS: native explorer IPC, general file search, type totals, sources and shared columns')
    if NATIVE_APP:
        # The ordinary CLI opens the exact report saved by the GUI.
        report=json.loads(subprocess.check_output([os.environ['DH_NATIVE_CLI'],'--format','json','report']))
        assert any(root['display'].endswith('desktop-demo') for root in report['roots']), report['roots']
    screenshot=request('GET',f'/session/{SESSION}/screenshot')
    (ARTIFACTS/'native-tauri.png').write_bytes(base64.b64decode(screenshot))
    assert invoke('start_scan',{'request':{'roots':[LARGE_FIXTURE],'workers':2,'max_open_files':2,'language':'de'}})=={'value':None}
    assert invoke('desktop_status',{})['value']['busy']
    assert invoke('cancel_scan',{})=={'value':None}
    wait('return document.querySelector(".state-pill").textContent === "Abgebrochen"')
    if NATIVE_APP:
        request('DELETE',f'/session/{SESSION}')
        SESSION=None
        result=request('POST','/session',SESSION_CAPABILITIES)
        SESSION=result['sessionId']
        wait('return document.querySelector("#roots") !== null && !document.querySelector("#roots").disabled')
        click('Letzten Scan laden')
        wait('return document.querySelector(".state-pill").textContent === "Abgebrochen"')
        print('PASS: native GUI restart, shared CLI report and directories outside fixture allowlist')
    if WINDOWS_SOURCES is not None:
        assert WINDOWS_SOURCES and source_manifest()==WINDOWS_SOURCES, 'Windows GUI source filenames or bytes changed'
        print('PASS: Windows GUI source filenames and contents unchanged, including cancelled scan')
    print('PASS native Tauri: real '+('WebView2' if os.name=='nt' else 'WebKit')+' window, scan IPC, progress/completion, treemap, groups, file reveal, SQLite reload, cancellation and access boundaries')
except Exception:
    if NATIVE_APP and os.name!='nt':
        try:
            import ctypes, struct, zlib
            class XImage(ctypes.Structure):
                _fields_=[('width',ctypes.c_int),('height',ctypes.c_int),('xoffset',ctypes.c_int),('format',ctypes.c_int),('data',ctypes.c_void_p),('byte_order',ctypes.c_int),('bitmap_unit',ctypes.c_int),('bitmap_bit_order',ctypes.c_int),('bitmap_pad',ctypes.c_int),('depth',ctypes.c_int),('bytes_per_line',ctypes.c_int),('bits_per_pixel',ctypes.c_int)]
            library=ctypes.CDLL('libX11.so.6')
            library.XOpenDisplay.argtypes=[ctypes.c_char_p]; library.XOpenDisplay.restype=ctypes.c_void_p
            library.XDefaultRootWindow.argtypes=[ctypes.c_void_p]; library.XDefaultRootWindow.restype=ctypes.c_ulong
            library.XGetImage.argtypes=[ctypes.c_void_p,ctypes.c_ulong,ctypes.c_int,ctypes.c_int,ctypes.c_uint,ctypes.c_uint,ctypes.c_ulong,ctypes.c_int]; library.XGetImage.restype=ctypes.POINTER(XImage)
            library.XDestroyImage.argtypes=[ctypes.POINTER(XImage)]
            library.XCloseDisplay.argtypes=[ctypes.c_void_p]
            screen=library.XOpenDisplay(None)
            capture=library.XGetImage(screen,library.XDefaultRootWindow(screen),0,0,1440,1000,ctypes.c_ulong(-1),2)
            frame=capture.contents
            assert frame.bits_per_pixel==32 and frame.byte_order==0
            pixels=ctypes.string_at(frame.data,frame.bytes_per_line*frame.height)
            rgba=bytearray(pixels); rgba[0::4]=pixels[2::4]; rgba[2::4]=pixels[0::4]; rgba[3::4]=b'\xff'*(len(pixels)//4)
            rows=b''.join(b'\0'+rgba[y*frame.bytes_per_line:y*frame.bytes_per_line+frame.width*4] for y in range(frame.height))
            def chunk(kind,value): return struct.pack('!I',len(value))+kind+value+struct.pack('!I',zlib.crc32(kind+value))
            (ARTIFACTS/'native-display-failure.png').write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('!2I5B',frame.width,frame.height,8,6,0,0,0))+chunk(b'IDAT',zlib.compress(rows))+chunk(b'IEND',b''))
            library.XDestroyImage(capture); library.XCloseDisplay(screen)
        except Exception as error: print('Display capture failed:',error)
    if SESSION:
        try:
            screenshot=request('GET',f'/session/{SESSION}/screenshot')
            (ARTIFACTS/'native-failure.png').write_bytes(base64.b64decode(screenshot))
        except Exception: pass
    raise
finally:
    if SESSION: request('DELETE',f'/session/{SESSION}')
