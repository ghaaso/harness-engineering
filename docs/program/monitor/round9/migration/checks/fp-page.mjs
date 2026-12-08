// The first page's new page checks, C-091 to C-095, and the remade C-002 (fp-B4; FIRST-PAGE-ORCH.md (b) 6 and (c) F1b; SRS
// R-002, R-009, R-013, R-015, R-041, R-093, R-094). Each drives the page through drive.mjs (headless Edge, or the build's own
// window; real mouse and key events) and judges its floor in a pure function (judge*), which fp-page.test.mjs runs on
// measured states of a page that holds the floor, of today's tool, and of a page with one fault planted (FM-01.breakit).
//
// What the checks read on the page (the contract for F4; today's tool already gives the first four):
//   window.__tool.state() and .set()   as today: level, open, group, page, m
//   #stage                             the scrolling picture; its boxes are `#stage [data-a]` (and today's `.n[data-k]`)
//                                      keyed by data-a (`s:<tag>` a session, `you` or a box whose own text is "You" the root)
//   the controls                       real <button>s outside #stage: the switch "All sessions" and "Hooks" (exact text),
//                                      its pressed side marked aria-pressed="true"; the step button "Narrower ..." (#narrower
//                                      or text starting "Narrower")
//   a reason                           text shown in #toast, or in an element with role status or alert or aria-live, in view;
//                                      or, for a disabled step button, the visible text its aria-describedby names
//   lines                              `#stage [data-from][data-to]` SVG shapes whose ends name the boxes (data-a) they join
//   the count of waits                 a text "<n> sessions wait for you" (or "<n> waits for you") anywhere on the page
//   a waiting box                      a session box whose text says "waits for you" or "waits inside"
//   focus                              every box takes focus (a tabindex, or a focusable element inside it); a focused box
//                                      moves with the arrow keys
// Tolerance: 1 px (SRS R-093: "moves <= 1 px"); a dragged box is placed where it was dropped within 2 px.
import { sleep } from './lib.mjs';
import { replay, stopTarget } from './drive.mjs';

export const TOL = 1;
// Now's layer as the page gives it ({at, of}), or null
const layerOf = (s) => { const l = s && (s.layer || (s.view && s.view.layer)); return l && l.at > 0 && l.of > 0 ? l : null; };
const W = (s) => (s ? (s.page === 'history' ? 'H' : '') + s.level + '|' + (s.group && s.group.length ? [...s.group].sort().join('+') : s.open || '') : 'no state');
const inPage = (fn, ...a) => '(' + fn.toString() + ')(' + a.map((x) => JSON.stringify(x === undefined ? null : x)).join(',') + ')';
const move = (a, b) => (a && b ? Math.max(Math.abs(b[0] - a[0]), Math.abs(b[1] - a[1])) : Infinity);
const r1 = (x) => Math.round(x * 10) / 10;

