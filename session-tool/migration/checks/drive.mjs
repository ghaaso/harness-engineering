// The page driver of the floor checks (CHECKS.md 2.2): headless Edge over its debugging port, as tool/src/shoot.mjs drives
// it, nothing installed. One Edge and one target server at a time; both are stopped when the runner exits.
//   replay(ctx)            today's server (or the build) on the replay, the page at ?replay&paused=1&t=03:29&dry=1
//   live(ctx, fixtureDir)  the target live on a fixture (CHECKS.md 2.5), "now" fixed at the fixture's moment and running on
// Port 9341 for Edge (shoot.mjs keeps 9339), the target on targets.json today.port (7419) or the build's own address.
// Lanes (step 2.0, RUST-RUN.md section 1, first row): the ports are a setting of the process, LANE, taken from its slot of the
// `lane-page` queue (kit-queue --dir <main checkout>/.harness/lane-page, capacity 4). Slot 1 keeps 7419 and 9341 (and the build's
// own window, attached on build.debugPort 9342): everything as before. Slots 2 to 4 take free ports, never 7419, 7449 to 7452
// (the program's one-copy ports), 9339, 9341, 9342, 9343 or 9349. par-windows (2 Dec): the build runs on every slot, each slot
// its own copy of the program as a real window, never headless Edge (30 Nov: C-025 held on the build's server in headless Edge
// with 4 arrows in the air and failed in the window with 6). A copy on slot k > 1 is started with SESSION_TOOL_LANE=k (main.rs:
// its own one-copy port and data folder, so its WebView2 is its own browser with its own debugging port), --port on the
// slot's server port and its WebView2 debugging port on the slot's free LANE.debug. Lane 1 starts the program as before.
//   CHECKS_LANE_LABEL=<label>: the slot is the one whose owner.json in the lane-page folder (CHECKS_LANE_DIR) names that label
//   CHECKS_LANE_SLOT=<0..3>:   the slot given directly (no queue: the caller answers for the ports)
// The page tests in four shards, each on its own slot: kit-queue --dir <lane-page> --label pages-<k> -- node --test
//   --test-shard=<k>/4 pages.test.mjs, with CHECKS_LANE_LABEL=pages-<k> in the environment.
import { spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import http from 'node:http';
import net from 'node:net';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { HERE, ROOT, TOOL, sleep, cannot, targets } from './lib.mjs';

export const EDGE = 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe';

// ---- the lane of this process: slot 0 is lane 1
export const LANE = { slot: 0, server: 7419, edge: 9341, debug: 0, error: null };   // debug: the build's WebView2 port on slots 2 to 4
export const RESERVED_PORTS = new Set([7419, 7449, 7450, 7451, 7452, 9339, 9341, 9342, 9343, 9349]);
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
  if (slot === 0) { LANE.server = 7419; LANE.edge = 9341; LANE.debug = 0; } else { LANE.server = await freePort(new Set()); LANE.edge = await freePort(new Set([LANE.server])); LANE.debug = await freePort(new Set([LANE.server, LANE.edge])); }
  return LANE;
}
const laneNeeded = () => { if (LANE.error) cannot('lane: ' + LANE.error); };
if (process.env.CHECKS_LANE_LABEL) {
  const label = process.env.CHECKS_LANE_LABEL, s = slotOf(label);
  if (s === null) LANE.error = 'no slot of ' + laneDir() + ' names the label ' + label; else await useLane(s);
} else if (process.env.CHECKS_LANE_SLOT !== undefined) await useLane(Number(process.env.CHECKS_LANE_SLOT));
const kids = new Set();
process.on('exit', () => { for (const k of kids) { try { k.kill(); } catch { /* gone */ } } });
export function track(p) { kids.add(p); p.on('exit', () => kids.delete(p)); return p; }
export const fill = (s, v) => String(s).replace(/\{(\w+)\}/g, (m, k) => (v[k] !== undefined ? String(v[k]) : m));

