// The JavaScript oracle's harness for the page logic (step 2.2, piece A-skel-logic). It loads today's page code,
// tool/src/app.js with tool/src/draw.js, on the frozen fixture that layouts.mjs uses (window.TOOL_DATA of
// round8/clickable/shared/data.js and tool/data/links.json, rw.json), in a node vm with a stand-in page, so that each
// group of app.js can be called as the page calls it. app.js itself is never changed: the copy in memory gets two
// additions only, (1) at its end, before the first ingest(), an object window.__logic that reads and sets the page's
// variables and hands out its functions, and (2) at the top of keyed(), a call to window.__keyed when the harness sets
// one, so the arrows' elements are recorded instead of drawn. Expected values come from this run, never from Rust (FM-01).
'use strict';
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const ROUND9 = path.resolve(__dirname, '..', '..', '..', '..', '..', '..');
const TOOL = path.join(ROUND9, 'tool');
const DATA_JS = path.resolve(ROUND9, '..', 'round8', 'clickable', 'shared', 'data.js');

// the same text width as layouts.mjs uses for the 88 layouts (no canvas in node)
function approx(t, font) { const m = /(\d+) ([\d.]+)px/.exec(font); return String(t).length * (+m[2]) * (+m[1] >= 600 ? 0.56 : 0.52); }

function extra() {
  const readJson = (f) => { try { return JSON.parse(fs.readFileSync(path.join(TOOL, 'data', f), 'utf8')); } catch { return null; } };
  const LJ = readJson('links.json') || { parts: {}, files: {} }, RW = readJson('rw.json') || {};
  const links = {};
  for (const from of Object.keys(LJ.parts)) {
    const by = new Map();
    for (const l of LJ.parts[from]) { if (l.to === from) continue; const e = by.get(l.to); if (e) e[1]++; else by.set(l.to, [l.to, 1, l.file, l.line]); }
    if (by.size) links[from] = [...by.values()];
  }
  const files = {}; for (const id of Object.keys(LJ.files)) if (LJ.files[id].length) files[id] = LJ.files[id][0];
  return { repo: '', links, files, rw: RW };
}

// the variables of app.js the oracles read and set, by name
const VARS = ['T0', 'T1', 'HOOKC', 'FILEC', 'hookBy', 'fileBy', 'failBy', 'firstFired', 'CAP', 'SCH_H', 'SCH_F', 'answered', 'stopped',
  'page', 'follow', 'saved', 'm', 'playing', 'speed', 'rate', 'holding', 'level', 'open', 'sel', 'unfold', 'group', 'jump', 'R', 'dirty',
  'hideUntil', 'version', 'flash', 'curCam', 'instantNext', 'lastTs', 'lastTick', 'lastIdx', 'frames', 'drag', 'skipClick', 'wheelLock', 'mouse'];
const FNS = ['expand', 'bySession', 'schedule', 'resched', 'ingest', 'parseT', 'hookPass', 'filesOf', 'fired', 'failedEarlier', 'fitCam', 'pad',
  'apply', 'render', 'step', 'setLevel', 'wider', 'zoomIn', 'known', 'aim', 'picPt', 'boxPick', 'setPage', 'playFrom', 'setPlaying', 'setSpeed',
  'jumpItems', 'sessionUsing', 'jumpGo', 'drawArrows', 'pathFor', 'bez', 'ease', 'addCall', 'hint', 'askPick'];

function appSource() {
  let src = fs.readFileSync(path.join(TOOL, 'src', 'app.js'), 'utf8');
  const kHead = 'function keyed(store, parent, id, html) {';
  if (src.split(kHead).length !== 2) throw new Error('app.js: keyed() has another shape than expected');
  src = src.replace(kHead, kHead + ' if (window.__keyed) return window.__keyed(store === live ? "live" : "tops", id, html);');
  const tail = '\n  ingest();\n  m = Q.has(';
  const at = src.lastIndexOf(tail);
  if (at < 0) throw new Error('app.js: the start lines have another shape than expected');
  const get = VARS.map((v) => v + ': ' + v).join(', ');
  const set = VARS.map((v) => 'case "' + v + '": ' + v + ' = x; break;').join(' ');
  const inject = '\n  window.__logic = { get: function () { return { ' + get + ' }; }, set: function (k, x) { switch (k) { ' + set +
    ' default: throw new Error("no variable " + k); } }, ' + FNS.map((f) => f + ': ' + f).join(', ') + ' };';
  return src.slice(0, at) + inject + src.slice(at);
}