// ---- in the page (each function is sent whole; it may use nothing from outside itself)
function pageLook() {
  function op(e) { let o = 1; for (let x = e; x && x.nodeType === 1; x = x.parentNode) { const s = getComputedStyle(x); if (s.display === 'none' || s.visibility === 'hidden') return 0; o *= +s.opacity; } return o; }
  const sg = document.getElementById('stage'), de = document.documentElement, boxes = [];
  const sr = sg ? sg.getBoundingClientRect() : { left: 0, top: 0, right: innerWidth, bottom: innerHeight };
  if (sg) sg.querySelectorAll('[data-a], .n[data-k]').forEach((e) => {
    const k = e.getAttribute('data-a') || e.getAttribute('data-k'), b = e.getBoundingClientRect();
    if (!k || b.width < 3 || b.height < 3 || op(e) < 0.05) return;
    const inView = b.top >= Math.max(0, sr.top) - 1 && b.bottom <= Math.min(innerHeight, sr.bottom) + 1 && b.left >= sr.left - 1 && b.right <= sr.right + 1;
    if (!boxes.some((x) => x.k === k)) boxes.push({ k, r: [b.left, b.top, b.right, b.bottom], inView });
  });
  return { boxes, top: sg ? sg.scrollTop : 0, left: sg ? sg.scrollLeft : 0, sh: sg ? sg.scrollHeight : 0, ch: sg ? sg.clientHeight : 0, sw: sg ? sg.scrollWidth : 0, cw: sg ? sg.clientWidth : 0, dsw: de.scrollWidth, dcw: de.clientWidth, w: innerWidth, h: innerHeight };
}
function pageControl(which) {
  function op(e) { let o = 1; for (let x = e; x && x.nodeType === 1; x = x.parentNode) { const s = getComputedStyle(x); if (s.display === 'none' || s.visibility === 'hidden') return 0; o *= +s.opacity; } return o; }
  const w = String(which).toLowerCase(), sg = document.getElementById('stage');
  for (const e of document.querySelectorAll('button, [role="button"]')) {
    if (sg && sg.contains(e)) continue;
    const b = e.getBoundingClientRect(); if (b.width < 2 || b.height < 2 || op(e) < 0.05) continue;
    const t = (e.textContent || '').replace(/\s+/g, ' ').trim().toLowerCase();
    if (!(w === 'narrower' ? e.id === 'narrower' || t.startsWith('narrower') : t === w)) continue;
    let desc = '';
    for (const id of (e.getAttribute('aria-describedby') || '').split(/\s+/).filter(Boolean)) { const x = document.getElementById(id); if (x) { const bb = x.getBoundingClientRect(); if (bb.width > 1 && bb.bottom > 0 && bb.top < innerHeight && op(x) > 0.05) desc += x.textContent.trim(); } }
    return { r: [b.left, b.top, b.right, b.bottom], text: t, disabled: !!(e.disabled || e.getAttribute('aria-disabled') === 'true'), pressed: e.getAttribute('aria-pressed'), desc };
  }
  return null;
}
function pageReasons() {
  function op(e) { let o = 1; for (let x = e; x && x.nodeType === 1; x = x.parentNode) { const s = getComputedStyle(x); if (s.display === 'none' || s.visibility === 'hidden') return 0; o *= +s.opacity; } return o; }
  const out = [];
  document.querySelectorAll('#toast, [role="status"], [role="alert"], [aria-live]').forEach((e) => {
    if (e.getAttribute('aria-live') === 'off' || e.hidden) return;
    const b = e.getBoundingClientRect(), t = (e.textContent || '').replace(/\s+/g, ' ').trim();
    if (t && b.width > 2 && b.height > 2 && b.bottom > 0 && b.top < innerHeight && b.right > 0 && b.left < innerWidth && op(e) > 0.3) out.push(t);
  });
  return out;
}
function pageLines(key) {
  const sg = document.getElementById('stage'), out = [];
  if (!sg) return out;
  sg.querySelectorAll('[data-from][data-to]').forEach((e) => {
    if (e.getAttribute('data-from') !== key && e.getAttribute('data-to') !== key) return;
    if (typeof e.getTotalLength !== 'function' || !e.getScreenCTM()) { out.push({ from: e.getAttribute('data-from'), to: e.getAttribute('data-to'), ends: null }); return; }
    const m = e.getScreenCTM(), L = e.getTotalLength(), pt = (p) => [m.a * p.x + m.c * p.y + m.e, m.b * p.x + m.d * p.y + m.f];
    out.push({ from: e.getAttribute('data-from'), to: e.getAttribute('data-to'), ends: [pt(e.getPointAtLength(0)), pt(e.getPointAtLength(L))] });
  });
  return out;
}
function pageReach() {
  function op(e) { let o = 1; for (let x = e; x && x.nodeType === 1; x = x.parentNode) { const s = getComputedStyle(x); if (s.display === 'none' || s.visibility === 'hidden') return 0; o *= +s.opacity; } return o; }
  const sg = document.getElementById('stage'), shown = (e) => { const b = e.getBoundingClientRect(); return b.width > 1 && b.height > 1 && op(e) > 0.05; };
  const own = (e) => (e.textContent || '').replace(/\s+/g, ' ').trim();
  const you = (sg && (sg.querySelector('[data-a="you"]') || [...sg.querySelectorAll('*')].find((e) => own(e) === 'You' && shown(e)))) || null;
  let count = null;
  for (const e of document.querySelectorAll('body *')) { const t = own(e); if (/^\d+\s+(sessions?\s+)?waits?\s+for\s+you\b/i.test(t) && shown(e) && (!count || t.length <= own(count).length)) count = e; }
  const waits = sg ? [...sg.querySelectorAll('[data-a^="s:"]')].filter((e) => shown(e) && /waits?\s+(for\s+you|inside)/i.test(own(e))) : [];
  waits.sort((a, b) => a.getBoundingClientRect().top - b.getBoundingClientRect().top || a.getBoundingClientRect().left - b.getBoundingClientRect().left);
  const reach = (e) => {
    if (!e) return { found: false };
    for (let x = e.parentElement; x; x = x.parentElement) { const s = getComputedStyle(x); if (/(auto|scroll)/.test(s.overflowY) && x.scrollHeight > x.clientHeight) { const xb = x.getBoundingClientRect(), b = e.getBoundingClientRect(); x.scrollTop += (b.top + b.bottom) / 2 - (xb.top + xb.bottom) / 2; } }
    const b0 = e.getBoundingClientRect(); window.scrollBy(0, (b0.top + b0.bottom) / 2 - innerHeight / 2);
    let left = 0; for (let x = e.parentElement; x; x = x.parentElement) left = Math.max(left, x.scrollLeft || 0);
    const b = e.getBoundingClientRect(), de = document.documentElement;
    return { found: true, r: [b.left, b.top, b.right, b.bottom], ok: b.left >= -1 && b.right <= innerWidth + 1 && b.top >= -1 && b.top < innerHeight - 4, scrolledSideways: Math.max(left, window.scrollX || 0), text: own(e).slice(0, 60) };
  };
  const de = document.documentElement, res = { you: reach(you), wait: reach(waits[0] || null), count: reach(count) };
  res.sideways = Math.max(0, (sg ? sg.scrollWidth - sg.clientWidth - 1 : 0), de.scrollWidth - de.clientWidth - 1);
  return res;
}
function pageTargets() {
  function op(e) { let o = 1; for (let x = e; x && x.nodeType === 1; x = x.parentNode) { const s = getComputedStyle(x); if (s.display === 'none' || s.visibility === 'hidden') return 0; o *= +s.opacity; } return o; }
  const sg = document.getElementById('stage'), boxes = [], controls = [];
  if (sg) sg.querySelectorAll('[data-a], .n[data-k]').forEach((e) => { const k = e.getAttribute('data-a') || e.getAttribute('data-k'), b = e.getBoundingClientRect(); if (k && b.width > 2 && b.height > 2 && op(e) > 0.05 && !boxes.includes('box:' + k)) boxes.push('box:' + k); });
  document.querySelectorAll('button, [role="button"], a[href], input, select, textarea').forEach((e) => {
    if (sg && sg.contains(e)) return; const b = e.getBoundingClientRect();
    if (e.disabled || b.width < 2 || b.height < 2 || op(e) < 0.05) return;
    const k = 'ctl:' + (e.id || (e.textContent || e.getAttribute('aria-label') || e.name || '').replace(/\s+/g, ' ').trim().slice(0, 40));
    if (!controls.includes(k)) controls.push(k);
  });
  return { boxes, controls };
}
function pageFocusKey() {
  const e = document.activeElement, sg = document.getElementById('stage');
  if (!e || e === document.body || e === document.documentElement) return '';
  const box = sg && sg.contains(e) ? e.closest('[data-a], .n[data-k]') : null;
  if (box) return 'box:' + (box.getAttribute('data-a') || box.getAttribute('data-k'));
  return 'ctl:' + (e.id || (e.textContent || e.getAttribute('aria-label') || e.name || '').replace(/\s+/g, ' ').trim().slice(0, 40));
}
function pageFocusBox(key) {
  const e = document.querySelector('#stage [data-a="' + key + '"]'); if (!e) return false;
  const f = e.matches('[tabindex], button, a[href]') ? e : e.querySelector('[tabindex], button, a[href]') || e;
  f.focus(); return !!(document.activeElement && e.contains(document.activeElement));
}
function pageOnBox(x, y) {
  const e = document.elementFromPoint(x, y); return !!(e && e.closest('#stage [data-a], #stage .n[data-k], button, [role="button"]'));
}