export function busy(port) {
  return new Promise((res) => { const s = net.connect({ host: '127.0.0.1', port }); s.setTimeout(800); s.on('connect', () => { s.destroy(); res(true); }); s.on('error', () => res(false)); s.on('timeout', () => { s.destroy(); res(false); }); });
}
async function answers(url, ms) { const end = Date.now() + ms; while (Date.now() < end) { try { const r = await fetch(url, { signal: AbortSignal.timeout(2000) }); if (r.ok) return true; } catch { /* not up yet */ } await sleep(200); } return false; }
export function fixtureNow(dir) { try { return JSON.parse(fs.readFileSync(path.join(dir, 'fixture.json'), 'utf8')).now; } catch { cannot('no fixture.json in ' + dir); } }

// ---- l1-repair (step 0.4): the fixture's session folders under the names the target looks for
// A fixture's project folders are named for the checkout it was made in (make-fixture.mjs watched(ROOT): the repository's,
// its library's, the research runs'). Today's server watches the folders named for its own checkout (tool/server.mjs FOLDERS:
// dash(REPO)), the build those named for its --repo (server/src/app.rs session_folders: dash(repo)). Run from another
// checkout (a unit's copy) or with --repo <fixture>/repo, neither name is in the fixture: only the research runs' folder was
// watched, the page showed 0 sessions and C-027, C-029, C-041, C-044 waited 90 s for data that could not come (l1-gate, R0
// and the level 1 gate, 1 Dec). So the target reads the fixture's folders under its own names:
// - a check's own copy (fixCopy in page.mjs: <tmp>/checks-fxcopy-*) has its folders renamed in place, so the files the check
//   adds or appends to there are the files the target reads;
// - the fixture itself is never changed: the target gets a home of its own that mirrors it by hard links (same bytes, no
//   copy of its 1.3 GB). Not junctions: the build's reader keeps only entries whose own type is a folder (reader/src/
//   snapshot.rs read_snapshot, DirEntry::file_type), and a junction is not one.
export const RESEARCH_FOLDER = 'C--research-runs-2026-11-harness-leads';
export const dash = (p) => String(p).replace(/[:\\/]/g, '-');   // as tool/server.mjs and app.rs name a project folder
const views = new Set();
function dropHome(v) { try { fs.rmSync(v.home, { recursive: true, force: true }); } catch { /* in use */ } views.delete(v); }   // hard links: the fixture keeps its names
process.on('exit', () => { for (const v of [...views]) dropHome(v); });
export const isCheckCopy = (fx) => path.basename(fx).startsWith('checks-fxcopy-') && path.resolve(path.dirname(fx)).toLowerCase() === path.resolve(os.tmpdir()).toLowerCase();
function mirror(src, dst) {   // src in dst: folders made, files hard-linked (copied where a link cannot be made)
  fs.mkdirSync(dst, { recursive: true });
  for (const e of fs.readdirSync(src, { withFileTypes: true })) {
    const a = path.join(src, e.name), b = path.join(dst, e.name);
    if (e.isDirectory()) mirror(a, b); else if (e.isFile()) { try { fs.linkSync(a, b); } catch { fs.copyFileSync(a, b); } }
  }
}
// { home, clean(), from, to } for a target whose repository is `repo`, or null when the fixture's names already are its own.
export function viewHome(fx, repo) {
  const home0 = path.join(fx, 'home'), store = path.join(home0, '.claude', 'projects');
  let listed = null; try { listed = JSON.parse(fs.readFileSync(path.join(fx, 'fixture.json'), 'utf8')).folders; } catch { /* none */ }
  const names = fs.existsSync(store) ? fs.readdirSync(store, { withFileTypes: true }).filter((e) => e.isDirectory()).map((e) => e.name) : [];
  if (!Array.isArray(listed) || !listed.length) listed = names;
  let origin = listed.find((f) => listed.includes(f + '-library')) || listed.find((f) => f !== RESEARCH_FOLDER && !f.endsWith('-library'));
  const want = dash(repo);
  if (origin && !names.includes(origin) && names.includes(want)) origin = want;   // a copy renamed by an earlier start
  if (!origin || origin === want) return null;
  const rename = (n) => (n === origin ? want : n === origin + '-library' ? want + '-library' : n);
  if (isCheckCopy(fx)) {
    for (const n of names) { const m = rename(n); if (m !== n && !fs.existsSync(path.join(store, m))) fs.renameSync(path.join(store, n), path.join(store, m)); }
    return { home: home0, clean: () => {}, from: origin, to: want + ' (renamed in the check copy)' };
  }
  const v = { home: fs.mkdtempSync(path.join(os.tmpdir(), 'checks-home-')), from: origin, to: want };
  views.add(v);
  for (const e of fs.readdirSync(home0, { withFileTypes: true })) if (e.name !== '.claude') { if (e.isDirectory()) mirror(path.join(home0, e.name), path.join(v.home, e.name)); else if (e.isFile()) fs.copyFileSync(path.join(home0, e.name), path.join(v.home, e.name)); }
  const c0 = path.join(home0, '.claude');
  if (fs.existsSync(c0)) for (const e of fs.readdirSync(c0, { withFileTypes: true })) if (e.name !== 'projects') { if (e.isDirectory()) mirror(path.join(c0, e.name), path.join(v.home, '.claude', e.name)); else if (e.isFile()) { fs.mkdirSync(path.join(v.home, '.claude'), { recursive: true }); fs.copyFileSync(path.join(c0, e.name), path.join(v.home, '.claude', e.name)); } }
  for (const n of names) mirror(path.join(store, n), path.join(v.home, '.claude', 'projects', rename(n)));
  v.clean = () => dropHome(v);
  return v;
}

