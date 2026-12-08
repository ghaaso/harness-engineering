// The screen Now (pictures 01, 10, 12, 13; ts-S8; R-001, R-092, R-095): the block above the tree and, at 1000 px and less,
// the tree as an indented list. What it says is the Rust screen's statements (picture::screens::now); this file only draws
// them with their marks and moves the layer control. It never makes a fact: a statement that is not known is drawn with
// its "?", a plan that is not known has no bar.
//
// The statements come in the order picture::screens::now gives them: needs_you, needs_more, needs_when, needs_step,
// needs_why, away, layer, scope, shown ("N sessions and M folds"), then five statements per row (title, word, plan, step,
// place: "Layer 2"), then one per fold. The headline and each word carry `about` (the session and the word), which is how
// a button names its session.
//
// Now is the picture: the frame hides its own mount on Now. So on the live page this script mounts its block inside the
// stage, above the tree (mount below), reads the screen from the Wasm module itself and follows the picture's layer
// (window.__tool.state().view.layer). The buttons "Fewer layers" and "More layers" press the keys - and +, the same keys the
// keyboard uses (the wheel does the same in Rust), so one path changes the layer. A button that opens another screen sends
// the page the event "screens:open" ({ screen, args }), which the frame answers.
(function (S, win) {
  'use strict';
  var NARROW = 1000;                                   // the picture's own narrow width: at this width and less, the list
  var PER_ROW = 5, HEAD = 9;
  var STYLE = '<style>.nb{padding:14px 24px 6px;max-width:1500px}.nb h2{font-size:26px;margin:0 0 4px;line-height:1.25}' +
    '.nb .ic{display:inline-block;width:26px;height:26px;border-radius:6px;background:#b42318;color:#fff;font-weight:700;text-align:center;line-height:26px;margin-right:10px;vertical-align:middle}' +
    '.nb .ic.ask{background:#1d4ed8}.nb .det{margin:0 0 10px;color:#4a4f57}.nb .btns{display:flex;gap:10px;margin:0 0 12px;flex-wrap:wrap}' +
    '.nb .btns button{border:1px solid #bbb;background:#fff;border-radius:6px;padding:8px 14px;font:inherit;font-weight:600;cursor:pointer}' +
    '.nb .btns .first{background:#1b1b1b;color:#fff;border-color:#1b1b1b}.nb .line{margin:6px 0 14px}.nb .line button{background:none;border:0;color:#1d4ed8;font:inherit;cursor:pointer;padding:0}' +
    '.nb .why{min-height:1.2em;margin:0 0 8px;color:#6b4e00}.nb .bar{display:flex;gap:12px;align-items:center;flex-wrap:wrap;margin:4px 0 8px}' +
    '.nb .bar .push{margin-left:auto;display:flex;gap:8px;align-items:center}.nb .bar button{border:1px solid #bbb;background:#fff;border-radius:6px;padding:4px 10px;font:inherit;cursor:pointer}' +
    '.nb .bar button[aria-disabled="true"]{color:#8a9099;cursor:default}' +
    '.nl{list-style:none;margin:0;padding:0 24px 20px}.nl li{display:flex;flex-wrap:wrap;gap:4px 10px;align-items:baseline;padding:7px 0}.nl li.d2{margin-left:26px}.nl li.d3{margin-left:52px}.nl li.d4{margin-left:78px}' +
    '.nl .t{font-weight:600}.nl .w{font-size:13px;color:#4a4f57}.nl .stp{flex-basis:100%;font-size:13px;color:#4a4f57;margin-left:2px}' +
    '.nl .pb{display:inline-flex;gap:2px;vertical-align:middle}.nl .pb i{display:inline-block;width:14px;height:5px;border-radius:2px;background:#d9d6d0}.nl .pb i.on{background:#1b1b1b}' +
    '.nl li.fold{color:#4a4f57}</style>';

  function esc(s) { return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;'); }
  function said(st) {
    var m = S.markOf(st);
    return '<span class="st ' + m.cls + '" title="' + esc(m.title) + '">' + (m.cls === 'mk-nk' ? '<i class="q" aria-hidden="true">?</i> ' : '') + esc(st.says || st.text || '') + '</span>';
  }
  // the two numbers of "3 of 6 steps", "Layer 2 of 3", "7 sessions and 2 folds"; null when the text has not two
  function num(t) { var m = /(\d+)\D+(\d+)/.exec(t || ''); return m ? [Number(m[1]), Number(m[2])] : null; }
  function depth(st) { var m = /(\d+)/.exec((st && st.says) || ''); return m ? Math.min(Number(m[1]), 4) : 1; }

  // the screen's statements by place; null when the screen was not read (the frame then draws them plainly)
  function parts(out) {
    var l = out && out.statements;
    if (!l || l.length < HEAD) return null;
    var sh = l[8].how === 'not known' ? null : num(l[8].says), rows = [], i;
    if (!sh) return null;
    for (i = 0; i < sh[0]; i++) {
      var r = l.slice(HEAD + PER_ROW * i, HEAD + PER_ROW * (i + 1));
      if (r.length < PER_ROW) return null;
      rows.push({ title: r[0], word: r[1], plan: r[2], step: r[3], place: r[4] });
    }
    var from = HEAD + PER_ROW * sh[0];
    return { needs: l[0], more: l[1], when: l[2], step: l[3], why: l[4], away: l[5], layer: l[6], scope: l[7], rows: rows, folds: l.slice(from, from + sh[1]) };
  }
  // what the headline is about: 'asks you', 'stopped with no report', or '' when no session needs him
  function kind(p) { return (p.needs.about && p.needs.about.value) || ''; }
  function sessionOf(st) { return (st && st.about && st.about.session) || ''; }
  // the layer on show: the picture's own (window.__tool.state().view.layer), else the one the statement says
  function layerOf(p, state) {
    var v = state && state.view && state.view.layer;
    if (v && typeof v.at === 'number' && typeof v.of === 'number') return { at: v.at, of: v.of };
    var n = num(p.layer.says);
    return n && p.layer.how !== 'not known' ? { at: n[0], of: n[1] } : null;
  }

  function control(lay) {
    var off = !lay, atTop = lay && lay.at >= lay.of, atOne = lay && lay.at <= 1;
    return '<span class="lyr">Layers <button type="button" data-layer="-" aria-label="Fewer layers" aria-disabled="' + (off || atOne ? 'true' : 'false') + '">&minus;</button> ' +
      '<b class="cnt">' + (lay ? lay.at + ' of ' + lay.of : '<span class="mk-nk" title="not known: the screen was not read">?</span>') + '</b> ' +
      '<button type="button" data-layer="+" aria-label="More layers" aria-disabled="' + (off || atTop ? 'true' : 'false') + '">+</button></span> <span class="hint">or the mouse wheel</span>';
  }
  function block(p, lay) {
    var k = kind(p), h = '<section class="nb" aria-label="What needs you">';
    if (k) {
      h += '<h2><span class="ic' + (k === 'asks you' ? ' ask' : '') + '" aria-hidden="true">' + (k === 'asks you' ? '?' : '!') + '</span>' + said(p.needs) + '</h2>';
      h += '<p class="det">' + said(p.when) + ' &middot; ' + said(p.step) + ' ' + said(p.why) + '</p>';
      h += '<div class="btns"><button type="button" class="first" data-app>Open in the app</button>' +
        '<button type="button" data-open="' + (k === 'asks you' ? 'question' : 'tree') + '" data-session="' + esc(sessionOf(p.needs)) + '">See its sessions</button></div>';
      h += '<p class="why" data-why role="status" aria-live="polite"></p>';
      if (/^\d/.test(p.more.says || '')) h += '<p class="det">' + said(p.more) + '</p>';
    }
    h += '<p class="line">' + (k ? '' : said(p.needs) + ' ') + '<button type="button" data-open="away">' + esc(p.away.says || p.away.text || '') + ' &rsaquo;</button></p>';
    h += '<div class="bar"><span>Sessions of the last 24 hours</span> ' + said(p.scope) + ' <button type="button" data-open="older">Older</button>' +
      '<span class="push">' + control(lay) + '</span></div></section>';
    return h;
  }
  // a plan bar of the statement "3 of 6 steps"; none when the plan is not known
  function planBar(plan) {
    var n = plan.how === 'not known' ? null : num(plan.says);
    if (!n || n[1] < 1) return '';
    var total = Math.min(n[1], 12), done = Math.min(n[0], total), s = '';
    for (var i = 0; i < total; i++) s += '<i' + (i < done ? ' class="on"' : '') + '></i>';
    return '<span class="pb" role="img" aria-label="' + esc(plan.says) + '">' + s + '</span>';
  }
  // the tree as an indented list: every row of the screen in its order, indented by its layer, with its word and bar
  function list(p) {
    var h = '<ul class="nl">';
    p.rows.forEach(function (r) {
      h += '<li class="d' + depth(r.place) + '" data-session="' + esc(sessionOf(r.word)) + '"><span class="t">' + said(r.title) + '</span> <span class="w">' + said(r.word) + '</span> ' + planBar(r.plan) + ' <span class="w">' + said(r.plan) + '</span>';
      if (r.step.how !== 'not known' && r.step.says) h += '<span class="stp">' + said(r.step) + '</span>';
      h += '</li>';
    });
    p.folds.forEach(function (f) { h += '<li class="fold">' + said(f) + '</li>'; });
    return h + '</ul>';
  }

  // the block and, when narrow, the list; null when the screen was not read
  function html(out, o) {
    var p = parts(out);
    if (!p) return null;
    o = o || {};
    return STYLE + block(p, layerOf(p, o.state)) + (o.narrow ? list(p) : '');
  }

  function dispatchKey(doc, key) {
    var Ev = (win && win.KeyboardEvent) || (typeof KeyboardEvent !== 'undefined' ? KeyboardEvent : null);
    if (Ev && doc && doc.dispatchEvent) doc.dispatchEvent(new Ev('keydown', { key: key, bubbles: true }));
  }
  // what a click on the block does: a layer button presses the key, a button that opens a screen sends the event,
  // "Open in the app" says why it cannot act
  function onClick(el, doc, send) {
    return function (e) {
      var b = e.target && e.target.closest ? e.target.closest('[data-layer],[data-open],[data-app]') : null;
      if (!b) return;
      if (b.hasAttribute('data-layer')) { if (b.getAttribute('aria-disabled') !== 'true') dispatchKey(doc, b.getAttribute('data-layer')); return; }
      if (b.hasAttribute('data-open')) { var a = {}, s = b.getAttribute('data-session'); if (s) a.session = s; send({ screen: b.getAttribute('data-open'), args: a }); return; }
      var w = el.querySelector ? el.querySelector('[data-why]') : null;
      if (w) w.textContent = 'Opening a session in the app is not connected: nothing in the page or the app’s records can open it there.';
    };
  }
  // the frame's slot: the block and the list in `el`
  function render(el, out) {
    var h = html(out, { narrow: true });
    if (h === null) { el.innerHTML = S.plainHtml('now', out); return; }
    el.innerHTML = h;
    var doc = win && win.document;
    el.addEventListener('click', onClick(el, doc, function (d) { if (doc && win.CustomEvent) doc.dispatchEvent(new win.CustomEvent('screens:open', { detail: d })); }));
  }

  // The live page: the block lives in the stage above the tree; the tree (#pic) gives way to the list at 1000 px and less.
  // io = { doc, stage, pic, read(layer) -> out|null, state() -> __tool.state()|null, send({ screen, args }) }
  function mount(io) {
    var host = io.doc.createElement('div'), last = null;
    host.id = 'nowblock';
    io.stage.insertBefore(host, io.pic);
    host.addEventListener('click', onClick(host, io.doc, io.send));
    function refresh() {
      var st = null, out = null;
      try { st = io.state(); } catch (e) { st = null; }
      var at = st && st.view && st.view.layer && st.view.layer.at;
      try { out = io.read(at); } catch (e) { out = null; }
      var narrow = io.stage.clientWidth > 0 && io.stage.clientWidth <= NARROW;
      var h = html(out, { narrow: narrow, state: st });
      if (h === null) h = STYLE + '<section class="nb"><h2>Now</h2><p>' + said({ says: 'What needs you: not known', how: 'not known', record: 'not known: the screen was not read' }) + '</p></section>';
      if (io.pic && io.pic.style) io.pic.style.display = narrow ? 'none' : '';
      if (h !== last) { last = h; host.innerHTML = h; }
      return host;
    }
    return { refresh: refresh, host: host };
  }

  // the live page's own wiring: reads the screen from the Wasm module, refreshes on new data, a key, the wheel, a click
  // and a resize
  function boot(w) {
    var d = w.document, stage = d.getElementById('stage'), pic = d.getElementById('pic');
    if (!stage || !pic || !w.__glue) return null;
    var mod = null, soon = 0;
    var m = mount({
      doc: d, stage: stage, pic: pic,
      state: function () { return w.__tool && w.__tool.state ? w.__tool.state() : null; },
      read: function (layer) {
        if (!mod || typeof mod.screen !== 'function') return null;
        var a = { tzMinutes: -new Date().getTimezoneOffset() };
        if (layer) a.layer = layer;
        return JSON.parse(mod.screen('now', JSON.stringify(a)));
      },
      send: function (detail) { d.dispatchEvent(new w.CustomEvent('screens:open', { detail: detail })); }
    });
    function later() { if (!soon) soon = w.setTimeout(function () { soon = 0; m.refresh(); }, 60); }
    var up = w.__glue.update;
    w.__glue.update = function () { var r = up.apply(this, arguments); later(); return r; };
    ['keydown', 'wheel', 'click'].forEach(function (k) { d.addEventListener(k, later, true); });
    w.addEventListener('resize', later);
    import('/wasm/picture.js').then(function (x) { mod = x; later(); }).catch(function () { mod = null; later(); });
    later();
    return m;
  }

  var api = { parts: parts, html: html, list: list, block: block, planBar: planBar, control: control, kind: kind, layerOf: layerOf, render: render, mount: mount, boot: boot, NARROW: NARROW };
  if (win) win.ScreenNow = api;
  if (S) S.slot('now', function (el, out) { render(el, out); });
  if (win && win.document && typeof win.document.getElementById === 'function' && typeof win.addEventListener === 'function') {
    if (win.document.readyState === 'loading') win.document.addEventListener('DOMContentLoaded', function () { boot(win); });
    else boot(win);
  }
})(typeof window !== 'undefined' ? window.Screens : globalThis.Screens, typeof window !== 'undefined' ? window : globalThis);