// ---- driving
const VK = { Tab: 9, Escape: 27, ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40 };
async function key(d, k, wait = 0) {
  const p = { key: k, code: k, windowsVirtualKeyCode: VK[k], nativeVirtualKeyCode: VK[k] };
  await d.send('Input.dispatchKeyEvent', { type: 'rawKeyDown', ...p }); await d.send('Input.dispatchKeyEvent', { type: 'keyUp', ...p });
  if (wait) await sleep(wait);
}
const look = (d) => d.js(inPage(pageLook));
const control = (d, which) => d.js(inPage(pageControl, which));
const reasons = (d) => d.js(inPage(pageReasons));
// presses a control with a real click at its centre; null when it is not on show
async function press(d, which, wait = 1300) {
  const c = await control(d, which); if (!c) return null;
  const x = (c.r[0] + c.r[2]) / 2, y = (c.r[1] + c.r[3]) / 2; await d.mouse('mouseMoved', x, y); await d.press(x, y, 1); if (wait) await sleep(wait); return c;
}
async function settle(d, ms = 300) { await d.paint(); await sleep(ms); await d.paint(); }
const center = (r) => [(r[0] + r[2]) / 2, (r[1] + r[3]) / 2];
const boxOf = (lk, k) => (lk && lk.boxes.find((b) => b.k === k)) || null;
// a box's place: its centre less the centre of a reference box (camera moves and scrolls cancel)
const placeOf = (lk, k, ref) => { const a = boxOf(lk, k), b = boxOf(lk, ref); if (!a || !b) return null; const p = center(a.r), q = center(b.r); return [p[0] - q[0], p[1] - q[1]]; };