// ---- l1-repair (step 0.4): the build's log, targets.json build.logFile, where C-024 counts "panicked at"
// The program writes its faults and Rust's panic messages to its error stream (server/src/live.rs log(); the default panic
// hook). Every start of the build through startServer appends its output streams there, after a line naming the start. The
// file is started afresh once per run of run.mjs against the build (not for --list, --baseline, a lane worker or --target
// today), when this file is loaded, so C-024 counts the panics of this run only. Not caught: the fix group's own start of the
// build (behaviour.mjs startTarget, stdio ignored).
export function buildLogFile() { const lf = ((targets().build || {}).logFile) || null; return lf ? path.resolve(lf) : null; }
function startBuildLog() {
  const a = process.argv, val = (k) => { const i = a.indexOf(k); return i >= 0 && a[i + 1] && !a[i + 1].startsWith('--') ? a[i + 1] : null; };
  if (path.basename(a[1] || '') !== 'run.mjs' || a.includes('--list') || a.includes('--baseline') || a.includes('--lane-worker') || (val('--target') || 'build') === 'today') return;
  let t = null; const tf = val('--targets'); try { t = tf ? JSON.parse(fs.readFileSync(tf, 'utf8')) : targets(); } catch { return; }
  const lf = t && t.build && t.build.logFile; if (!lf) return;
  try { fs.mkdirSync(path.dirname(path.resolve(lf)), { recursive: true }); fs.writeFileSync(path.resolve(lf), '--- run of run.mjs pid ' + process.pid + ' at ' + new Date().toISOString() + ': ' + a.slice(2).join(' ') + '\n'); } catch { /* C-024 says the log is missing */ }
}
startBuildLog();