// a stand-in element: enough of the DOM for app.js to run, with listeners kept so the oracles can fire them
function makeDom(env) {
  const byId = {};
  class El {
    constructor(id) { this.id = id || ''; this.attrs = {}; this.children = []; this.listeners = {}; this.style = { setProperty() {} }; this.hidden = false; this.innerHTML = ''; this.textContent = ''; this.value = ''; this.disabled = false; this.parentNode = null; this.title = '';
      const cls = new Set(); this.classes = cls; this.classList = { toggle: (c, v) => { if (v === undefined ? !cls.has(c) : v) cls.add(c); else cls.delete(c); }, add: (c) => cls.add(c), remove: (c) => cls.delete(c), contains: (c) => cls.has(c) }; }
    get clientWidth() { return env.W; } get clientHeight() { return env.H; } get scrollWidth() { return env.W; } get scrollHeight() { return env.H; }
    get firstChild() { if (!this.children.length) this.appendChild(new El()); return this.children[0]; }
    getBoundingClientRect() { return { left: 0, top: 0, width: env.W, height: env.H }; }
    addEventListener(t, f) { (this.listeners[t] = this.listeners[t] || []).push(f); }
    appendChild(c) { this.children.push(c); c.parentNode = this; return c; }
    remove() {} focus() {} blur() {} closest() { return null; } querySelector() { return new El(); }
    setAttribute(k, v) { this.attrs[k] = String(v); } getAttribute(k) { return k in this.attrs ? this.attrs[k] : null; }
  }
  const ctx2d = { font: '', measureText(t) { return { width: approx(t, this.font) }; } };
  const document = new El('document');
  document.body = new El('body');
  document.getElementById = (id) => (byId[id] = byId[id] || new El(id));
  document.querySelectorAll = () => [];
  document.createElementNS = () => new El();
  document.createElement = (k) => { const e = new El(); if (k === 'canvas') e.getContext = () => ctx2d; return e; };
  return { document, byId, El };
}

// One page on the fixture. query: the page's start state as in the address (?paused&t=03:29&level=2&open=BR1 ...).
// W, H: the stage's size in px. Returns the page's logic (L = window.__logic), the data D, and fire(target, type, event).
function page(opts) {
  const env = { W: opts.W || 1965, H: opts.H || 1000, wall: 1000 };
  const dom = makeDom(env);
  const sb = { console, URLSearchParams, Map, Set, Math, JSON, Date: Object.assign(function () {}, Date), setTimeout: () => 0, clearTimeout: () => {},
    requestAnimationFrame: () => 0, getComputedStyle: () => ({ opacity: '1', position: 'static' }), performance: { now: () => env.wall },
    location: { protocol: 'file:', search: opts.query || '?paused' }, innerWidth: env.W, innerHeight: env.H, document: dom.document };
  sb.Date = Date; sb.window = sb; sb.addEventListener = (t, f) => { (sb.listeners = sb.listeners || {})[t] = (sb.listeners[t] || []).concat([f]); };
  vm.createContext(sb);
  vm.runInContext(fs.readFileSync(DATA_JS, 'utf8'), sb, { filename: 'data.js' });
  sb.TOOL_EXTRA = extra();
  vm.runInContext(fs.readFileSync(path.join(TOOL, 'src', 'draw.js'), 'utf8'), sb, { filename: 'draw.js' });
  vm.runInContext(appSource(), sb, { filename: 'app.js' });
  const L = sb.__logic;
  // by default the arrows' elements go nowhere (the arrows oracle sets its own recorder)
  const sink = () => { const n = { setAttribute() {} }; n.nextSibling = n; return { firstChild: n, style: {} }; };
  sb.__keyed = sink;
  function fire(target, type, ev) {
    const ls = target === 'window' ? (sb.listeners || {})[type] : dom.document.getElementById(target === 'document' ? '__doc' : target).listeners[type];
    const list = target === 'document' ? dom.document.listeners[type] : ls;
    (list || []).forEach((f) => f(Object.assign({ preventDefault() {}, stopPropagation() {}, target: { tagName: 'DIV', closest: () => null, getAttribute: () => null, parentNode: null } }, ev)));
  }
  return { L, D: sb.TOOL_DATA, X: sb.TOOL_EXTRA, env, sb, dom, fire, toast: () => dom.document.getElementById('toast').innerHTML, approx };
}

// plain copies for JSON (the page's objects carry cached paths and functions)
function plain(x) { return JSON.parse(JSON.stringify(x, (k, v) => (k === '_p' || k === '_v' || typeof v === 'function' ? undefined : v))); }

function write(name, obj) {
  const f = path.join(__dirname, name + '.json');
  fs.writeFileSync(f, JSON.stringify(obj) + '\n');
  return f;
}

module.exports = { page, plain, write, approx, ROUND9 };