// ======== C-091 His place is kept across Hooks and back (R-093)
// The anchor: the first box in view (top, then left) at the scrolled start that is on the page after; it is measured on screen
// after Hooks and again after All sessions. Pass: it moved <= 1 px each time, from a start scrolled down (> 0 px).
export function judgePlace(m) {
  if (!m || m.why) return { value: (m && m.why) || 'not measured', pass: false };
  const bad = [];
  if (!(m.start.top > 0)) bad.push('the start was not scrolled (scrollTop ' + m.start.top + ')');
  const inView = m.start.boxes.filter((b) => b.inView).sort((a, b) => a.r[1] - b.r[1] || a.r[0] - b.r[0]);
  const anchor = inView.find((b) => boxOf(m.mid, b.k) && boxOf(m.end, b.k));
  if (!anchor) return { value: 'no box in view at the start is on the page across ' + m.other + ' and back', pass: false };
  const d1 = move(anchor.r, boxOf(m.mid, anchor.k).r), d2 = move(anchor.r, boxOf(m.end, anchor.k).r);
  if (!(d1 <= TOL)) bad.push(anchor.k + ' moved ' + r1(d1) + ' px going to ' + m.other + ' (scrollTop ' + m.start.top + ' then ' + m.mid.top + ')');
  if (!(d2 <= TOL)) bad.push(anchor.k + ' moved ' + r1(d2) + ' px coming back (scrollTop ' + m.end.top + ')');
  if (m.errors) bad.push('page error ' + m.errors);
  return { value: (bad.length ? bad.join('; ') : anchor.k + ' moved ' + r1(d1) + ' and ' + r1(d2) + ' px') + ' (' + m.size + ', from ' + m.from + ', scrolled ' + m.start.top + ' px)', pass: !bad.length };
}
async function c091(ctx) {
  const d = await replay(ctx); let m = null;
  try {
    for (const [from, there, back, level] of [['All sessions', 'Hooks', 'All sessions', 0], ['Hooks', 'All sessions', 'Hooks', 1]]) {
      for (const [w, h] of [[1870, 1050], [800, 600], [600, 800]]) {
        await d.size(w, h); await d.home(); await d.set({ level }, 1300); await settle(d);
        const lk = await look(d); if (lk.sh - lk.ch < 40) continue;
        await d.js('document.getElementById("stage").scrollTop=' + Math.round((lk.sh - lk.ch) / 2)); await settle(d, 500);
        const start = await look(d); if (!(await control(d, there))) { m = { why: 'no "' + there + '" control on show' }; break; }
        await press(d, there); await settle(d); const mid = await look(d);
        await press(d, back); await settle(d); const end = await look(d);
        m = { start, mid, end, other: there, from, size: w + ' x ' + h, errors: await d.err() }; break;
      }
      if (m) break;
    }
    if (!m) m = { why: 'no view scrolls at 1870 x 1050, 800 x 600 or 600 x 800: no scrolled place to start from' };
  } finally { await d.size(1870, 1050); }
  return judgePlace(m);
}

