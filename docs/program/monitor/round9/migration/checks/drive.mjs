// The page driver of the floor checks (CHECKS.md 2.2): headless Edge over its debugging port, as tool/src/shoot.mjs drives
// it, nothing installed. One Edge and one target server at a time; both are stopped when the runner exits.
//   replay(ctx)            today's server (or the build) on the replay, the page at ?replay&paused=1&t=03:29&dry=1
//   live(ctx, fixtureDir)  the target live on a fixture (CHECKS.md 2.5), "now" fixed at the fixture's moment and running on
// Port 9341 for Edge (shoot.mjs keeps 9339), the target on targets.json today.port (7419) or the build's own address.
// Lanes (step 2.0, RUST-RUN.md section 1, first row): the ports are a setting of the process, LANE, taken from its slot of the
// `lane-page` queue (kit-queue --dir <main checkout>/.harness/lane-page, capacity 4). Slot 1 keeps 7419 and 9341 (and the build's
// own window, attached on build.debugPort 9342): everything as before. Slots 2 to 4 take free ports, never 7419, 7449 (the
// program's one-copy port), 9339, 9341, 9342, 9343 or 9349; on them the build's page is served by the build's own server
// (targets.json build.serverExe, which takes --port; the window loads that same server's page) and driven by headless Edge on
// the slot's port, because only one copy of the program can run. Checks that measure the program itself (its window's
// frames, start-up, memory, sockets) are kept on slot 1 by the runner (run.mjs, LANE_ONLY_1), which refuses them elsewhere.
//   CHECKS_LANE_LABEL=<label>: the slot is the one whose owner.json in the lane-page folder (CHECKS_LANE_DIR) names that label
//   CHECKS_LANE_SLOT=<0..3>:   the slot given directly (no queue: the caller answers for the ports)
// The page tests in four shards, each on its own slot: kit-queue --dir <lane-page> --label pages-<k> -- node --test
//   --test-shard=<k>/4 pages.test.mjs, with CHECKS_LANE_LABEL=pages-<k> in the environment.
import { spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import net from 'node:net';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { HERE, ROOT, TOOL, RW, sleep, cannot, targets, walk } from './lib.mjs';

export const EDGE = 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe';

// ---- the lane of this process: slot 0 is lane 1
export const LANE = { slot: 0, server: 7419, edge: 9341, error: null };
export const RESERVED_PORTS = new Set([7419, 7449, 9339, 9341, 9342, 9343, 9349]);
export const laneDir = () => process.env.CHECKS_LANE_DIR || path.join(ROOT, '.harness', 'lane-page');
// the index of the lane-page slot whose owner.json names label, or null
export function slotOf(label, dir = laneDir()) {
  let names = []; try { names = fs.readdirSync(dir); } catch { return null; }
  for (const n of names) {
    const m = /^slot-(\d+)$/.exec(n); if (!m) continue;
    try { if (JSON.parse(fs.readFileSync(path.join(dir, n, 'owner.json'), 'utf8')).label === label) return Number(m[1]); } catch { /* being made or gone */ }
  }
  return null;
}
function freePort(not) {
  return new Promise((res, rej) => { const s = net.createServer(); s.once('error', rej); s.listen(0, '127.0.0.1', () => { const p = s.address().port; s.close(() => res(p)); }); })
    .then((p) => (RESERVED_PORTS.has(p) || not.has(p) ? freePort(not) : p));
}
export async function useLane(slot) {
  if (!Number.isInteger(slot) || slot < 0 || slot > 3) { LANE.error = 'lane slot ' + slot + ' is not 0 to 3'; return LANE; }
  LANE.slot = slot; LANE.error = null;
  if (slot === 0) { LANE.server = 7419; LANE.edge = 9341; } else { LANE.server = await freePort(new Set()); LANE.edge = await freePort(new Set([LANE.server])); }
  return LANE;
}
const laneNeeded = () => { if (LANE.error) cannot('lane: ' + LANE.error); };
if (process.env.CHECKS_LANE_LABEL) {
  const label = process.env.CHECKS_LANE_LABEL, s = slotOf(label);
  if (s === null) LANE.error = 'no slot of ' + laneDir() + ' names the label ' + label; else await useLane(s);
} else if (process.env.CHECKS_LANE_SLOT !== undefined) await useLane(Number(process.env.CHECKS_LANE_SLOT));
// the build's page on a slot other than 1: the build's server on the slot's port. The program serves the page it was built with
// (front/index.html, built in); the server serves --front's index.html, so the lane copies build.frontDir's page into a folder
// of its own (the outbox is written there too) and refuses when that page is newer than the program, or the server program is
// older than its sources (crates/server, crates/reader): lanes 2 to 4 would then check another page or another server
let laneFront = null;
const mtime = (f) => { try { return fs.statSync(f).mtimeMs; } catch { return 0; } };
function laneBuild(b, fx, v) {
  const lane = 'lane ' + (LANE.slot + 1);
  if (!b.serverExe) cannot('not built: targets.json build.serverExe (' + lane + ' serves the build page from the build\'s server)');
  if (!fs.existsSync(b.serverExe)) cannot('not built: ' + b.serverExe + ' does not exist');
  const page = b.frontDir ? path.join(b.frontDir, 'index.html') : '';
  if (!page || !fs.existsSync(page)) cannot('not built: targets.json build.frontDir holds no index.html (' + lane + ' serves that page)');
  if (mtime(page) > mtime(b.exe)) cannot(lane + ': ' + page + ' is newer than the program ' + b.exe + ' (it would check another page): rebuild, or run on one lane');
  const src = [...walk(path.join(RW, 'crates', 'server')), ...walk(path.join(RW, 'crates', 'reader'))].reduce((m, f) => Math.max(m, mtime(f)), 0);
  if (src > mtime(b.serverExe)) cannot(lane + ': ' + b.serverExe + ' is older than the sources of crates/server or crates/reader: rebuild it, or run on one lane');
  if (!laneFront) { laneFront = fs.mkdtempSync(path.join(os.tmpdir(), 'checks-lane-front-')); fs.copyFileSync(page, path.join(laneFront, 'index.html')); }
  const args = fx ? b.liveArgs.map((a) => fill(a, v)) : [];
  if (!args.includes('--port')) args.push('--port', String(LANE.server));
  if (!args.includes('--front')) args.push('--front', laneFront);
  if (!args.includes('--repo')) args.push('--repo', process.cwd());   // as the program does when no --repo is given
  return { exe: b.serverExe, args, origin: 'http://127.0.0.1:' + LANE.server };
}
const kids = new Set();
process.on('exit', () => { for (const k of kids) { try { k.kill(); } catch { /* gone */ } } });
export function track(p) { kids.add(p); p.on('exit', () => kids.delete(p)); return p; }
export const fill = (s, v) => String(s).replace(/\{(\w+)\}/g, (m, k) => (v[k] !== undefined ? String(v[k]) : m));

export function busy(port) {
  return new Promise((res) => { const s = net.connect({ host: '127.0.0.1', port }); s.setTimeout(800); s.on('connect', () => { s.destroy(); res(true); }); s.on('error', () => res(false)); s.on('timeout', () => { s.destroy(); res(false); }); });
}
async function answers(url, ms) { const end = Date.now() + ms; while (Date.now() < end) { try { const r = await fetch(url, { signal: AbortSignal.timeout(2000) }); if (r.ok) return true; } catch { /* not up yet */ } await sleep(200); } return false; }
export function fixtureNow(dir) { try { return JSON.parse(fs.readFileSync(path.join(dir, 'fixture.json'), 'utf8')).now; } catch { cannot('no fixture.json in ' + dir); } }

// Starts the target. kind 'replay' or a fixture folder. Returns { origin, url, pid, proc, t0, stop, out() }.
export async function startServer(ctx, kind, extraEnv = {}) {
  laneNeeded();
  const t = ctx.targets || targets(), fx = kind === 'replay' ? null : kind, now = fx ? fixtureNow(fx) : null, lp = LANE.slot === 0 ? 7419 : LANE.server;
  const v = fx ? { home: path.join(fx, 'home'), repo: path.join(fx, 'repo'), logs: path.join(fx, 'repo', '.claude', 'logs'), now, port: lp } : { port: lp };
  let p, origin, t0 = Date.now(), out = '';
  if (ctx.target === 'today') {
    const port = LANE.slot === 0 ? Number((t.today || {}).port) || 7419 : LANE.server; v.port = port; origin = 'http://127.0.0.1:' + port;
    if (await busy(port)) cannot('port ' + port + ' is in use: stop the running tool (or the other check) first');
    const env = { ...process.env, PORT: String(port), ...extraEnv };
    if (fx) Object.assign(env, { USERPROFILE: v.home, HOME: v.home, HOOK_LOGS: v.logs, FIXED_NOW: String(now), NODE_OPTIONS: '--import=' + pathToFileURL(path.join(HERE, 'shift-now.mjs')).href });
    t0 = Date.now(); p = track(spawn(process.execPath, [path.join(TOOL, 'server.mjs')], { env, stdio: ['ignore', 'pipe', 'pipe'], windowsHide: true }));
  } else {
    const b = t.build || {};
    if (!b.exe) cannot('not built: the Rust program is not built (targets.json build.exe is empty)');
    if (!fs.existsSync(b.exe)) cannot('not built: ' + b.exe + ' does not exist');
    if (!b.pageUrl) cannot('not built: targets.json build.pageUrl (how the checks reach the program page) is empty');
    if (fx && !b.liveArgs) cannot('not built: targets.json build.liveArgs (the arguments that point the program at a fixture and fix "now") is empty');
    if (LANE.slot > 0) {                                                       // lanes 2 to 4: the build's server, headless Edge
      const L = laneBuild(b, fx, v); origin = L.origin;
      if (await busy(LANE.server)) cannot('port ' + LANE.server + ' (lane ' + (LANE.slot + 1) + ') is in use');
      t0 = Date.now(); p = track(spawn(L.exe, L.args, { env: { ...process.env, ...(b.env || {}), ...extraEnv }, stdio: ['ignore', 'pipe', 'pipe'], windowsHide: true }));
    } else {
    origin = new URL(b.pageUrl).origin;
    // step 0.4 (F7): with build.debugPort the program's WebView2 opens that debugging port and the checks attach to its page
    const dbg = attachPort(ctx), wv = dbg ? { WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: '--remote-debugging-port=' + dbg } : {};
    if (dbg && (await busy(dbg))) cannot('port ' + dbg + ' (build.debugPort) is in use: stop the running program first');
    t0 = Date.now(); p = track(spawn(b.exe, (fx ? b.liveArgs : b.args || []).map((a) => fill(a, v)), { env: { ...process.env, ...(b.env || {}), ...wv, ...extraEnv }, stdio: ['ignore', 'pipe', 'pipe'], windowsHide: true }));
    }
  }
  const keep = (d) => { out = (out + d).slice(-20000); }; p.stdout.on('data', keep); p.stderr.on('data', keep);
  if (!(await answers(origin + '/', 30e3))) { p.kill(); cannot((ctx.target === 'today' ? "today's server" : 'the Rust program') + ' did not answer at ' + origin + ' (' + out.trim().split('\n').slice(-1)[0] + ')'); }
  return { origin, url: origin + '/' + (fx ? '?dry=1' : '?replay&paused=1&t=03:29&dry=1'), pid: p.pid, proc: p, t0, now, out: () => out, stop: () => new Promise((r) => { if (p.exitCode !== null) return r(); p.once('exit', () => r()); if (ctx.target !== 'today') spawnSync('taskkill', ['/PID', String(p.pid), '/T', '/F'], { windowsHide: true }); else p.kill(); setTimeout(r, 3000); }) };
}

// The Date of a page or a Node process shifted to the fixture's moment: it starts at "now" and runs on.
export const shiftScript = (now) => '(function(){var F=' + Number(now) + ',R=Date,s=R.now();class X extends R{constructor(...a){if(a.length===0)super(F+(R.now()-s));else super(...a)}static now(){return F+(R.now()-s)}}window.Date=X})();';

// ---- one Edge
let edge = null;
// step 0.4 (F7): the build is driven through its own window: targets.json build.debugPort set, the target not today. The
// program is started by target() with WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=<port>; the checks attach
// to its page over CDP. No fallback to headless Edge: a program that opens no port fails (that would check today's page).
export const attachPort = (ctx) => (LANE.slot === 0 && ctx && ctx.target && ctx.target !== 'today' ? Number(((ctx.targets || targets()).build || {}).debugPort) || 0 : 0);
export async function openEdge(ctx) {
  laneNeeded();
  const DEBUG = LANE.edge;   // step 2.0: the Edge port is the lane's (9341 on lane 1)
  const port = attachPort(ctx), mode = port ? 'attach ' + port + ' pid ' + (cur ? cur.server.pid : '') : 'edge';
  if (edge && edge.mode === mode) return edge;
  if (edge) edge.close();   // one browser at a time: headless Edge is closed before attaching, and the other way round
  let proc = null, profile = null, list, port0 = port || DEBUG;
  if (port) { if (!cur || !cur.kind.startsWith('build|')) cannot('attach: the program is not started (call target() first)'); }
  else {
    if (!fs.existsSync(EDGE)) cannot('not installed: Microsoft Edge (the page checks drive headless Edge)');
    profile = fs.mkdtempSync(path.join(os.tmpdir(), 'checks-edge-'));
    // step 0.4 (folded): the three flags keep a hidden or occluded page drawing and its timers unthrottled. On 24 Nov from
    // 22:03 to 23:59 (no sign-in in that time: the session locked) headless Edge drew no frame and timers stalled
    proc = track(spawn(EDGE, ['--headless=new', '--disable-gpu', '--hide-scrollbars', '--no-first-run', '--disable-backgrounding-occluded-windows', '--disable-renderer-backgrounding', '--disable-background-timer-throttling', '--remote-debugging-port=' + DEBUG, '--user-data-dir=' + profile.split(path.sep).join('/'), '--window-size=1870,1050', 'about:blank'], { stdio: 'ignore' }));
  }
  const waitMs = port ? Number(((ctx.targets || targets()).build || {}).attachWaitMs) || 30e3 : 15e3;
  for (const end = Date.now() + waitMs; Date.now() < end;) { try { list = await (await fetch('http://127.0.0.1:' + port0 + '/json/list', { signal: AbortSignal.timeout(2000) })).json(); if (list.some((x) => x.type === 'page')) break; } catch { /* not up */ } await sleep(250); }
  if (!list || !list.some((x) => x.type === 'page')) { if (proc) proc.kill(); cannot(port ? 'not built: the program opened no page on its WebView2 debugging port ' + port + ' within ' + waitMs + ' ms (build.debugPort; it must honour WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS)' : 'headless Edge did not open its debugging port ' + DEBUG); }
  const ws = new WebSocket(list.find((x) => x.type === 'page').webSocketDebuggerUrl); await new Promise((r, j) => { ws.onopen = r; ws.onerror = j; });
  let seq = 0; const waits = new Map(), consoleLines = [];
  ws.onmessage = (ev) => {
    const m = JSON.parse(ev.data), w = waits.get(m.id);
    if (w) { waits.delete(m.id); if (m.error) w.rej(new Error(m.error.message)); else w.res(m.result); }
    if (m.method === 'Runtime.exceptionThrown') consoleLines.push(JSON.stringify(m.params.exceptionDetails).slice(0, 300));
    if (m.method === 'Runtime.consoleAPICalled') consoleLines.push((m.params.args || []).map((a) => a.value || a.description || '').join(' ').slice(0, 300));
  };
  const send = (method, params = {}) => new Promise((res, rej) => { const id = ++seq; waits.set(id, { res, rej }); ws.send(JSON.stringify({ id, method, params })); setTimeout(() => { if (waits.has(id)) { waits.delete(id); rej(new Error('no answer to ' + method)); } }, 60e3); });
  await send('Page.enable'); await send('Runtime.enable');
  const d = { proc, profile, mode, send, consoleLines, shiftId: null, w: 0, h: 0 };
  d.js = async (expr) => { const r = await send('Runtime.evaluate', { expression: expr, returnByValue: true, awaitPromise: true }); if (r.exceptionDetails) throw new Error('in the page: ' + JSON.stringify(r.exceptionDetails).slice(0, 300)); return r.result.value; };
  // RCHK3: two animation frames, or 150 ms when headless Edge draws none (after a resize it waits for a screenshot); a hang here
  // made C-023 "no answer to Runtime.evaluate"
  d.frames = () => d.js('new Promise(function(r){setTimeout(function(){r(0)},150);requestAnimationFrame(function(){requestAnimationFrame(function(){r(1)})})})');
  d.paint = async () => { try { await send('Page.captureScreenshot', { format: 'png', clip: { x: 0, y: 0, width: 4, height: 4, scale: 1 } }); } catch (e) { d.paintErrors = (d.paintErrors || 0) + 1; } };   // RCHK3: Edge answered "Internal error" once; a missed paint is not a page fault   // headless Edge draws a frame after a resize only when asked
  d.size = async (w, h) => { d.w = w; d.h = h; await send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false }); await sleep(300); await d.paint(); await sleep(300); };
  d.shot = async (file) => { const r = await send('Page.captureScreenshot', { format: 'png' }); fs.mkdirSync(path.dirname(file), { recursive: true }); fs.writeFileSync(file, Buffer.from(r.data, 'base64')); };
  // step 0.4: a break-it test's script (ctx.inject), run in the page before its own scripts; null removes it
  d.setInject = async (src) => { if (d.injectId) { await send('Page.removeScriptToEvaluateOnNewDocument', { identifier: d.injectId }); d.injectId = null; } if (src) d.injectId = (await send('Page.addScriptToEvaluateOnNewDocument', { source: src })).identifier; };
  d.shift = async (now) => { if (d.shiftId) { await send('Page.removeScriptToEvaluateOnNewDocument', { identifier: d.shiftId }); d.shiftId = null; } if (now) d.shiftId = (await send('Page.addScriptToEvaluateOnNewDocument', { source: shiftScript(now) })).identifier; };
  d.go = async (url, wait = 1500) => { await send('Page.navigate', { url }); await sleep(wait); for (let i = 0; i < 40; i++) { if (await d.js('!!(window.__tool&&window.__tool.state)').catch(() => false)) break; await sleep(250); } };
  d.set = async (o, wait = 900) => { await d.js('window.__tool.set(' + JSON.stringify(o) + ')'); if (wait) await sleep(wait); };
  d.state = () => d.js('window.__tool.state()');
  d.err = () => d.js('(document.getElementById("err")||{}).textContent||""');
  d.clearErr = () => d.js('(function(){var e=document.getElementById("err");if(e)e.textContent="";var t=document.getElementById("toast");if(t)t.hidden=true})()');
  d.mouse = (type, x, y, extra = {}) => send('Input.dispatchMouseEvent', { type, x: Math.round(x), y: Math.round(y), button: 'none', ...extra });
  d.rect = (sel, scroll) => d.js('(function(){var e=document.querySelector(' + JSON.stringify(sel) + ');if(!e)return null;' + (scroll ? 'e.scrollIntoView({block:"center",inline:"center"});' : '') + 'var b=e.getBoundingClientRect();return [b.left,b.top,b.right,b.bottom]})()');
  d.press = async (x, y, n = 1) => { await d.mouse('mousePressed', x, y, { button: 'left', clickCount: n }); await d.mouse('mouseReleased', x, y, { button: 'left', clickCount: n }); };
  // a real click: brought into view, mouse moved, pressed and released; top: on its name row (a hook's lower rows hold tags)
  d.clickAt = async (sel, o = {}) => { const r = await d.rect(sel, o.scroll !== false); if (!r) return false; const x = o.top ? r[0] + 16 : (r[0] + r[2]) / 2, y = o.top ? r[1] + 14 : (r[1] + r[3]) / 2; await d.mouse('mouseMoved', x, y); await d.press(x, y, 1); if (o.twice) await d.press(x, y, 2); await sleep(o.wait === undefined ? 1200 : o.wait); return true; };
  d.click = (sel) => d.js('(function(){var e=document.querySelector(' + JSON.stringify(sel) + ');if(!e)return false;e.dispatchEvent(new MouseEvent("click",{bubbles:true}));return true})()');
  d.wheel = async (p, wait = 1100) => { await d.mouse('mouseMoved', p[0], p[1]); await d.mouse('mouseWheel', p[0], p[1], { deltaX: 0, deltaY: -120 }); await sleep(wait); };
  d.key = async (k, wait = 1100) => { await send('Input.dispatchKeyEvent', { type: 'keyDown', key: k, ...(k.length === 1 ? { text: k } : k === 'Escape' ? { windowsVirtualKeyCode: 27, code: k } : k === 'Enter' ? { windowsVirtualKeyCode: 13, code: k } : { code: k }) }); await send('Input.dispatchKeyEvent', { type: 'keyUp', key: k }); await sleep(wait); };
  d.type = async (text) => { await send('Input.insertText', { text }); await sleep(300); };
  d.home = async () => { await d.set({ page: 'now', panes: 0, level: 0, t: '03:29', paused: true, instant: true }, 1000); await d.clearErr(); await d.mouse('mouseMoved', 5, 5); };
  d.close = () => { try { ws.close(); } catch { /* closed */ } if (proc) proc.kill(); edge = null; };   // attached: the program is stopped by its target
  edge = d; await d.size(1870, 1050);
  return d;
}

