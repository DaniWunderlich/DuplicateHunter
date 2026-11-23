"""Collect cargo's exact test executable paths at image build time."""
import json, sys
paths=[]
for line in sys.stdin:
    try: event=json.loads(line)
    except json.JSONDecodeError: continue
    if event.get('reason') == 'compiler-message':
        message = event.get('message', {})
        if message.get('rendered'):
            print(message['rendered'], file=sys.stderr, end='')
    if event.get('reason')=='compiler-artifact' and event.get('profile',{}).get('test') and event.get('executable'):
        paths.append(event['executable'])
with open('/opt/sandbox/desktop-rust-tests.json','w') as output: json.dump(sorted(set(paths)),output)
if not paths: raise SystemExit('No Rust tests collected')
