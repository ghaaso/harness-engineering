// The JavaScript half of the glue (PLAN.md row 2.3, unit l2-glue). It loads the Wasm module, calls update() when data
// changes, frame() once an animation frame and one input call a pointer or key event, and walks the flat draw lists the
// frame leaves in Wasm memory into the page's elements. Rules: FM-15 (at most 3 boundary calls a frame, counted in
// window.__wasmCalls), FM-29 (typed arrays onto Wasm memory are made only in views(), fresh every frame), FM-30
// (an error from an export is shown and the next frame still runs, R-055), FM-20 (the server's policy allows
// 'wasm-unsafe-eval', never 'unsafe-eval'), R-030 (the page builds window.__tool on G.tool below).
//
// The page gives it its elements once: __glue.attach({ stage, svg, cam, back, lines, arrows, nodes, over, top, box }),
// loads the module with __glue.load(dir) (dir holds the wasm-bindgen `--target web` pair picture.js and picture_bg.wasm), gives
// it the data with __glue.update(text), and calls __glue.tick(ts) from requestAnimationFrame. __glue.wire() listens for
// the wheel, the pointer and the keys on the stage and the document. What a step asks of the page outside the picture
// (a toast, the sheet, a pane) comes to __glue.onEffects(fn) as an object.
//
// What frame() returns, and the draw list, are described in rust/glue/src/lib.rs and crates/picture/src/layout/draw.rs.
(function () {
  'use strict';
  var mod = null, memory = null, wasmUrl = '', modUrl = '', freshN = 0, dom = null, lastData = null, lastSet = null;
  var calls = { lastFrame: 0, max: 0, now: 0 };
  var G = { calls: calls, onEffects: function () {}, overlays: function () { return 0; }, panesOpen: function () { return false; } };
  var NS = 'http://www.w3.org/2000/svg';
  var TAGS = ['rect', 'text', 'path', 'circle', 'ellipse', 'g', 'title'];
  var ATTRS = ['class', 'x', 'y', 'width', 'height', 'rx', 'ry', 'cx', 'cy', 'r', 'd', 'fill', 'fill-opacity', 'stroke', 'stroke-width',
    'stroke-dasharray', 'stroke-linecap', 'stroke-linejoin', 'paint-order', 'opacity', 'marker-end', 'font-size', 'font-weight',
    'text-anchor', 'data-ev', 'data-from', 'data-to'];
  var COL = { passed: '#178f60', refused: '#c97a00', failed: '#d42a1c', used: '#3d4a5c' };
  var RESULT = [null, 'passed', 'refused', 'failed', 'used'];
  var last = null;          // the numbers the last frame() returned
  var pending = null;       // the pointer's newest position since the last frame: one move call a frame, not one an event
  var down = null;          // where the press began, for the dragged box
  var held = null;          // the box under the press (its <g>): while it is dragged it is drawn at its place at once
  var springs = {}, springTs = 0; // the boxes following their place frame by frame (pushed aside, or just let go)
  var perf = { frames: 0, slowest: 0, over34: 0 }, lastTs = 0;

  // the only place that reads Wasm memory: fresh views each frame, since a grown memory detaches old ones (FM-29.grep)
  function views(mem, at, len) {
    return new Float64Array(mem.buffer, at, len);
  }

  // one boundary call, counted for FM-15.calls
  function cross(fn) {
    calls.now++;
    return fn();
  }

  function esc(s) { return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;'); }

  // the string table of a frame: each string is its length and its UTF-16 code units
  function readStrings(a) {
    var out = [], i = 0, n = a.length;
    while (i < n) {
      var len = a[i++], s = '';
      if (!(len >= 0) || i + len > n) throw new Error('draw list: a string is cut short at ' + i);
      for (var k = 0; k < len; k++) s += String.fromCharCode(a[i++]);
      out.push(s);
    }
    return out;
  }

  function pathOf(a, at, count) {
    var d = '', i = at;
    for (var k = 0; k < count; k++) {
      var cmd = a[i++], letter = String.fromCharCode(cmd), argc = { M: 2, L: 2, H: 1, V: 1, C: 6, Q: 4, Z: 0, l: 2, h: 1, v: 1, a: 7, z: 0 }[letter];
      if (argc === undefined) throw new Error('draw list: unknown path command ' + cmd + ' at ' + (i - 1));
      d += letter;
      for (var j = 0; j < argc; j++) d += (j ? ' ' : '') + a[i++];
    }
    return { d: d, next: i };
  }

  // one list of the draw list into markup: nodes (a keyed node each) or the elements of the lines and over layers
  function decode(b, S, withNodes) {
    var nodes = [], top = '', stack = [], i = 0, n = b.length;
    function fail(why) { throw new Error('draw list: ' + why + ' at ' + i); }
    function str(x) { if (!(x >= 0) || x >= S.length || x % 1 !== 0) fail('string index ' + x + ' is not in the table of ' + S.length); return S[x]; }
    function emit(s) {
      for (var q = stack.length - 1; q >= 0; q--) if (stack[q].node) { stack[q].node.html += s; return; }
      top += s;
    }
    while (i < n) {
      var code = b[i++];
      if (code === 1) {
        var node = { k: str(b[i++]), kind: str(b[i++]), x: b[i++], y: b[i++], act: str(b[i++]), back: b[i++] !== 0, tip: str(b[i++]), html: '' };
        nodes.push(node); stack.push({ node: node });
      } else if (code === 2) {
        var tag = TAGS[b[i++] - 1], na = b[i++], attrs = '';
        if (!tag) fail('unknown tag');
        for (var a = 0; a < na; a++) {
          var name = ATTRS[b[i++] - 1], kind = b[i++], v;
          if (!name) fail('unknown attribute');
          if (kind === 1) v = b[i++]; else if (kind === 2) v = str(b[i++]);
          else if (kind === 3) { var p = pathOf(b, i + 1, b[i]); v = p.d; i = p.next; } else fail('unknown value kind ' + kind);
          attrs += ' ' + name + '="' + esc(v) + '"';
        }
        emit('<' + tag + attrs + '>'); stack.push({ tag: tag });
      } else if (code === 4) emit(esc(str(b[i++])));
      else if (code === 3) {
        var f = stack.pop(); if (!f) fail('end with nothing open');
        if (f.tag) emit('</' + f.tag + '>');
      } else fail('unknown code ' + code);
    }
    if (stack.length) fail(stack.length + ' entries not closed at the end');
    return withNodes ? nodes : top;
  }

  // ---------- the picture's elements (the keyed scene of tool/src/app.js apply()) ----------
  var els = {}, linesHtml = null, overHtml = '', camApplied = null;
  function tr(x, y) { return 'translate(' + x + 'px,' + y + 'px)'; }
  // His place (R-093, N5): the box he acted on, else the first box in view, keeps its place on the screen. This is the rule of
  // logic/camera.rs pick_anchor and anchored_scroll, run here on the numbers the last frame left (no boundary call, FM-15).
  var acted = null, firstDone = false;   // the key of the box he last acted on; the first picture drawn
  // The point of a box his hand holds, in picture px from the box's corner (set at the press). Let go after a move, the
  // picture the drop lays out keeps that point where the hand left it on the screen, whatever scale the grown picture takes.
  var grip = null;
  function anchorOf(r) {
    if (!camApplied) return null;
    var d = dom, W = d.stage.clientWidth, H = d.stage.clientHeight, sx0 = d.stage.scrollLeft, sy0 = d.stage.scrollTop, kept = {}, best = null;
    r.nodes.forEach(function (n) { kept[n.k] = 1; });
    function at(k, ox, oy) { return { k: k, ox: ox, oy: oy, sx: (els[k].x + ox) * camApplied.s + camApplied.tx - sx0, sy: (els[k].y + oy) * camApplied.s + camApplied.ty - sy0 }; }
    if (grip && grip.dropped && els[grip.k] && kept[grip.k]) return at(grip.k, grip.ox, grip.oy);
    if (acted && els[acted] && kept[acted]) return at(acted, 0, 0);
    Object.keys(els).forEach(function (k) {
      if (!kept[k] || els[k].back) return;
      var p = at(k, 0, 0);
      if (p.sx < 0 || p.sx > W || p.sy < 0 || p.sy > H) return;
      if (!best || p.sy < best.sy || (p.sy === best.sy && p.sx < best.sx)) best = p;
    });
    return best;
  }
  function placeKept(anc, r) {
    var d = dom, W = d.stage.clientWidth, H = d.stage.clientHeight, c = camApplied, left = d.stage.scrollLeft, top = d.stage.scrollTop;
    if (anc) {
      var n = null;
      r.nodes.forEach(function (q) { if (q.k === anc.k) n = q; });
      if (n) { left = (n.x + anc.ox) * c.s + c.tx - anc.sx; top = (n.y + anc.oy) * c.s + c.ty - anc.sy; }
    }
    d.stage.scrollLeft = Math.min(Math.max(left, 0), Math.max((c.w || 0) - W, 0));
    d.stage.scrollTop = Math.min(Math.max(top, 0), Math.max((c.h || 0) - H, 0));
  }

  // The first view (C-094, R-009): the rule of logic/camera.rs first_scroll, run here on the numbers of the first picture (no
  // boundary call per frame, FM-15; the one counts read is made once). The stage opens at the top, lower only when the first
  // waiting box would lie below it; "You" stays on it when both fit; never sideways.
  var FIRST_MARGIN = 8;
  function firstView(r, cam) {
    var d = dom, H = d.stage.clientHeight;
    if (!(cam.h > H)) return;
    var c = G.input('counts', 0, 0, 0, ''), tags = (c && c.waits && c.waits.sessions) || [], you = null, wait = null;
    function box(n) { var e = els[n.k], b = e && e.g.getBBox ? e.g.getBBox() : null; return b ? { y0: n.y, y1: n.y + b.height } : null; }
    r.nodes.forEach(function (n) {
      if (n.back || !n.act) return;
      var b = box(n); if (!b) return;
      if (n.act === 'you') you = b;
      else if (tags.some(function (t) { return n.act === 's:' + t; }) && (!wait || b.y0 < wait.y0)) wait = b;
    });
    if (!wait) return;
    function top(b) { return b.y0 * cam.s + cam.ty - FIRST_MARGIN; }
    function bottom(b) { return b.y1 * cam.s + cam.ty + FIRST_MARGIN; }
    var y = Math.min(Math.max(bottom(wait) - H, 0), Math.max(top(wait), 0));
    if (you && bottom(wait) - top(you) <= H) y = Math.max(top(you), 0);
    d.stage.scrollTop = Math.min(Math.max(y, 0), Math.max(cam.h - H, 0));
  }
  function applyPicture(r, f, instant) {
    var d = dom, fresh = [], seen = {}, moved = (f[9] & 1) !== 0, jump = (f[9] & 8) !== 0, anc = anchorOf(r);
    if (instant) d.svg.classList.add('instant');
    r.nodes.forEach(function (n) {
      var e = els[n.k], html = n.html + (n.tip ? '<title>' + esc(n.tip) + '</title>' : ''); seen[n.k] = 1;
      if (!e) {
        var g = document.createElementNS(NS, 'g'); g.setAttribute('class', 'n'); g.setAttribute('data-k', n.k);
        g.style.transform = tr(n.x, n.y); g.style.opacity = 0; g.innerHTML = html; (n.back ? d.back : d.nodes).appendChild(g);
        e = els[n.k] = { g: g, html: html, x: n.x, y: n.y, back: n.back }; fresh.push(g);
      } else {
        if (e.x !== n.x || e.y !== n.y) {
          if (down && held && e.g === held) {
            // in his hand: at the pointer every frame, no glide (a glide given a new place every frame never arrives)
            if (!e.held) { e.held = true; liftHeld(e.g); }
            e.g.style.transform = tr(n.x, n.y); e.cx = n.x; e.cy = n.y;
          } else if ((down && held) || springs[n.k]) {
            follow(n.k, e, n.x, n.y);
          } else {
            e.g.style.transform = tr(n.x, n.y);
          }
          e.x = n.x; e.y = n.y;
        }
        if (e.html !== html) { e.g.innerHTML = html; e.html = html; }
      }
      e.g.setAttribute('data-a', n.act); e.g.classList.toggle('act', !!n.act);
      // N14, R-013: every box can be reached with Tab and says what it is; so can each action inside one (the draw list
      // is rewritten when a box's html changes, which drops the marks on what was inside it)
      e.g.setAttribute('tabindex', '0'); e.g.setAttribute('role', n.act ? 'button' : 'group');
      e.g.setAttribute('aria-label', n.tip || n.k);
      Array.prototype.forEach.call(e.g.querySelectorAll('[data-a]'), function (a) {
        if (a.hasAttribute('tabindex')) return;
        a.setAttribute('tabindex', '0'); a.setAttribute('role', 'button'); a.setAttribute('aria-label', a.getAttribute('data-a'));
      });
    });
    Object.keys(els).forEach(function (k) {
      if (seen[k]) return; var g = els[k].g; delete els[k]; g.style.opacity = 0; g.style.pointerEvents = 'none';
      setTimeout(function () { g.remove(); }, instant ? 0 : 300);
    });
    var cam = { s: f[10], tx: f[11], ty: f[12], w: f[13], h: f[14] };
    if (!camApplied || moved) {
      d.cam.style.transform = tr(cam.tx, cam.ty) + ' scale(' + cam.s + ')';
      d.svg.style.width = cam.w ? Math.ceil(cam.w) + 'px' : '100%'; d.svg.style.height = cam.h ? Math.ceil(cam.h) + 'px' : '100%';
      camApplied = cam;
    }
    // no jump to the top (his point 6): a first picture starts at the top, any later one keeps his place. Not while a box
    // is in his hand: that box moves, the camera holds (Page::camera), and a scroll that kept it in place would carry the
    // pointer's point with it and the box would run from the hand; let go, the grown camera comes and the place is kept
    if (camApplied && firstDone && !(down && held) && (anc || moved || jump)) placeKept(anc, r);
    if (grip && grip.dropped) grip = null;
    if (!firstDone) { firstDone = true; if (!(Number(addr.y) > 0)) firstView(r, cam); restorePlace(); }
    if (r.lines !== linesHtml) {
      linesHtml = r.lines;
      var lg = document.createElementNS(NS, 'g'); lg.setAttribute('class', 'll'); lg.innerHTML = r.lines;
      if ((down && held) || Object.keys(springs).length) {
        // a box is in his hand or still settling: the lines are redrawn at once, a fade every frame would never finish
        while (d.lines.firstChild) d.lines.firstChild.remove();
        lg.style.transition = 'none'; lg.style.opacity = 1; d.lines.appendChild(lg);
      } else {
        Array.prototype.forEach.call(d.lines.children, function (o) { o.style.transitionDelay = '0s'; o.style.opacity = 0; setTimeout(function () { o.remove(); }, instant ? 0 : 260); });
        lg.style.opacity = 0;
        if (jump && moved && !instant) lg.style.transitionDelay = '.3s';
        d.lines.appendChild(lg); fresh.push(lg);   // each line names the two boxes it joins (data-from, data-to) in the draw list
      }
    }
    if (r.over !== overHtml) { overHtml = r.over; d.over.innerHTML = r.over; }
    if (fresh.length) { void getComputedStyle(fresh[0]).opacity; fresh.forEach(function (g) { g.style.opacity = 1; }); }
    if (instant) { void getComputedStyle(d.svg).opacity; d.svg.classList.remove('instant'); }
    document.body.setAttribute('data-scale', cam.s.toFixed(3));
  }

  // ---------- the address (N13): the view, the opened box and his place are in the page's address ----------
  // #v=<level>&o=<open box>&y=<scroll top>&x=<scroll left>, written with replaceState (no history entry a frame).
  function parseAddress() {
    var o = {}, h = typeof location !== 'undefined' ? String(location.hash || '').replace(/^#/, '') : '';
    h.split('&').forEach(function (p) { var i = p.indexOf('='); if (i > 0) o[p.slice(0, i)] = decodeURIComponent(p.slice(i + 1)); });
    return o;
  }
  var addr = parseAddress(), addrTimer = 0;
  function writeAddress() {
    addrTimer = 0;
    if (!mod || !dom || typeof history === 'undefined') return;
    var a = G.input('address', 0, 0, 0, '').address, parts = a ? [a] : [];
    parts.push('y=' + Math.round(dom.stage.scrollTop), 'x=' + Math.round(dom.stage.scrollLeft));
    var h = '#' + parts.join('&');
    if (location.hash !== h) history.replaceState(null, '', h);
  }
  function addressSoon() { if (!addrTimer) addrTimer = setTimeout(writeAddress, 250); }
  function restorePlace() {
    var y = Number(addr.y), x = Number(addr.x), d = dom;
    if (y > 0) d.stage.scrollTop = y;
    if (x > 0) d.stage.scrollLeft = x;
  }
  G.address = function () { return addr; };

  // ---------- a box in his hand, and the boxes that follow their place (the owner, 2026-12-03) ----------
  // The held box is drawn above the others, with a shadow, at its place each frame. A box pushed aside gets a new place
  // every frame while the hand moves; a CSS glide given a new place starts again from its slow beginning, so these
  // follow their place frame by frame instead and keep their speed when the place changes.
  function liftHeld(g) {
    var focused = document.activeElement === g;
    g.classList.add('held'); g.parentNode.appendChild(g);
    if (focused && g.focus) g.focus({ preventScroll: true });
    document.body.classList.add('dragging');
  }
  function follow(k, e, x, y) {
    if (e.cx === undefined || e.cx === null) { e.cx = e.x; e.cy = e.y; }
    e.tx = x; e.ty = y; e.g.classList.add('sprung'); springs[k] = e;
  }
  function letGo() {
    if (!held) return;
    var k = held.getAttribute('data-k'), e = els[k];
    held.classList.remove('held'); document.body.classList.remove('dragging');
    if (e && e.held) { e.held = false; follow(k, e, e.x, e.y); }
    held = null;
  }
  function stepSprings(ts) {
    var keys = Object.keys(springs);
    if (!keys.length) { springTs = 0; return; }
    var dt = springTs ? Math.min(Math.max(ts - springTs, 0), 50) : 8, a = 1 - Math.exp(-dt / 50); springTs = ts;
    keys.forEach(function (k) {
      var e = springs[k];
      if (els[k] !== e) { delete springs[k]; return; }
      e.cx += (e.tx - e.cx) * a; e.cy += (e.ty - e.cy) * a;
      if (Math.abs(e.tx - e.cx) < 0.25 && Math.abs(e.ty - e.cy) < 0.25) {
        e.cx = e.tx; e.cy = e.ty; e.g.style.transform = tr(e.cx, e.cy);
        if (!down) { delete springs[k]; e.g.classList.remove('sprung'); e.cx = null; }
        return;
      }
      e.g.style.transform = tr(e.cx, e.cy);
    });
  }

  // ---------- the arrows and result labels of one frame (the top list) ----------
  var live = {}, tops = {};
  function mark(result, x, y, col, sw) {
    if (result === 'failed') return '<path d="M' + x + ',' + (y - 6) + ' L' + (x + 6) + ',' + (y + 4.8) + ' L' + (x - 6) + ',' + (y + 4.8) + ' Z" fill="' + col + '" stroke="' + col + '" stroke-width="1.6" stroke-linejoin="round"/>';
    if (result === 'refused') return '<path d="M' + x + ',' + (y - 6) + ' L' + (x + 6) + ',' + y + ' L' + x + ',' + (y + 6) + ' L' + (x - 6) + ',' + y + ' Z" fill="' + col + '"/>';
    return '<path d="M' + (x - 5.5) + ',' + y + ' l3.8,4.2 l7,-9" fill="none" stroke="' + col + '" stroke-width="' + sw + '" stroke-linecap="round" stroke-linejoin="round"/>';
  }
  function keyed(store, parent, id, html) {
    var e = store[id];
    if (!e) { e = store[id] = { g: document.createElementNS(NS, 'g'), html: null }; parent.appendChild(e.g); }
    if (html !== null && e.html !== html) { e.g.innerHTML = html; e.html = html; }
    e.used = true; return e.g;
  }
  function sweep(store) { Object.keys(store).forEach(function (k) { if (store[k].used) store[k].used = false; else { store[k].g.remove(); delete store[k]; } }); }
  function drawTop(a, hidden) {
    var d = dom, i = 0, n = a.length, op = hidden ? '0' : '1';
    if (d.arrows.style.opacity !== op) { d.arrows.style.opacity = op; d.top.style.opacity = op; }
    function str() { var len = a[i++], s = ''; for (var k = 0; k < len; k++) s += String.fromCharCode(a[i++]); return s; }
    while (i < n) {
      var code = a[i++];
      if (code === 1) {
        var id = str(), col = str(), sw = a[i++], opacity = a[i++], tip = [a[i++], a[i++]], ang = a[i++], dot = [a[i++], a[i++]], np = a[i++], pts = '';
        for (var k = 0; k < np; k++) { pts += (k ? ' ' : '') + a[i].toFixed(1) + ',' + a[i + 1].toFixed(1); i += 2; }
        var g = keyed(live, d.arrows, id, '<polyline fill="none" stroke-linecap="round" stroke-linejoin="round"/><path d="M1,0 L-11,-5.5 L-11,5.5 Z"/><circle r="4.2"/>');
        var pl = g.firstChild, hd = pl.nextSibling, dt = hd.nextSibling;
        pl.setAttribute('points', pts); pl.setAttribute('stroke', col); pl.setAttribute('stroke-width', sw);
        hd.setAttribute('transform', 'translate(' + tip[0].toFixed(1) + ',' + tip[1].toFixed(1) + ') rotate(' + ang.toFixed(1) + ')'); hd.setAttribute('fill', col);
        dt.setAttribute('cx', dot[0]); dt.setAttribute('cy', dot[1]); dt.setAttribute('fill', col);
        g.style.opacity = opacity;
      } else if (code === 2) {
        var tid = str(), top = a[i++], result = RESULT[a[i++]], nr = a[i++], rects = [];
        for (var r = 0; r < nr; r++) rects.push({ x: a[i++], y: a[i++], w: a[i++], h: a[i++], rx: a[i++], fill: str(), stroke: str(), sw: a[i++] });
        var text = a[i++] ? str() : null, html = '', c = COL[result] || '#18212d', fold = tid.indexOf('fold|') === 0;
        rects.forEach(function (q, ix) {
          var pill = text !== null && ix === rects.length - 1;
          html += '<rect' + (pill && !fold ? ' class="al"' : '') + ' x="' + q.x + '" y="' + q.y + '" width="' + q.w + '" height="' + q.h + '" rx="' + q.rx + '" fill="' + q.fill + '" stroke="' + q.stroke + '" stroke-width="' + q.sw + '"/>';
          if (!pill) return;
          if (fold) html += mark(result, q.x + 12, q.y + 11, '#fff', 2.2) + '<text x="' + (q.x + 22) + '" y="' + (q.y + 15.6) + '" font-size="13" font-weight="700" fill="#fff">' + esc(text) + '</text>';
          else { var quiet = result === 'passed'; html += mark(result, q.x + 16, q.y + 13, quiet ? c : '#fff', 2.6) + '<text x="' + (q.x + 29) + '" y="' + (q.y + 17.8) + '" font-size="13.5" font-weight="700" fill="' + (quiet ? '#0f6f49' : '#fff') + '">' + esc(text) + '</text>'; }
        });
        keyed(tops, d.top, tid, html).style.opacity = top;
      } else throw new Error('draw list: unknown top entry ' + code + ' at ' + (i - 1));
    }
    sweep(live); sweep(tops);
  }

  // ---------- the module ----------
  // The text widths of the picture. The page lays the picture out with the real widths of its font, and the module cannot
  // ask the page once per string (FM-15). So the font's widths are read once, here, from the SVG text that draws it: each
  // weight's advances and the kerning of the ASCII pairs that have one, at 100 px (text width is linear in the size).
  // All text elements are written first and read after, so the page lays them out once. widths.rs sums them per string.
  var fontText = '';
  function fontTable() {
    if (typeof document === 'undefined' || !document.createElementNS) return;
    var NS = 'http://www.w3.org/2000/svg', R = 100, chars = '', pairs = [], i, a, b, fonts = [], rows = [];
    var ranges = [[32, 126], [160, 255], [0x2010, 0x2027], [0x2030, 0x203a], [0x2190, 0x2193], [0x2212, 0x2212], [0x2264, 0x2265], [0x25b2, 0x25bc]];
    ranges.forEach(function (r) { for (i = r[0]; i <= r[1]; i++) chars += String.fromCharCode(i); });
    for (a = 32; a < 127; a++) for (b = 32; b < 127; b++) pairs.push(String.fromCharCode(a, b));
    var svg = document.createElementNS(NS, 'svg');
    svg.setAttribute('width', '0'); svg.setAttribute('height', '0');
    svg.style.cssText = 'position:absolute;left:0;top:0;visibility:hidden;white-space:pre';
    // a lone space keeps its width only with xml:space preserve (SVG drops leading and trailing spaces)
    var text = function (g, t) { var e = document.createElementNS(NS, 'text'); e.setAttributeNS('http://www.w3.org/XML/1998/namespace', 'xml:space', 'preserve'); e.textContent = t; g.appendChild(e); return e; };
    [400, 600, 700].forEach(function (wt) {
      var g = document.createElementNS(NS, 'g');
      g.setAttribute('font-family', '"Segoe UI", system-ui, sans-serif'); g.setAttribute('font-size', String(R)); g.setAttribute('font-weight', String(wt));
      svg.appendChild(g);
      rows.push({ wt: wt, one: Array.prototype.map.call(chars, function (c) { return text(g, c); }), two: pairs.map(function (p) { return text(g, p); }) });
    });
    (document.body || document.documentElement).appendChild(svg);
    rows.forEach(function (r) {
      var w = r.one.map(function (e) { return e.getComputedTextLength(); }), adv = {}, kern = {};
      for (i = 0; i < chars.length; i++) adv[chars[i]] = w[i];
      r.two.forEach(function (e, j) { var p = pairs[j], k = e.getComputedTextLength() - adv[p[0]] - adv[p[1]]; if (Math.abs(k) > 0.001) kern[p] = k; });
      fonts.push({ weight: r.wt, chars: chars, w: w, kern: kern });
    });
    svg.remove();
    fontText = JSON.stringify({ size: R, fonts: fonts }); mod.input('widths', 0, 0, 0, fontText);
  }
  function absolute(u) { return typeof document !== 'undefined' && document.baseURI ? new URL(u, document.baseURI).href : u; }
  G.load = async function (dir) {
    var base = String(dir).replace(/\/$/, '');
    modUrl = absolute(base + '/picture.js'); wasmUrl = absolute(base + '/picture_bg.wasm');
    mod = await import(modUrl);
    var ex = await mod.default({ module_or_path: wasmUrl });
    memory = ex.memory;
    fontTable();
    window.__wasm = { memory: memory, update: mod.update, frame: mod.frame, input: mod.input, state: mod.state };
    window.__wasmReady = true;
    return window.__wasm;
  };
  // the module of a test build, loaded by the caller (node: initSync with the bytes)
  G.use = function (m, mem) { mod = m; memory = mem; window.__wasm = { memory: memory, update: m.update, frame: m.frame, input: m.input, state: m.state }; window.__wasmReady = true; };
  G.attach = function (e) { dom = e; };
  var startApplied = false;
  G.update = function (text) {
    lastData = text;
    var out = cross(function () { return mod.update(text); });
    if (!startApplied) {
      startApplied = true;
      var st = {}, own = [];
      if (addr.v !== undefined && addr.v !== '' && !isNaN(Number(addr.v))) st.level = Number(addr.v);
      if (addr.o) st.open = addr.o;
      if (addr.p === 'history') st.history = true;
      if (Object.keys(st).length) G.set(st);
      // the page's own address (what writeAddress leaves in the hash): the view, the opened session and the opened boxes
      ['page', 'level', 'open', 'group', 'sel', 'unfold', 'opened'].forEach(function (k) {
        if (addr[k] !== undefined) own.push(k + '=' + encodeURIComponent(addr[k]));
      });
      if (own.length) G.input('address', 0, 0, 0, own.join('&'));
    }
    return out;
  };
  // inputs a module built before the keyboard and places step does not know: refused with "unknown kind", and only that
  // refusal is let pass (every other error still shows); the page then simply has no such step
  var NEWER = { focus: 1, chevron: 1, places: 1, address: 1 };
  G.input = function (kind, x, y, v, t) {
    var out;
    try { out = cross(function () { return mod.input(kind, x || 0, y || 0, v || 0, t || ''); }); }
    catch (e) { if (NEWER[kind] && /unknown kind/.test(String(e && e.message || e))) return {}; throw e; }
    return out ? JSON.parse(out) : {};
  };
  // A state put on the page from outside (the page's own address, the tests' __tool.set) replaces what he was doing, as a load
  // does: the keyboard starts again at the top of the page, so the next Tab is the first stop and not the one after the last
  // (which wraps out of the page and takes the keys with it)
  function restartTabs() {
    var b = typeof document !== 'undefined' ? document.body : null, a = b && document.activeElement;
    if (!b || !b.focus) return;
    if (a && a !== b && a.blur) a.blur();
    b.setAttribute('tabindex', '-1'); b.focus(); b.removeAttribute('tabindex');
  }
  G.set = function (o) { lastSet = JSON.stringify(o); var out = G.input('set', 0, 0, 0, lastSet); restartTabs(); return out; };
  G.state = function () { return JSON.parse(cross(function () { return mod.state(); })); };
  G.perf = function (reset) { var p = { frames: perf.frames, slowest: perf.slowest, over34: perf.over34 }; if (reset) perf = { frames: 0, slowest: 0, over34: 0 }; return p; };

  // the draw lists of the last frame, copied out of Wasm memory: { nums, strings } (the nodes, lines and over lists in turn)
  function copyLists(mem, f) {
    var nums = [], k;
    for (k = 0; k < 3; k++) nums = nums.concat(Array.from(views(mem, f[2 * k], f[2 * k + 1])));
    return { nums: nums, strings: readStrings(views(mem, f[17], f[18])) };
  }
  G.drawList = function () { return copyLists(memory, last); };

  // the same data and the whole state of the page given to a second instance, and its first frame: the view, the clock, the
  // opened session and boxes (the address) and his places for the boxes (FM-29.grow compares it with the instance that grew)
  G.freshDrawList = async function () {
    freshN++;
    var m2 = await import(modUrl + '?fresh=' + freshN + '-' + Date.now()), ex = await m2.default({ module_or_path: wasmUrl });
    var st = JSON.parse(mod.state()), W = dom ? dom.stage.clientWidth : 1200, H = dom ? dom.stage.clientHeight : 700;
    var address = JSON.parse(mod.input('address', 0, 0, 0, '') || '{}').address || '';
    var places = JSON.parse(mod.input('places', 0, 0, 0, '') || '{}').places || '';
    if (fontText) m2.input('widths', 0, 0, 0, fontText);
    m2.update(lastData);
    if (address) m2.input('address', 0, 0, 0, address);
    if (places) m2.input('places', 0, 0, 0, places);
    m2.input('set', 0, 0, 0, JSON.stringify({ now: st.clock.m, level: st.view.level, open: st.view.open, group: st.view.group.length > 1 ? st.view.group : null, history: st.view.page === 'history', sel: st.view.sel, unfold: st.view.unfold, paused: true, instant: true }));
    var f = Array.from(m2.frame(0, W, H, 0));
    return copyLists(ex.memory, f);
  };
  // grows the memory by mb megabytes, runs the next frame and says whether the lists equal a fresh instance's
  G.growTest = async function (mb) {
    memory.grow(Math.ceil(mb * 16));
    G.tick(performance.now());
    var a = G.drawList(), b = await G.freshDrawList();
    return { equal: JSON.stringify(a.nums) === JSON.stringify(b.nums) && JSON.stringify(a.strings) === JSON.stringify(b.strings), nums: a.nums.length, strings: a.strings.length };
  };

  // one animation frame: the pointer's last position, then the frame; the picture is walked only when it was laid out
  G.tick = function (ts) {
    var d = dom, t0 = performance.now();
    calls.now = 0;
    try {
      if (pending) { var p = pending; pending = null; handle(G.input('move', p.x, p.y, 0, '')); }
      var f = cross(function () { return Array.from(mod.frame(ts, d.stage.clientWidth, d.stage.clientHeight, performance.now())); });
      last = f;
      if (f[9] & 16) {
        var S = readStrings(views(memory, f[17], f[18]));
        applyPicture({ nodes: decode(views(memory, f[0], f[1]), S, true), lines: decode(views(memory, f[2], f[3]), S, false), over: decode(views(memory, f[4], f[5]), S, false) }, f, (f[9] & 4) !== 0);
      }
      drawTop(views(memory, f[6], f[7]), (f[9] & 2) !== 0);
      stepSprings(ts);
      return f;
    } finally {
      calls.lastFrame = calls.now; if (calls.now > calls.max) calls.max = calls.now;
      var dt = lastTs ? ts - lastTs : 0; lastTs = ts;
      if (dt) { perf.frames++; if (dt > perf.slowest) perf.slowest = dt; if (dt > 34) perf.over34++; }
      G.lastWork = performance.now() - t0;
    }
  };

  // what a step asks of the page outside the picture, and the dragged box's line
  function handle(out) {
    addressSoon();
    if (out && out.box && dom && dom.box && down) {
      var b = dom.box, m = out.box;
      b.hidden = false; b.className = '';
      b.style.left = Math.min(down.cx, down.lx) + 'px'; b.style.top = Math.min(down.cy, down.ly) + 'px';
      b.style.width = Math.abs(down.lx - down.cx) + 'px'; b.style.height = Math.abs(down.ly - down.cy) + 'px';
      var sp = b.querySelector('span'); if (sp) sp.textContent = m.label;
    }
    if (out && Object.keys(out).length) G.onEffects(out);
    return out;
  }
  G.handle = handle;
  // the sessions outlined for a moment (a click that asks him to pick one) or by a dragged box
  // the box the module names takes the keyboard (not a click: no pane opens for it)
  var quiet = false, lastScroll = -1e9;
  G.focusBox = function (id) {
    var g = els[id] && els[id].g;
    if (!g) Object.keys(els).forEach(function (k) { if (!g && els[k].g.getAttribute('data-a') === id) g = els[k].g; });
    if (!g || !g.focus) return;
    quiet = true; try { g.focus(); if (g.scrollIntoView) g.scrollIntoView({ block: 'nearest', inline: 'nearest' }); } finally { quiet = false; }
  };
  G.pick = function (on) { Object.keys(els).forEach(function (k) { if (k.indexOf('s:') === 0) els[k].g.classList.toggle('pick', !!on); }); };
  G.nodeCount = function () { return Object.keys(els).length; };

  // the wheel, the pointer and the keys: each event is one input call; the pointer's moves are one call a frame
  G.wire = function () {
    var d = dom;
    function rel(e) { var r = d.svg.getBoundingClientRect(); return [e.clientX - r.left, e.clientY - r.top]; }
    // A picture larger than the window is moved by the wheel (R-009); the wheel steps only where the picture cannot move that
    // way (at the top for a turn in, at the bottom for a turn out) and has not been moving for half a second: a flick that
    // ends at an edge does not step, and a turn at the edge does (the same as a scroll that passes on at its end)
    function scrolls(e) {
      var s = d.stage, over = s.scrollHeight > s.clientHeight + 2 || s.scrollWidth > s.clientWidth + 2;
      if (!over) return false;
      var room = e.deltaY < 0 ? s.scrollTop > 0 : s.scrollTop + s.clientHeight < s.scrollHeight - 1;
      return room || performance.now() - lastScroll < 500;
    }
    d.stage.addEventListener('wheel', function (e) {
      var scroll = scrolls(e), q = rel(e);
      if (e.ctrlKey || !scroll) e.preventDefault();
      handle(G.input('wheel', q[0], q[1], e.deltaY, (e.ctrlKey ? 'ctrl ' : '') + (scroll ? 'scroll' : '')));
    }, { passive: false });
    // A press on a scroll bar lies past the stage's own width or height, measured from the stage's edge. Not offsetX: on a
    // box it is measured from the picture's corner, so on a scrolled stage a press on a box was taken for one on a bar (B4).
    function onBar(e) {
      var s = d.stage, r = s.getBoundingClientRect();
      return e.clientX - r.left - (s.clientLeft || 0) > s.clientWidth || e.clientY - r.top - (s.clientTop || 0) > s.clientHeight;
    }
    d.stage.addEventListener('mousedown', function (e) {
      if (e.button !== 0 || onBar(e)) return;
      var q = rel(e); down = { cx: e.clientX, cy: e.clientY, lx: e.clientX, ly: e.clientY };
      held = e.target && e.target.closest ? e.target.closest('g.n') : null;
      var k = held && held.getAttribute('data-k'), b = k && els[k], c = camApplied;
      grip = b && c ? { k: k, ox: (q[0] - c.tx) / c.s - b.x, oy: (q[1] - c.ty) / c.s - b.y, dropped: false } : null;
      G.input('down', q[0], q[1], 0, '');
    });
    window.addEventListener('mousemove', function (e) {
      var q = rel(e); pending = { x: q[0], y: q[1] };
      if (down) { down.lx = e.clientX; down.ly = e.clientY; }
    });
    window.addEventListener('mouseup', function (e) {
      if (!down) return;
      var q = rel(e); down = null; if (d.box) d.box.hidden = true; pending = null;
      // a box moved by his hand: the drop's picture keeps the point he held where he let it go, and the box is his last act
      var e0 = grip && els[grip.k];
      if (e0 && e0.held) { grip.dropped = true; acted = grip.k; } else grip = null;
      letGo();
      handle(G.input('up', q[0], q[1], 0, ''));
    });
    d.stage.addEventListener('mouseleave', function () { pending = null; G.input('leave', 0, 0, 0, ''); });
    d.stage.addEventListener('click', function (e) {
      // a box's chevron opens it in place (I1) and takes no step of its own
      var ch = e.target.closest ? e.target.closest('[data-chev]') : null;
      if (ch) { var cb = ch.closest('.n'); if (cb) { handle(G.input('chevron', 0, 0, 0, boxKey(cb))); return; } }
      // a failure or refusal tag is the page's (it opens what it was): the node it lies on takes no step, as in today's page
      if (e.target.closest && e.target.closest('[data-ev]')) return;
      var el = e.target.closest ? e.target.closest('.n.act, [data-a]') : null;
      if (el && el.getAttribute('data-k')) acted = el.getAttribute('data-k');
      if (el && el.getAttribute('data-a')) handle(G.input('click', 0, 0, G.panesOpen() ? 1 : 0, el.getAttribute('data-a')));
    });
    // N5, N14: detail opens on focus (by the keyboard) as on click; Enter and Space on a focused box act as a click
    function openBox(el) {
      if (!el || !el.getAttribute('data-a')) return;
      if (el.getAttribute('data-k')) acted = el.getAttribute('data-k');
      handle(G.input('click', 0, 0, G.panesOpen() ? 1 : 0, el.getAttribute('data-a')));
    }
    // the module knows which box has the keyboard (arrows move it; n and p go to the next box that waits)
    function boxKey(el) { return el.getAttribute('data-a') || el.getAttribute('data-k') || ''; }
    // R-013: Tab reaches a box and the arrow keys then move it; reaching it opens nothing (Enter and Space act)
    function boxOf(t) { return t && t.closest ? t.closest('.n') : null; }
    d.stage.addEventListener('focusin', function (e) {
      var el = boxOf(e.target);
      if (el) G.input('focus', 0, 0, 0, boxKey(el));
    });
    d.stage.addEventListener('focusout', function (e) {
      if (boxOf(e.target) && !boxOf(e.relatedTarget)) G.input('focus', 0, 0, 0, '');
    });
    d.stage.addEventListener('scroll', function () { lastScroll = performance.now(); addressSoon(); }, { passive: true });
    document.addEventListener('keydown', function (e) {
      if (e.ctrlKey || e.altKey || e.metaKey) return;
      var onBox = !!boxOf(e.target);
      if (onBox && (e.key === 'Enter' || e.key === ' ')) {
        var own = e.target.closest('[data-a]');
        if (own && own.getAttribute('data-a')) { e.preventDefault(); openBox(own); return; }
      }
      var typing = /^(INPUT|TEXTAREA)$/.test((e.target && e.target.tagName) || '');
      // O opens the older sessions from Now (the frame answers the event); on that screen screen-older.js takes the key to close it
      if (!typing && (e.key === 'o' || e.key === 'O') && window.CustomEvent) { e.preventDefault(); document.dispatchEvent(new window.CustomEvent('screens:open', { detail: { screen: 'older', args: {} } })); return; }
      var bits = G.overlays() | (typing ? 4 : 0), out = G.input('key', 0, 0, bits, e.key);
      if (Object.keys(out).length || (!typing && ['/', '+', '=', '-', ' ', 'ArrowLeft', 'ArrowRight'].indexOf(e.key) >= 0) || (onBox && e.key.indexOf('Arrow') === 0)) e.preventDefault();
      handle(out);
    });
  };

  // __tool as the checks and the page's own tests use it (R-030): the part the glue can answer
  G.tool = {
    set: function (o) { return G.set(o); }, state: function () { return G.state(); }, perf: function (r) { return G.perf(r); },
    aim: function (x, y) { return G.input('aim', x, y, 0, '').aim || []; },
    air: function (kind) { return G.input('air', 0, 0, 0, kind || 'hook').air; },   // the arrows in the air and the folds
    push: function (c) { return G.input('push', 0, 0, 0, JSON.stringify(c)); },
    drawList: function () { return G.drawList(); }, freshDrawList: function () { return G.freshDrawList(); }, growTest: function (mb) { return G.growTest(mb); },
  };
  G.decode = decode; G.readStrings = readStrings; G.views = views;
  window.__wasmCalls = calls;
  window.__glue = G;
})();