// ---- one target at a time
let cur = null;   // { kind, server }
// step 0.4: the key holds the target too: a check of the build also runs today's tool in the same run (r57-0083), on the same port
export async function target(ctx, kind0, extraEnv) {
  const kind = (ctx.target === 'today' ? 'today' : 'build') + '|' + kind0;
  if (cur && cur.kind === kind && !extraEnv && cur.server.proc.exitCode === null) return cur.server;
  if (cur) { await cur.server.stop(); cur = null; await sleep(300); }
  const server = await startServer(ctx, kind0, extraEnv); cur = { kind, server: extraEnv ? { ...server, once: true } : server }; return server;
}
export async function stopTarget() { if (cur) { await cur.server.stop(); cur = null; } }
export async function replay(ctx) {
  const s = await target(ctx, 'replay'), d = await openEdge(ctx);
  // RCHK3: every check loads the page afresh; state left by the check before (answers, stops, speed) made C-007 fail after C-006
  await d.shift(null); await d.setInject(ctx.inject || null); if (d.w !== 1870) await d.size(1870, 1050); await d.go(s.url + '&level=0'); d.at = s.url; d.atPid = s.pid;
  if (d.w !== 1870 || d.h !== 1050) await d.size(1870, 1050);
  await drawGuard(d); await d.home(); d.base = s.url; return d;
}
// step 0.4 (folded): a headless page that draws no animation frame in 1.5 s measures nothing: the check does not run (a failure
// with this reason), so it cannot hold, or fail a break-it test, on a page that was never drawn (a locked session, 24 Nov)
async function drawGuard(d) {
  if (d.mode !== 'edge') return;
  const n = await d.js('new Promise(function(r){var n=0;function f(){n++;if(n<3)requestAnimationFrame(f)}requestAnimationFrame(f);setTimeout(function(){r(n)},1500)})').catch(() => 0);
  if (!n) cannot('headless Edge draws no frames (is the Windows session locked or the display off?)');
}
export async function live(ctx, fixtureDir, extraEnv) {
  const s = await target(ctx, fixtureDir, extraEnv), d = await openEdge(ctx);
  await d.shift(s.now); await d.setInject(ctx.inject || null); if (d.w !== 1870 || d.h !== 1050) await d.size(1870, 1050); await d.go(s.url, 2500); d.at = s.url; d.atPid = s.pid; d.base = s.url;
  await drawGuard(d); return { d, s };
}
export async function closeAll() { await stopTarget(); if (edge) edge.close(); }

// Waits until fn() is truthy; returns the ms it took, or null after max ms.
export async function until(fn, max, step = 250) { const t0 = Date.now(); while (Date.now() - t0 < max) { if (await fn()) return Date.now() - t0; await sleep(step); } return null; }
// The server-sent events of a target's /live feed: on(event, cb); close().
export async function feed(origin) {
  const ac = new AbortController(), cbs = []; const r = await fetch(origin + '/live', { signal: ac.signal }).catch(() => null);
  if (!r || !r.ok) cannot('the target gives no /live event feed at ' + origin);
  (async () => { const dec = new TextDecoder(); let buf = ''; try { for await (const ch of r.body) { buf += dec.decode(ch, { stream: true }); let i; while ((i = buf.indexOf('\n\n')) >= 0) { const blk = buf.slice(0, i); buf = buf.slice(i + 2); const ev = (/^event: (.*)$/m.exec(blk) || [])[1] || 'message', data = (/^data: (.*)$/m.exec(blk) || [])[1] || ''; const at = Date.now(); for (const c of cbs) c(ev, data, at); } } } catch { /* closed */ } })();
  return { on: (cb) => cbs.push(cb), close: () => ac.abort() };
}
