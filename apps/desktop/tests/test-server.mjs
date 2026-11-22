// Test-only loopback server. Browser requests use the same Rust Controller as Tauri.
import { createServer } from 'node:http';
import { readFile, stat } from 'node:fs/promises';
import { resolve, extname } from 'node:path';
import { spawn } from 'node:child_process';
import { createInterface } from 'node:readline';
const root = '/workspace/browser-dist';
let child, pending = [];
function start() {
  child = spawn('/opt/gui-target/debug/desktop-test-harness', [], {stdio: ['pipe', 'pipe', 'inherit']});
  createInterface({input: child.stdout}).on('line', line => pending.shift()?.resolve(line));
  child.on('exit', () => { for (const p of pending.splice(0)) p.reject(new Error('Test harness exited')); });
}
start();
function invoke(request) {
  return new Promise((resolve, reject) => { pending.push({resolve, reject}); child.stdin.write(request + '\n'); });
}
const mime = {'.html':'text/html', '.js':'text/javascript', '.css':'text/css', '.svg':'image/svg+xml'};
const server = createServer(async (req, res) => {
  try {
    if (req.url === '/__test__/invoke' && req.method === 'POST') {
      let body = '';
      for await (const chunk of req) { body += chunk; if (body.length > 1024 * 1024) throw new Error('Request too large'); }
      const result = await invoke(body);
      res.setHeader('Content-Type','application/json'); res.end(result); return;
    }
    let path = resolve(root, '.' + decodeURIComponent((req.url ?? '/').split('?')[0]));
    if (!path.startsWith(root + '/') && path !== root) {res.writeHead(403).end(); return;}
    if (path === root || !(await stat(path).catch(() => null))?.isFile()) path = root + '/index.html';
    res.setHeader('Content-Type', mime[extname(path)] ?? 'application/octet-stream');
    res.end(await readFile(path));
  } catch (error) {res.writeHead(500, {'Content-Type':'application/json'}).end(JSON.stringify({error:String(error)}));}
});
server.listen(4173, '127.0.0.1');
for (const sig of ['SIGINT','SIGTERM']) process.on(sig, () => {child.kill(); server.close(); process.exit(0);});
