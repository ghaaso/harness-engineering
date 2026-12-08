// A box in his hand is not chased by the stage's scroll, and once let go the scroll reaches the grown canvas (the owner,
// tt2-0011: "they are limited in a space i cant drag wherever tf i want"; finding B2 of the built screens).
//
// glue.js keeps his place on the screen by scrolling the stage so a box he acted on, or the first box in view, stays
// where it was (placeKept). While a box is in his hand that box is the one that moves: kept in place by the scroll, the
// stage scrolls with the hand, the pointer's point in the picture moves with the scroll, and the box runs from the hand.
// Once let go, the camera fitted to the grown picture is applied and the scroll may go as far as its size.
//
// glue.js runs here in a vm context with the few DOM parts it touches, and a module whose frame() gives the draw list of
// one box at a place the test sets (the draw list's form: crates/picture/src/layout/draw.rs, decode() in glue.js).
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const source = fs.readFileSync(path.join(here, 'glue.js'), 'utf8');

function element(tag) {
  const e = {
    tagName: String(tag).toUpperCase(), children: [], parentNode: null, attrs: {}, style: {}, html: '',
    classes: new Set(),
    get firstChild() { return this.children[0] || null; },
    set innerHTML(v) { this.html = v; }, get innerHTML() { return this.html; },
    appendChild(c) { if (c.parentNode) c.remove(); c.parentNode = this; this.children.push(c); return c; },
    remove() { const p = this.parentNode; if (p) p.children.splice(p.children.indexOf(this), 1); this.parentNode = null; },
    setAttribute(k, v) { this.attrs[k] = String(v); }, getAttribute(k) { return k in this.attrs ? this.attrs[k] : null; },
    hasAttribute(k) { return k in this.attrs; }, removeAttribute(k) { delete this.attrs[k]; },
    querySelectorAll() { return []; }, querySelector() { return null; },
    closest(sel) { return sel === 'g.n' || sel === '.n' ? (this.classes.has('n') ? this : null) : null; },
    listeners: {}, addEventListener(k, f) { this.listeners[k] = f; },
  };
  e.classList = {
    add: (...c) => c.forEach((x) => e.classes.add(x)), remove: (...c) => c.forEach((x) => e.classes.delete(x)),
    toggle: (c, on) => { if (on === undefined ? !e.classes.has(c) : on) e.classes.add(c); else e.classes.delete(c); },
    contains: (c) => e.classes.has(c),
  };
  // setAttribute('class', ...) as the glue writes it on a new node
  const set = e.setAttribute;
  e.setAttribute = (k, v) => { set.call(e, k, v); if (k === 'class') String(v).split(/\s+/).filter(Boolean).forEach((c) => e.classes.add(c)); };
  return e;
}

// the page's stage: its scroll is held between 0 and the content's size less its own, as a browser holds it
function stageOf(W, H, svg) {
  const s = element('div');
  let left = 0, top = 0;
  const most = (inner, own) => Math.max((parseFloat(inner) || own) - own, 0);
  Object.defineProperties(s, {
    clientWidth: { value: W }, clientHeight: { value: H },
    scrollLeft: { get: () => left, set: (v) => { left = Math.min(Math.max(v, 0), most(svg.style.width, W)); } },
    scrollTop: { get: () => top, set: (v) => { top = Math.min(Math.max(v, 0), most(svg.style.height, H)); } },
  });
  svg.getBoundingClientRect = () => ({ left: -left, top: -top });
  return s;
}

// the string table and one node: [1, key, kind, x, y, act, back, tip] ... [3]
function lists(x, y) {
  const S = ['s:a', 'card', 's:DA', ''];
  const strings = []; S.forEach((s) => { strings.push(s.length); for (const c of s) strings.push(c.charCodeAt(0)); });
  const nodes = [1, 0, 1, x, y, 2, 0, 3, 3];
  return { nodes, strings };
}

function load() {
  const winOn = {}, window = { addEventListener(k, f) { winOn[k] = f; } };
  const body = element('body');
  const document = {
    body, documentElement: body, activeElement: null,
    createElementNS: (_, tag) => element(tag),
    addEventListener() {},
  };
  window.document = document;
  const ctx = vm.createContext({ window, document, performance, setTimeout: () => 0, clearTimeout() {}, getComputedStyle: () => ({ opacity: '1' }) });
  new vm.Script(source, { filename: 'glue.js' }).runInContext(ctx);
  const G = window.__glue;
  const svg = element('svg');
  const dom = { svg, cam: element('g'), back: element('g'), lines: element('g'), arrows: element('g'), nodes: element('g'), over: element('g'), top: element('g'), box: null };
  dom.stage = stageOf(400, 300, svg);
  const memory = { buffer: new ArrayBuffer(4096) };
  let next = null;   // what the next frame draws: { x, y, cam, moved }
  const mod = {
    update() {}, state() { return '{}'; }, input() { return '{}'; },
    frame() {
      const { nodes, strings } = lists(next.x, next.y), f64 = new Float64Array(memory.buffer);
      f64.set(nodes, 0); f64.set(strings, 64);
      const c = next.cam;
      return [0, nodes.length, 0, 0, 0, 0, 0, 0, 1, 16 + (next.moved ? 1 : 0), c.s, c.tx, c.ty, c.w, c.h, 0, 0, 64 * 8, strings.length];
    },
  };
  G.use(mod, memory);
  G.attach(dom);
  G.wire();
  let ts = 0;
  const frame = (x, y, cam, moved) => { next = { x, y, cam, moved }; G.tick((ts += 16)); };
  return { G, dom, frame, winOn };
}

test('while a box is in his hand the stage does not scroll with it; let go, the scroll reaches the grown canvas', () => {
  const { dom, frame, winOn } = load();
  const cam = { s: 1, tx: 0, ty: 0, w: 2000, h: 1500 };
  frame(500, 100, cam, true);
  dom.stage.scrollLeft = 300;            // he has scrolled: the box is at 200 on the screen, the first box in view
  const g = dom.nodes.children.find((n) => n.getAttribute('data-k') === 's:a');
  assert.ok(g, 'the box is drawn');
  dom.stage.listeners.mousedown({ button: 0, offsetX: 10, offsetY: 10, clientX: 200, clientY: 100, target: g });
  // the hand moves the box 100 px right: the picture's camera is the same
  frame(600, 100, cam, false);
  assert.equal(dom.stage.scrollLeft, 300, 'the stage scrolled with the box in his hand');
  frame(700, 100, cam, false);
  assert.equal(dom.stage.scrollLeft, 300, 'the stage scrolled with the box in his hand');
  // let go: the camera is fitted to the grown picture (the box went 400 px left of it): the picture shifts 400 px right
  // and the canvas is 400 px wider. The box he let go stays where it is on the screen, and the scroll goes past the old size
  winOn.mouseup({ clientX: 0, clientY: 0 });
  frame(700, 100, { s: 1, tx: 400, ty: 0, w: 2400, h: 1500 }, true);
  assert.equal(dom.stage.scrollLeft, 700, 'the dropped box keeps its place on the screen');
  frame(700, 100, { s: 1, tx: 400, ty: 0, w: 2400, h: 1500 }, false);
  dom.stage.scrollLeft = 5000;
  assert.equal(dom.stage.scrollLeft, 2000, 'the stage scrolls to the end of the grown canvas');
});