// Starts the target. kind 'replay' or a fixture folder. Returns { origin, url, pid, proc, t0, stop, out() }.
export async function startServer(ctx, kind, extraEnv = {}) {
  laneNeeded();
  const t = ctx.targets || targets(), fx = kind === 'replay' ? null : kind, now = fx ? fixtureNow(fx) : null, lp = LANE.slot === 0 ? 7419 : LANE.server;
  const v = fx ? { home: path.join(fx, 'home'), repo: path.join(fx, 'repo'), logs: path.join(fx, 'repo', '.claude', 'logs'), now, port: lp } : { port: lp };
  let p, origin, t0 = Date.now(), out = '', view = null, logTo = null;
  // l1-repair: the fixture's folders under the names this target watches (viewHome above); the repository is today's
  // server's own checkout (tool/server.mjs REPO), or the build's --repo
  const useView = () => { if (fx) { view = viewHome(fx, ctx.target === 'today' ? ROOT : v.repo); if (view) v.home = view.home; } };
  const dropView = () => { if (view) view.clean(); };
  if (ctx.target === 'today') {
    const port = LANE.slot === 0 ? Number((t.today || {}).port) || 7419 : LANE.server; v.port = port; origin = 'http://127.0.0.1:' + port;
    if (await busy(port)) cannot('port ' + port + ' is in use: stop the running tool (or the other check) first');
    useView();
    const env = { ...process.env, PORT: String(port), ...extraEnv };
    if (fx) Object.assign(env, { USERPROFILE: v.home, HOME: v.home, HOOK_LOGS: v.logs, FIXED_NOW: String(now), NODE_OPTIONS: '--import=' + pathToFileURL(path.join(HERE, 'shift-now.mjs')).href });
    t0 = Date.now(); p = track(spawn(process.execPath, [path.join(TOOL, 'server.mjs')], { env, stdio: ['ignore', 'pipe', 'pipe'], windowsHide: true }));
  } else {
    const b = t.build || {};
    if (!b.exe) cannot('not built: the Rust program is not built (targets.json build.exe is empty)');
    if (!fs.existsSync(b.exe)) cannot('not built: ' + b.exe + ' does not exist');
    if (!b.pageUrl) cannot('not built: targets.json build.pageUrl (how the checks reach the program page) is empty');
    if (fx && !b.liveArgs) cannot('not built: targets.json build.liveArgs (the arguments that point the program at a fixture and fix "now") is empty');
    // par-windows: on slots 2 to 4 the build is its own copy (SESSION_TOOL_LANE) in its own window, on the slot's ports
    if (LANE.slot > 0 && !b.debugPort) cannot('lane ' + (LANE.slot + 1) + ': the build is checked in its own window only (targets.json build.debugPort is empty)');
    {
    origin = LANE.slot > 0 ? 'http://127.0.0.1:' + LANE.server : new URL(b.pageUrl).origin;
    // step 0.4 (F7): with build.debugPort the program's WebView2 opens that debugging port and the checks attach to its page
    const dbg = attachPort(ctx), wv = dbg ? { WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: '--remote-debugging-port=' + dbg } : {};
    if (dbg && (await busy(dbg))) cannot('port ' + dbg + ' (' + (LANE.slot > 0 ? 'lane ' + (LANE.slot + 1) + "'s debugging port" : 'build.debugPort') + ') is in use: stop the running program first');
    useView();
    const argv = (fx ? b.liveArgs : b.args || []).map((a) => fill(a, v));
    if (LANE.slot > 0 && !argv.includes('--port')) argv.push('--port', String(LANE.server));
    const laneEnv = LANE.slot > 0 ? { SESSION_TOOL_WINDOW: 'background', SESSION_TOOL_LANE: String(LANE.slot + 1) } : {};
    t0 = Date.now(); p = track(spawn(b.exe, argv, { env: { ...process.env, ...(b.env || {}), ...wv, ...laneEnv, ...extraEnv }, stdio: ['ignore', 'pipe', 'pipe'], windowsHide: true }));
    logTo = buildLogFile();
    if (logTo) { try { fs.mkdirSync(path.dirname(logTo), { recursive: true }); fs.appendFileSync(logTo, '--- start pid ' + p.pid + ' at ' + new Date().toISOString() + ': ' + [b.exe, ...argv].join(' ') + '\n'); } catch { logTo = null; } }
    }
  }
  const keep = (d) => { out = (out + d).slice(-20000); if (logTo) { try { fs.appendFileSync(logTo, d); } catch { /* the log is gone: C-024 says so */ } } };
  p.stdout.on('data', keep); p.stderr.on('data', keep); p.once('exit', dropView);
  if (!(await answers(origin + '/', 30e3))) { p.kill(); dropView(); cannot((ctx.target === 'today' ? "today's server" : 'the Rust program') + ' did not answer at ' + origin + ' (' + out.trim().split('\n').slice(-1)[0] + ')'); }
  return { origin, url: origin + '/' + (fx ? '?dry=1' : '?replay&paused=1&t=03:29&dry=1'), pid: p.pid, proc: p, t0, now, home: v.home, view: view && view.from + ' as ' + view.to, out: () => out, stop: () => new Promise((r) => { const done = () => { dropView(); r(); }; if (p.exitCode !== null) return done(); p.once('exit', done); if (ctx.target !== 'today') spawnSync('taskkill', ['/PID', String(p.pid), '/T', '/F'], { windowsHide: true }); else p.kill(); setTimeout(done, 3000); }) };
}