// ======== C-092 A dragged box keeps its place (R-013, R-041)
// A session box is pressed and moved by DRAG; it must be moved (within 2 px), nothing opened, its lines ending on it (<= 2 px),
// and its place (to another box) the same within 1 px after a refresh, a change of view (Hooks and back) and a restart.
export const DRAG = [84, 46];
const distToRect = (p, r) => Math.hypot(Math.max(r[0] - p[0], 0, p[0] - r[2]), Math.max(r[1] - p[1], 0, p[1] - r[3]));
export function judgeDrag(m) {
  if (!m || m.why) return { value: (m && m.why) || 'not measured', pass: false };
  const bad = [], got = [];
  if (m.viewAfter !== m.viewBefore) bad.push('the press on ' + m.key + ' changed the view ' + m.viewBefore + ' to ' + m.viewAfter + ' (it must move the box)');
  const dx = m.moved ? m.moved[0] - m.place0[0] : NaN, dy = m.moved ? m.moved[1] - m.place0[1] : NaN;
  got.push('moved ' + r1(dx) + ',' + r1(dy));
  if (!(Math.abs(dx - DRAG[0]) <= 2 && Math.abs(dy - DRAG[1]) <= 2)) bad.push(m.key + ' moved by ' + r1(dx) + ',' + r1(dy) + ' px, dragged ' + DRAG.join(','));
  const lines = m.lines || [];
  if (!lines.length) bad.push('no line ends on ' + m.key + ' (#stage [data-from][data-to])');
  for (const l of lines) {
    if (!l.ends) { bad.push('a line of ' + m.key + ' gives no ends'); continue; }
    const g = Math.min(...l.ends.map((p) => distToRect(p, m.boxRect)));
    if (!(g <= 2)) bad.push('the line ' + l.from + ' to ' + l.to + ' ends ' + r1(g) + ' px from ' + m.key);
  }
  for (const [label, p] of [['a refresh', m.afterRefresh], ['a change of view', m.afterView], ['a restart', m.afterRestart]]) {
    const g = move(m.moved, p); if (!(g <= TOL)) bad.push('after ' + label + ' ' + m.key + ' is ' + (p ? r1(g) + ' px from where he put it' : 'not on the page')); else got.push(label + ' ' + r1(g));
  }
  if (m.errors) bad.push('page error ' + m.errors);
  return { value: (bad.length ? bad.join('; ') : m.key + ' kept its place') + ' (' + got.join(', ') + ')', pass: !bad.length };
}
async function dragBy(d, p0, v) {
  await d.mouse('mouseMoved', p0[0], p0[1]); await d.mouse('mousePressed', p0[0], p0[1], { button: 'left', clickCount: 1 });
  for (let i = 1; i <= 8; i++) await d.mouse('mouseMoved', p0[0] + v[0] * i / 8, p0[1] + v[1] * i / 8, { button: 'left', buttons: 1 });
  await sleep(200); await d.mouse('mouseReleased', p0[0] + v[0], p0[1] + v[1], { button: 'left', clickCount: 1 }); await sleep(900);
}
// a session box fully in view with another box beside it; prefers one with a line
async function pickBox(d) {
  const lk = await look(d), ss = lk.boxes.filter((b) => b.inView && b.k.startsWith('s:'));
  for (const b of ss) { const ln = await d.js(inPage(pageLines, b.k)); if (ln.length) return { b, lk, ln }; }
  return ss[0] ? { b: ss[0], lk, ln: [] } : null;
}
async function c092(ctx) {
  let d = await replay(ctx), m;
  const pk = await pickBox(d); if (!pk) return judgeDrag({ why: 'no session box in view on the first page' });
  const key = pk.b.k, ref = (pk.lk.boxes.find((b) => b.k !== key && b.inView) || {}).k;
  if (!ref) return judgeDrag({ why: 'no second box in view to measure ' + key + "'s place against" });
  const viewBefore = W(await d.state()), place0 = placeOf(pk.lk, key, ref);
  let moved = null;
  try {
    await dragBy(d, center(pk.b.r), DRAG); await settle(d);
    const lk1 = await look(d), viewAfter = W(await d.state()); moved = placeOf(lk1, key, ref);
    m = { key, viewBefore, viewAfter, place0, moved, boxRect: (boxOf(lk1, key) || {}).r || [0, 0, 0, 0], lines: await d.js(inPage(pageLines, key)) };
    await d.js('location.reload()'); await sleep(1500); for (let i = 0; i < 40 && !(await d.js('!!(window.__tool&&window.__tool.state)').catch(() => false)); i++) await sleep(250);
    await settle(d, 600); m.afterRefresh = placeOf(await look(d), key, ref);
    await press(d, 'Hooks'); await press(d, 'All sessions'); await settle(d); m.afterView = placeOf(await look(d), key, ref);
    m.errors = await d.err();
    await stopTarget(); d = await replay(ctx); await settle(d, 600); m.afterRestart = placeOf(await look(d), key, ref);
  } finally {
    // put the box back where it was (his own settings file keeps places across a restart)
    try { const lk = await look(d), b = boxOf(lk, key), now = placeOf(lk, key, ref); if (b && now && move(now, place0) > TOL) await dragBy(d, center(b.r), [place0[0] - now[0], place0[1] - now[1]]); } catch { /* the page is gone */ }
  }
  return judgeDrag(m);
}

// ======== C-093 Every press of Narrower changes the page or shows a reason (R-094, R-015)
export const NARROW_STATES = [['All sessions', { level: 0 }], ['Hooks', { level: 1 }], ['One session BR1', { level: 2, open: 'BR1' }], ['Its files BR1', { level: 3, open: 'BR1' }], ['History', { page: 'history', level: 0, instant: true }], ['History Hooks', { page: 'history', level: 1, instant: true }]];
export function judgeNarrower(rows) {
  if (!rows || !rows.length) return { value: 'no press measured', pass: false };
  const bad = [], got = [];
  for (const r of rows) {
    if (!r.control) { got.push(r.label + ': not on show'); continue; }
    const changed = r.after !== r.before, said = (r.reasonsAfter || []).filter((t) => !(r.reasonsBefore || []).includes(t)), standing = r.control.disabled && r.control.desc;
    if (changed) got.push(r.label + ': ' + r.before + ' to ' + r.after);
    else if (said.length) got.push(r.label + ': says "' + said[0].slice(0, 60) + '"');
    else if (standing) got.push(r.label + ': disabled, says "' + r.control.desc.slice(0, 60) + '"');
    else bad.push(r.label + ': pressed' + (r.control.disabled ? ' (disabled)' : '') + ', the page stayed ' + r.before + ' and showed no reason');
    if (r.errors) bad.push(r.label + ': page error ' + r.errors);
  }
  return { value: (bad.length ? bad.join('; ') + ' | ' : '') + got.join('; '), pass: !bad.length };
}
async function c093(ctx) {
  const d = await replay(ctx), rows = [];
  try {
    for (const [w, h] of [[1870, 1050], [600, 800]]) {
      await d.size(w, h);
      for (const [label, st] of NARROW_STATES) {
        await d.home(); await d.set(st, 1200); await d.clearErr(); await settle(d, 200);
        const before = W(await d.state()), reasonsBefore = await reasons(d), c = await press(d, 'Narrower', 0);
        if (c) await sleep(900);
        rows.push({ label: label + ' at ' + w, control: c, before, after: W(await d.state()), reasonsBefore, reasonsAfter: await reasons(d), errors: await d.err() });
      }
    }
  } finally { await d.size(1870, 1050); }
  return judgeNarrower(rows);
}

