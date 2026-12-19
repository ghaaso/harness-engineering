// tr-U15: the built program started beside the installed one on its own ports (lane 2, port given), reading the real store
// read-only. Measures, from the system's counters (Win32_Process kernel + user time, ReadTransferCount): the first data and
// the first whole read, then two windows of 30 s at rest or while sessions write, with the bytes appended to transcripts and
// hook logs in each window. Appends nothing anywhere. Usage: node measure-live.mjs <exe> <port> [windows]
import fs from 'node:fs'; import os from 'node:os'; import path from 'node:path'; import { spawn, spawnSync } from 'node:child_process';
const [exe, port = '7461', nWin = '3'] = process.argv.slice(2);
const sleep = (ms) => new Promise(r => setTimeout(r, ms));
function sample(pid) {
  const ps = '$p = Get-CimInstance Win32_Process -Filter "ProcessId=' + pid + '"; if ($p) { "{0} {1} {2} {3}" -f $p.KernelModeTime, $p.UserModeTime, $p.ReadTransferCount, $p.WorkingSetSize }';
  const t0 = Date.now(), r = spawnSync('powershell', ['-NoProfile', '-Command', ps], { encoding: 'utf8', timeout: 60e3, windowsHide: true }), t1 = Date.now();
  const m = /^(\d+) (\d+) (\d+) (\d+)/.exec(String(r.stdout || '').trim()); if (!m) return null;
  return { at: (t0 + t1) / 2, cpuMs: (+m[1] + +m[2]) / 1e4, readBytes: +m[3], ws: +m[4] };
}
function walkBytes(dir) { let n = 0, f = 0; const go = (d) => { let es = []; try { es = fs.readdirSync(d, { withFileTypes: true }); } catch { return; } for (const e of es) { const p = path.join(d, e.name); if (e.isDirectory()) go(p); else if (e.name.endsWith('.jsonl')) { try { n += fs.statSync(p).size; f++; } catch {} } } }; go(dir); return { n, f }; }
const repo = process.cwd();
const sizes = () => { const a = walkBytes(path.join(os.homedir(), '.claude', 'projects')), b = walkBytes(path.join(repo, '.claude', 'logs')); return { bytes: a.n + b.n, files: a.f + b.f }; };
const origin = 'http://127.0.0.1:' + port;
const data = async () => { try { const r = await fetch(origin + '/data.json', { signal: AbortSignal.timeout(60e3) }); return r.ok ? await r.json() : null; } catch { return null; } };
const env = { ...process.env, SESSION_TOOL_WINDOW: 'background', SESSION_TOOL_LANE: '2' };
const t0 = Date.now(), child = spawn(exe, ['--port', port], { env, cwd: repo, stdio: 'ignore', windowsHide: true });
const out = { exe, port, store: sizes(), samples: [] };
try {
  let pid = child.pid, firstData = null, whole = null, scope = null;
  while (Date.now() - t0 < 900e3 && whole === null) {
    const j = await data();
    if (j && firstData === null) { firstData = Date.now() - t0; out.firstDataScope = j.scope || null; }
    if (j && (!j.scope || j.scope.whole === true)) { whole = Date.now() - t0; scope = j.scope || null; }
    const s = sample(pid); if (s) out.samples.push({ t: Date.now() - t0, cpuMs: s.cpuMs, read: s.readBytes, ws: s.ws });
    await sleep(2000);
  }
  out.firstDataMs = firstData; out.firstWholeMs = whole; out.scope = scope;
  const s1 = sample(pid); out.afterFirst = s1;
  await sleep(10e3);
  out.windows = [];
  for (let i = 0; i < Number(nWin); i++) {
    const b0 = sizes(), a = sample(pid); await sleep(30e3); const b = sample(pid), b1 = sizes();
    out.windows.push({ wallMs: b.at - a.at, cpuMs: b.cpuMs - a.cpuMs, share: (b.cpuMs - a.cpuMs) / (b.at - a.at), readBytes: b.readBytes - a.readBytes, readMBps: (b.readBytes - a.readBytes) / 1e6 / ((b.at - a.at) / 1e3), appended: b1.bytes - b0.bytes, ws: b.ws });
  }
} finally { try { process.kill(child.pid); } catch {} spawnSync('taskkill', ['/PID', String(child.pid), '/T', '/F'], { windowsHide: true }); }
console.log(JSON.stringify(out, null, 1));
