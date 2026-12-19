// tr-U15: the built program on a copy of the main fixture (never the real store) while a writer appends lines to the newest
// transcript, about 2 KB a second (the telemetry of 7 December: 472,988 bytes in 233 s). Windows of 30 s: process CPU time,
// bytes read, bytes appended; and the time from an append to the data event that takes it in. Usage: node measure-write.mjs <exe> <port>
import fs from 'node:fs'; import os from 'node:os'; import path from 'node:path'; import { spawn, spawnSync } from 'node:child_process';
const CK = 'C:/rust-work/units/tr-U15/docs/program/monitor/round9/migration/checks/';
const { sampleProc, logBytes, lineToAppend } = await import('file:///' + CK + 'rest-read.mjs');
const [exe, port = '7462'] = process.argv.slice(2);
const sleep = (ms) => new Promise(r => setTimeout(r, ms));
const fxDir = 'C:/rust-work/fixtures/20261124T1708Z', dir = fs.mkdtempSync(path.join(os.tmpdir(), 'tr-u15-fx-'));
fs.cpSync(fxDir, dir, { recursive: true });
const now = JSON.parse(fs.readFileSync(path.join(dir, 'fixture.json'), 'utf8')).now, origin = 'http://127.0.0.1:' + port;
const dataJson = async () => { try { const r = await fetch(origin + '/data.json', { signal: AbortSignal.timeout(60e3) }); return r.ok ? await r.json() : null; } catch { return null; } };
const args = ['--home', path.join(dir, 'home'), '--repo', path.join(dir, 'repo'), '--logs', path.join(dir, 'repo', '.claude', 'logs'), '--now', String(now), '--port', port];
const child = spawn(exe, args, { env: { ...process.env, SESSION_TOOL_WINDOW: 'background', SESSION_TOOL_LANE: '2' }, stdio: 'ignore', windowsHide: true });
const out = { fixture: fxDir, startBytes: logBytes(dir) };
const t0 = Date.now();
try {
  let whole = null; while (Date.now() - t0 < 300e3 && whole === null) { const j = await dataJson(); if (j && (!j.scope || j.scope.whole)) whole = Date.now() - t0; else await sleep(500); }
  out.firstWholeMs = whole; await sleep(10e3);
  // event stream listener: time of each data event
  const events = []; const ac = new AbortController();
  (async () => { try { const r = await fetch(origin + '/live', { signal: ac.signal }); const rd = r.body.getReader(), dec = new TextDecoder(); let buf = ''; for (;;) { const { value, done } = await rd.read(); if (done) break; buf += dec.decode(value); let i; while ((i = buf.indexOf('\n\n')) >= 0) { const blk = buf.slice(0, i); buf = buf.slice(i + 2); const m = /^event: (\S+)/m.exec(blk); if (m) events.push({ ev: m[1], at: Date.now() }); } } } catch {} })();
  // rest window first (0 appended), then two writing windows
  out.windows = [];
  for (const mode of ['rest', 'write', 'write']) {
    const b0 = logBytes(dir), a0 = Date.now(), c0 = sampleProc(child.pid); let n = 0, lat = [];
    const until = a0 + 30e3;
    if (mode === 'write') {
      while (Date.now() < until) { const l = lineToAppend(dir, Date.now()); const e0 = events.length, at = Date.now(); fs.appendFileSync(l.file, l.text); n++; await sleep(250); const hit = events.slice(e0).find(e => e.ev === 'data'); if (hit) lat.push(hit.at - at); }
    } else await sleep(30e3);
    const c1 = sampleProc(child.pid), b1 = logBytes(dir), wall = Date.now() - a0;
    out.windows.push({ mode, wallMs: wall, share: (c1.cpuMs - c0.cpuMs) / wall, cpuMs: c1.cpuMs - c0.cpuMs, readBytes: c1.readBytes - c0.readBytes, appended: b1 - b0, lines: n, dataEvents: events.filter(e => e.ev === 'data' && e.at >= a0).length, appendToDataMs: lat.length ? { n: lat.length, min: Math.min(...lat), median: lat.sort((x, y) => x - y)[lat.length >> 1], max: Math.max(...lat) } : null });
  }
  ac.abort();
} finally { spawnSync('taskkill', ['/PID', String(child.pid), '/T', '/F'], { windowsHide: true }); await sleep(1500); try { fs.rmSync(dir, { recursive: true, force: true }); } catch {} }
console.log(JSON.stringify(out, null, 1));