// ======== C-094 The narrow window: "You", the first waiting box and the count reached with 0 sideways scroll (R-009)
export const NARROW_SIZES = [[800, 600], [600, 800]];
export function judgeReach(rows) {
  if (!rows || !rows.length) return { value: 'not measured', pass: false };
  const bad = [], got = [];
  for (const r of rows) {
    for (const [k, name] of [['you', '"You"'], ['wait', 'the first waiting box'], ['count', 'the count of waits']]) {
      const x = r[k];
      if (!x || !x.found) bad.push(r.size + ': ' + name + ' not on the page');
      else if (!x.ok) bad.push(r.size + ': ' + name + ' not reached (at ' + x.r.map(Math.round).join(',') + ')');
      else if (x.scrolledSideways > 0) bad.push(r.size + ': ' + name + ' reached only by ' + x.scrolledSideways + ' px of sideways scroll');
    }
    if (r.sideways > 0) bad.push(r.size + ': sideways scroll ' + r.sideways + ' px');
    if (r.errors) bad.push(r.size + ': page error ' + r.errors);
    got.push(r.size + (r.count && r.count.found ? ' "' + r.count.text + '"' : ''));
  }
  return { value: (bad.length ? bad.join('; ') : 'all three reached, no sideways scroll') + ' (' + got.join(', ') + ')', pass: !bad.length };
}
async function c094(ctx) {
  const d = await replay(ctx), rows = [];
  try {
    for (const [w, h] of NARROW_SIZES) { await d.size(w, h); await d.home(); await settle(d, 500); rows.push({ size: w + ' x ' + h, ...(await d.js(inPage(pageReach))), errors: await d.err() }); }
  } finally { await d.size(1870, 1050); }
  return judgeReach(rows);
}

