"""Compare independently produced Linux and Windows acceptance records."""
import argparse, json, pathlib

def compare(linux, windows):
    if linux.get('schema_version') != 1 or windows.get('schema_version') != 1:
        raise ValueError('Missing or unsupported acceptance schema')
    if linux.get('platform') != 'linux' or windows.get('platform') != 'windows':
        raise ValueError('Reports must come from distinct Linux and Windows executions')
    if not linux.get('semantic') or linux['semantic'] != windows.get('semantic'):
        raise ValueError('Linux and Windows semantic results differ')
    return linux['semantic']

if __name__ == '__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('linux', type=pathlib.Path); parser.add_argument('windows', type=pathlib.Path)
    args=parser.parse_args()
    compare(json.loads(args.linux.read_text(encoding='utf-8')), json.loads(args.windows.read_text(encoding='utf-8')))
    print('PASS: independently executed Linux/Windows fixture, metrics, SQLite and navigation agree')