// The Date of a page or a Node process shifted to the fixture's moment: it starts at "now" and runs on.
export const shiftScript = (now) => '(function(){var F=' + Number(now) + ',R=Date,s=R.now();class X extends R{constructor(...a){if(a.length===0)super(F+(R.now()-s));else super(...a)}static now(){return F+(R.now()-s)}}window.Date=X})();';

// ---- one Edge
let edge = null;
// step 0.4 (F7): the build is driven through its own window: targets.json build.debugPort set, the target not today. The
// program is started by target() with WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=<port>; the checks attach
// to its page over CDP. No fallback to headless Edge: a program that opens no port fails (that would check today's page).
// par-windows: on slots 2 to 4 the lane's own debugging port (LANE.debug), for a build whose window opens one (build.debugPort set)
export const attachPort = (ctx) => {
  if (!ctx || !ctx.target || ctx.target === 'today') return 0;
  const dp = Number(((ctx.targets || targets()).build || {}).debugPort) || 0;
  return LANE.slot === 0 ? dp : dp ? LANE.debug : 0;
};
export async function openEdge(ctx) {
  laneNeeded();
  const DEBUG = LANE.edge;   // step 2.0: the Edge port is the lane's (9341 on lane 1)
  const port = attachPort(ctx), mode = port ? 'attach ' + port + ' pid ' + (cur ? cur.server.pid : '') : 'edge';
  if (edge && edge.mode === mode && !edge.isClosed()) return edge;
  if (edge) edge.close();   // one browser at a time: headless Edge is closed before attaching, and the other way round
  let proc = null, profile = null, list, port0 = port || DEBUG;
  if (port) { if (!cur || !cur.kind.startsWith('build|')) cannot('attach: the program is not started (call target() first)'); }
  else {
    if (!fs.existsSync(EDGE)) cannot('not installed: Microsoft Edge (the page checks drive headless Edge)');
    profile = fs.mkdtempSync(path.join(os.tmpdir(), 'checks-edge-'));
    // step 0.4 (folded): the three flags keep a hidden or occluded page drawing and its timers unthrottled. On 24 Nov from
    // 22:03 to 23:59 (no sign-in in that time: the session locked) headless Edge drew no frame and timers stalled
    proc = track(spawn(EDGE, ['--headless=new', '--disable-gpu', '--hide-scrollbars', '--no-first-run', '--disable-extensions', '--disable-sync', '--disable-backgrounding-occluded-windows', '--disable-renderer-backgrounding', '--disable-background-timer-throttling', '--remote-debugging-port=' + DEBUG, '--user-data-dir=' + profile.split(path.sep).join('/'), '--window-size=1870,1050', 'about:blank'], { stdio: 'ignore' }));
  }
  const waitMs = port ? Number(((ctx.targets || targets()).build || {}).attachWaitMs) || 30e3 : 15e3;
  for (const end = Date.now() + waitMs; Date.now() < end;) { try { list = await (await fetch('http://127.0.0.1:' + port0 + '/json/list', { signal: AbortSignal.timeout(2000) })).json(); if (list.some((x) => x.type === 'page')) break; } catch { /* not up */ } await sleep(250); }
  if (!list || !list.some((x) => x.type === 'page')) { if (proc) proc.kill(); cannot(port ? 'not built: the program opened no page on its WebView2 debugging port ' + port + ' within ' + waitMs + ' ms (build.debugPort; it must honour WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS)' : 'headless Edge did not open its debugging port ' + DEBUG); }
  const ws = new WebSocket(list.find((x) => x.type === 'page').webSocketDebuggerUrl); await new Promise((r, j) => { ws.onopen = r; ws.onerror = j; });
  // check-fast: pageErrors, the page's own uncaught errors since its main frame last navigated (untilLive names the first)
  let seq = 0; const waits = new Map(), consoleLines = [], pageErrors = [];
  ws.onmessage = (ev) => {
    const m = JSON.parse(ev.data), w = waits.get(m.id);
    if (w) { waits.delete(m.id); if (m.error) w.rej(new Error(m.error.message)); else w.res(m.result); }
    if (m.method === 'Page.frameNavigated' && m.params.frame && !m.params.frame.parentId) pageErrors.length = 0;
    if (m.method === 'Runtime.exceptionThrown') { consoleLines.push(JSON.stringify(m.params.exceptionDetails).slice(0, 300)); pageErrors.push(describeError(m.params.exceptionDetails)); }
    if (m.method === 'Runtime.consoleAPICalled') consoleLines.push((m.params.args || []).map((a) => a.value || a.description || '').join(' ').slice(0, 300));
  };
  // l2-fin-live-driver: a send on a closed connection (the program stopped, or the browser switched to the other side of a
  // two-sided check) failed only after 60 s as "no answer to <method>" (C-013, C-043, 1 Dec): WebSocket.send drops it
  // silently. It fails at once now, and a connection that closes fails what is still waiting on it, with the reason.
  let closed = '';
  ws.addEventListener('close', () => { closed = closed || 'the page connection closed (' + mode + ')'; for (const [id, w] of waits) { waits.delete(id); w.rej(new Error(closed)); } });
  const send = (method, params = {}) => new Promise((res, rej) => { if (closed || ws.readyState !== 1) { rej(new Error((closed || 'the page connection is not open (' + mode + ')') + ': ' + method)); return; } const id = ++seq; waits.set(id, { res, rej }); ws.send(JSON.stringify({ id, method, params })); setTimeout(() => { if (waits.has(id)) { waits.delete(id); rej(new Error('no answer to ' + method)); } }, 60e3); });
  await send('Page.enable'); await send('Runtime.enable');
  const d = { proc, profile, mode, send, consoleLines, pageErrors, shiftId: null, w: 0, h: 0, isClosed: () => !!closed };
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
  d.close = () => { closed = closed || 'the page connection was closed by the driver (' + mode + ')'; try { ws.close(); } catch { /* closed */ } if (proc) proc.kill(); if (edge === d) edge = null; };   // attached: the program is stopped by its target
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
// An error the page raised, as one line: its message and the first two places of its stack.
export function describeError(ed) {
  return String((ed && ed.exception && ed.exception.description) || (ed && ed.text) || 'an error with no text').split('\n').map((s) => s.trim()).filter(Boolean).slice(0, 3).join(' | ').slice(0, 400);
}
// check-fast (2 Dec, the owner's "do it"): the wait for the page's live data, which stops when the page has stopped. Polls
// window.__tool.state() every step ms until ok(state) holds (ms waited) or max ms pass (null). A page with no window.__tool
// yet is still loading and is waited for, as before. A page whose own state() throws, an error raised in the page's code
// (par-windows' level 2 run: the build's Wasm answered every call with `unknown kind "counts"`), answers no later poll:
// once it has thrown on every poll for 2 s (a fault that clears within 2 s is still waited out), the program is stopped and
// the check cannot run, with the page's first error since it was loaded as the reason (or, if the page reported none, the
// error state() threw). Before, such a wait ran out its 60 to 120 s and the check said only "no data": C-043 took 628 s,
// C-041 119 s and four checks 90 s each. stop: on running out of time, the program is stopped too (C-044 left its build
// running on 7449 after its wait, and C-048 and C-049 then waited 120 s each for that copy to go).
// Measured on the same build (2 Dec): its page does not throw from state(); it catches the Wasm error, writes it to its
// error line (#err) and stays at 0 nodes for good. So a page also counts as stopped when its error line holds text and its
// state (live, sessions, nodes) has not changed for 5 s (a healthy page shows no error line; one still loading changes
// its counts as its read steps arrive). The reason is then the page's first uncaught error, else its error line.
const LIVE_PROBE = '(function(){var e=document.getElementById("err");return {s:window.__tool?window.__tool.state():null,err:e?String(e.textContent||""):""}})()';
export async function untilLive(d, ok, max, { step = 300, stop = false } = {}) {
  const t0 = Date.now(); let since = null, thrown = '', key = null, still = null;
  const stopped = async (why) => { const first = (d.pageErrors && d.pageErrors[0]) || why; await stopTarget(); cannot('the page stopped: ' + first); };
  while (Date.now() - t0 < max) {
    const r = await d.send('Runtime.evaluate', { expression: LIVE_PROBE, returnByValue: true, awaitPromise: true }).catch(() => null);
    if (r && r.exceptionDetails) {
      thrown = thrown || describeError(r.exceptionDetails); if (since === null) since = Date.now();
      if (Date.now() - since >= 2000) await stopped(thrown);
    } else if (r && r.result && r.result.value) {
      since = null; const { s, err } = r.result.value; if (ok(s)) return Date.now() - t0;
      const k = JSON.stringify(s ? [s.live, s.sessions, s.nodes] : null);
      if (k !== key) { key = k; still = Date.now(); }
      if (err.trim() && Date.now() - still >= 5000) await stopped(err.split('\n').map((x) => x.trim()).filter(Boolean).slice(0, 3).join(' | ').slice(0, 400));
    }
    await sleep(step);
  }
  if (stop) await stopTarget();
  return null;
}
// The server-sent events of a target's /live feed: on(event, cb); close().
// l1-repair (step 0.4): read with node:http, not fetch. With fetch the stream ended by the server (the target stopped, or a
// socket closed) while undici's parser was paused threw assert(!this.paused) from the socket's 'end' handler (Parser.finish,
// Socket.onHttpSocketEnd): an uncaught error outside this function's try, which ended the whole level run after C-029
// (l1-gate, 1 Dec). Here every error and end of the request and the response is handled, and close() destroys the request.
export async function feed(origin) {
  const cbs = []; let req = null, open = true;
  const res = await new Promise((ok) => {
    req = http.get(origin + '/live', { agent: false, headers: { accept: 'text/event-stream' } }, ok);
    req.on('error', () => ok(null)); req.setTimeout(15e3, () => { if (!req.res) { req.destroy(); ok(null); } });
  });
  if (!res || res.statusCode < 200 || res.statusCode > 299) { if (req) req.destroy(); cannot('the target gives no /live event feed at ' + origin); }
  req.setTimeout(0);
  res.on('error', () => { open = false; }); res.on('end', () => { open = false; }); res.on('close', () => { open = false; });
  res.setEncoding('utf8'); let buf = '';
  res.on('data', (ch) => { buf += ch; let i; while ((i = buf.indexOf('\n\n')) >= 0) { const blk = buf.slice(0, i); buf = buf.slice(i + 2); const ev = (/^event: (.*)$/m.exec(blk) || [])[1] || 'message', data = (/^data: (.*)$/m.exec(blk) || [])[1] || ''; const at = Date.now(); for (const c of cbs) { try { c(ev, data, at); } catch { /* a listener's fault is not the feed's */ } } } });
  return { on: (cb) => cbs.push(cb), close: () => { open = false; try { req.destroy(); } catch { /* closed */ } }, get open() { return open; } };
}