// ======== C-095 The keyboard: every box and control reached with Tab; a focused box moved with the arrows (R-013)
export const ARROWS = [['ArrowRight', 3], ['ArrowDown', 2]];
export function judgeKeys(m) {
  if (!m || m.why) return { value: (m && m.why) || 'not measured', pass: false };
  const bad = [], got = [];
  for (const v of m.views) {
    const seen = new Set(v.seen), miss = [...v.boxes, ...v.controls].filter((k) => !seen.has(k));
    got.push(v.label + ' ' + (v.boxes.length + v.controls.length - miss.length) + ' of ' + (v.boxes.length + v.controls.length) + ' reached in ' + v.presses + ' Tabs');
    if (!v.boxes.length) bad.push(v.label + ': no box on the page');
    if (miss.length) bad.push(v.label + ': ' + miss.length + ' not reached with Tab (' + miss.slice(0, 4).join(', ') + ')');
  }
  const a = m.arrows;
  if (!a || !a.focused) bad.push('arrows: ' + (a && a.key ? a.key + ' did not take focus' : 'no session box to focus'));
  else {
    const dx = a.moved ? a.moved[0] - a.place0[0] : NaN, dy = a.moved ? a.moved[1] - a.place0[1] : NaN;
    got.push('arrows moved ' + a.key + ' ' + r1(dx) + ',' + r1(dy));
    if (!(dx > TOL && dy > TOL)) bad.push('arrows: ' + a.key + ' moved ' + r1(dx) + ',' + r1(dy) + ' px with Right and Down');
    if (a.viewAfter !== a.viewBefore) bad.push('arrows: the view changed ' + a.viewBefore + ' to ' + a.viewAfter);
    if (!(move(a.back, a.place0) <= TOL)) bad.push('arrows: Left and Up did not bring ' + a.key + ' back (' + (a.back ? r1(move(a.back, a.place0)) + ' px off' : 'gone') + ')');
  }
  if (m.errors) bad.push('page error ' + m.errors);
  return { value: (bad.length ? bad.join('; ') + ' | ' : '') + got.join('; '), pass: !bad.length };
}
async function tabWalk(d, label) {
  const t = await d.js(inPage(pageTargets)), want = new Set([...t.boxes, ...t.controls]), seen = new Set();
  await d.js('document.activeElement&&document.activeElement.blur&&document.activeElement.blur()');
  const max = Math.min(600, want.size * 2 + 20); let n = 0;
  for (; n < max; n++) { await key(d, 'Tab'); const k = await d.js(inPage(pageFocusKey)); if (k) seen.add(k); if ([...want].every((x) => seen.has(x))) { n++; break; } }
  return { label, boxes: t.boxes, controls: t.controls, seen: [...seen], presses: n };
}
async function c095(ctx) {
  const d = await replay(ctx), m = { views: [] };
  try {
    await d.home(); await settle(d); m.views.push(await tabWalk(d, 'All sessions'));
    await d.set({ level: 1 }, 1300); await settle(d); m.views.push(await tabWalk(d, 'Hooks'));
    await d.home(); await settle(d);
    const lk = await look(d), b = lk.boxes.find((x) => x.inView && x.k.startsWith('s:')), ref = b && (lk.boxes.find((x) => x.k !== b.k && x.inView) || {}).k;
    const a = m.arrows = { key: b && b.k };
    if (b && ref) {
      a.viewBefore = W(await d.state()); a.place0 = placeOf(lk, b.k, ref); a.focused = await d.js(inPage(pageFocusBox, b.k));
      if (a.focused) {
        for (const [k, n] of ARROWS) for (let i = 0; i < n; i++) await key(d, k, 120);
        await settle(d, 500); a.moved = placeOf(await look(d), b.k, ref); a.viewAfter = W(await d.state());
        await d.js(inPage(pageFocusBox, b.k));
        for (const [k, n] of [['ArrowLeft', ARROWS[0][1]], ['ArrowUp', ARROWS[1][1]]]) for (let i = 0; i < n; i++) await key(d, k, 120);
        await settle(d, 500); a.back = placeOf(await look(d), b.k, ref);
      }
    }
    m.errors = await d.err();
  } finally { await d.home(); }
  return judgeKeys(m);
}

