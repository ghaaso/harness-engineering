// tr-U16: starts the built server on a home (a linked home, so its cache file is its own and nothing is written to the
// store), waits for the whole read, then for the cache file to be written, and reports the time to the first data and to
// the whole data, the bytes the process read (Win32_Process ReadTransferCount), the server's own "bytes parsed" lines and
// the cache file. Usage: node measure-start.mjs <exe> <port> <home> <repo> <front> [label]
import fs from 'node:fs'; import path from 'node:path'; import { spawn, spawnSync } from 'node:child_process';
const [exe, port, home, repo, front, label = ''] = process.argv.slice(2);
const sleep = (ms) => new Promise(r => setTimeout(r, ms));
function readBytes(pid) {
  const ps = '$p = Get-CimInstance Win32_Process -Filter "ProcessId=' + pid + '"; if ($p) { "{0} {1} {2}" -f $p.ReadTransferCount, $p.KernelModeTime, $p.UserModeTime }';
  const r = spawnSync('powershell', ['-NoProfile', '-Command', ps], { encoding: 'utf8', timeout: 60e3, windowsHide: true });
  const m = /^(\d+) (\d+) (\d+)/.exec(String(r.stdout || '').trim());
  return m ? { read: +m[1], cpuMs: (+m[2] + +m[3]) / 1e4 } : null;
}
const cacheFile = path.join(home, 'AppData', 'Local', 'dev.harness.session-tool', 'read-cache.bin');
const stat = () => { try { const s = fs.statSync(cacheFile); return { size: s.size, mtimeMs: s.mtimeMs }; } catch { return null; } };
const before = stat();
const origin = 'http://127.0.0.1:' + port;
const data = async () => { try { const r = await fetch(origin + '/data.json', { signal: AbortSignal.timeout(60e3) }); return r.ok ? await r.json() : null; } catch { return null; } };
let err = '';
const t0 = Date.now();
const child = spawn(exe, ['--port', port, '--home', home, '--repo', repo, '--front', front], { stdio: ['ignore', 'ignore', 'pipe'], windowsHide: true });
child.stderr.on('data', (b) => { err += b.toString(); });
const out = { label, exe, home, cacheBefore: before };
try {
  let firstData = null, whole = null;
  while (Date.now() - t0 < 900e3 && whole === null) {
    const j = await data();
    if (j && firstData === null) firstData = Date.now() - t0;
    if (j && (!j.scope || j.scope.whole === true)) whole = Date.now() - t0;
    if (whole === null) await sleep(250);
  }
  out.firstDataMs = firstData; out.wholeMs = whole; out.atWhole = readBytes(child.pid);
  const w0 = Date.now();
  while (Date.now() - w0 < 30e3) { const s = stat(); if (s && (!before || s.mtimeMs !== before.mtimeMs)) break; await sleep(250); }
  await sleep(1000);
  out.afterSave = readBytes(child.pid); out.cacheAfter = stat();
} finally { spawnSync('taskkill', ['/PID', String(child.pid), '/T', '/F'], { windowsHide: true }); }
await sleep(300);
out.log = err.split('\n').filter(l => /read step|cache|http:/.test(l));
console.log(JSON.stringify(out, null, 1));