// ======== C-002 remade: the step buttons with the new controls (R-002, R-015; FIRST-PAGE-ORCH.md (b) 6)
// The old twelve steps went through the step buttons "One session" and "Its files" (#l2, #l3), which R-002 as approved removes.
// The twelve steps now go through the switch (All sessions, Hooks), the step button "Narrower ...", a click on a box, and Esc.
// `reason` marks a step where the step cannot be taken, so the page must say why; `pressed` names the side of the switch that
// must be marked pressed.
// Rewritten 2026-12-08 (CHECKS.md 3.J, r58-1012; ts-S7): on Now the step control and the keys `+` and `-` change Now's
// layer and the view stays 0 (`layer`: 'more' one layer more, or a reason at N of N; 'same' the layer kept, with a reason
// at 1 of N); the views are reached from a session's page (One session, Its files) and by the switch, as before.
export const STEPS = [
  { n: 1, label: 'home, the + key', want: '0|', layer: 'more' },
  { n: 2, label: 'at 1 of N, the - key', want: '0|', layer: 'same', reason: true },
  { n: 3, label: 'at 1 of N, the step control More layers', want: '0|', layer: 'more' },
  { n: 4, label: 'home, click UX', want: '2|UX' },
  { n: 5, label: 'UX open, Narrower', want: '3|UX' },
  { n: 6, label: 'files of UX, Esc', want: '2|UX' },
  { n: 7, label: 'UX open, the switch Hooks (UX forgotten)', want: '1|', pressed: 'Hooks' },
  { n: 8, label: 'UX open, the switch All sessions (UX forgotten)', want: '0|', pressed: 'All sessions' },
  { n: 9, label: 'Hooks, Esc', want: '0|' },
  { n: 10, label: 'files of UX, Narrower (no narrower step)', want: '3|UX', reason: true },
  { n: 11, label: 'Hooks, the switch All sessions', want: '0|', pressed: 'All sessions' },
  { n: 12, label: 'the page opened with level=2 and no session named', want: '1|' },
];
export function judgeSteps(rows) {
  const bad = [], by = new Map((rows || []).map((r) => [r.n, r]));
  for (const s of STEPS) {
    const r = by.get(s.n);
    if (!r) { bad.push(s.n + ' did not run'); continue; }
    if (r.missing) { bad.push(s.n + ' ' + s.label + ': ' + r.missing); continue; }
    if (r.got !== s.want) bad.push(s.n + ' ' + s.label + ': ' + r.got + ' (wanted ' + s.want + ')');
    if (s.reason && !(r.said && r.said.length) && !(r.control && r.control.disabled && r.control.desc)) bad.push(s.n + ' ' + s.label + ': no reason shown');
    if (s.pressed && r.pressed !== s.pressed) bad.push(s.n + ' ' + s.label + ': the switch marks ' + (r.pressed || 'no side') + ' pressed (aria-pressed), wanted ' + s.pressed);
    if (s.layer) {
      const a = r.layerBefore, b = r.layerAfter, said = r.said && r.said.length;
      if (!a || !b) bad.push(s.n + ' ' + s.label + ': the page gives no layer (state().view.layer)');
      else if (s.layer === 'more' && !(b.at === a.at + 1 || (a.at >= a.of && b.at === a.at && said))) bad.push(s.n + ' ' + s.label + ': layer ' + a.at + ' to ' + b.at + ' of ' + b.of);
      else if (s.layer === 'same' && b.at !== a.at) bad.push(s.n + ' ' + s.label + ': layer ' + a.at + ' to ' + b.at);
    }
    if (r.errors) bad.push(s.n + ': page error ' + r.errors);
  }
  const ok = STEPS.length - new Set(bad.map((b) => parseInt(b, 10))).size;
  return { value: ok + ' of ' + STEPS.length + ' as wanted' + (bad.length ? ' (' + bad.slice(0, 4).join('; ') + ')' : ', 0 page errors'), pass: !bad.length };
}
async function c002(ctx) {
  const d = await replay(ctx), rows = [];
  const pressedSide = async () => { for (const s of ['All sessions', 'Hooks']) { const c = await control(d, s); if (c && c.pressed === 'true') return s; } return null; };
  const step = async (n, act) => {
    const r = { n }; await d.clearErr(); const before = await reasons(d); r.layerBefore = layerOf(await d.state());
    try { const miss = await act(); if (miss) r.missing = miss; } catch (e) { r.missing = String((e && e.message) || e).slice(0, 120); }
    await settle(d, 200); const st = await d.state(); r.got = W(st); r.layerAfter = layerOf(st); r.said = (await reasons(d)).filter((t) => !before.includes(t)); r.control = await control(d, 'Narrower'); r.pressed = await pressedSide(); r.errors = await d.err(); rows.push(r);
  };
  const need = async (which) => ((await press(d, which)) ? '' : 'no "' + which + '" control on show');
  const openUX = async () => { await d.home(); return (await d.clickAt('[data-a="s:UX"]')) ? '' : 'UX is not on the picture'; };
  // to 1 of N before steps 2 and 3: the - key until the layer stops going down (at most eight presses)
  const toFirst = async () => { await d.home(); for (let k = 0; k < 8; k++) { const l = layerOf(await d.state()); if (!l || l.at <= 1) break; await d.key('-'); } };
  await d.home(); await settle(d, 200);
  await step(1, async () => { await d.key('+'); return ''; });
  await toFirst(); await step(2, async () => { await d.key('-'); return ''; });
  await toFirst(); await step(3, async () => need('More layers'));
  await step(4, openUX);
  await step(5, async () => need('Narrower'));
  await step(6, async () => { await d.key('Escape'); return ''; });
  await step(7, async () => (await openUX()) || need('Hooks'));
  await step(8, async () => (await openUX()) || need('All sessions'));
  await step(9, async () => { await d.home(); const m = await need('Hooks'); if (m) return m; await d.key('Escape'); return ''; });
  await step(10, async () => { const m = await openUX(); if (m) return m; await d.set({ level: 3, open: 'UX' }, 1100); await d.clearErr(); return need('Narrower'); });
  await step(11, async () => { await d.home(); const m = await need('Hooks'); return m || need('All sessions'); });
  await step(12, async () => { await d.go(d.base + '&level=2', 1500); await settle(d, 600); return ''; });
  await d.home();
  return judgeSteps(rows);
}

export const FP_PAGE = { 'C-002': c002, 'C-091': c091, 'C-092': c092, 'C-093': c093, 'C-094': c094, 'C-095': c095 };
// for run.mjs: add(id, [1, 2], floor, title, pageTodo(...)); C-002 keeps its registry line, with this body
export const FP_CHECKS = [
  { id: 'C-091', floor: 'the box in view moves <= 1 px across Hooks and back, from a scrolled place', title: 'His place is kept' },
  { id: 'C-092', floor: 'a dragged box moves, keeps its place after a refresh, a change of view and a restart; its lines end on it', title: 'A moved box stays' },
  { id: 'C-093', floor: 'every press of Narrower changes the page or shows a reason', title: 'Every control answers' },
  { id: 'C-094', floor: 'at 800 x 600 and 600 x 800: "You", the first waiting box and the count reached, 0 sideways scroll', title: 'The narrow window' },
  { id: 'C-095', floor: 'every box and control reached with Tab; a focused box moves with the arrows', title: 'The keyboard' },
];
