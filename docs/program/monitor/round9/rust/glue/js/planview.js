// The plan view's JavaScript half (unit pv-view-2; owner: r58-0039; spec: the approved second drawing C:/planview-poc/v2/).
// The page loads this script once, after glue.js has loaded the Wasm module (front/index.html, loadPlanview()). It knows
// nothing of the plan: Rust lays a screen out and draws it into one flat list (picture::planview::draw); this file walks the
// list into SVG with the walker of glue.js (__glue.decode) and turns a click into the path the box carries.
//
// Boundary calls (FM-15): none a frame. plan_update(text) when plan data comes, plan_open(path, tz) when he goes somewhere,
// plan_state() for the breadcrumb and the strings of the list. Every export returns a Result; an error is shown in the
// view and the page goes on (FM-30, R-055).
//
// What it gives:
//   __planview.update(text)   the plan data (the reader's reader::plan output; GET /plan.json?s=<picked ids> is read at the
//                             first open and again when other sessions are picked)
//   __planview.show(path)     opens the view at path: [] the group, [session], [session, part], [session, part, step],
//                             'all' (everything at once from here), 'one', 'up'; sessions picked on the picture open the group
//   __planview.hide()
//   window.__tool.plan(path)  the same, and returns the state the checks read (CHECKS.md section 3.I)
(function () {
  'use strict';
  var NS = 'http://www.w3.org/2000/svg';
  var me = document.currentScript && document.currentScript.src ? document.currentScript.src : '';
  var dir = me ? me.slice(0, me.lastIndexOf('/')) : '/wasm';
  var mod = null, ready = null, hasData = false, dom = null, last = null, picked = null;

  function esc(s) { return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;'); }
  function tz() { return new Date().getTimezoneOffset(); }
  function count() { var G = window.__glue; if (G && G.calls) G.calls.now++; }

  // the module glue.js loaded (__glue.load: the wasm-bindgen pair picture.js and picture_bg.wasm in the same folder): the
  // same URL gives the same instance, already started
  function module() {
    if (!ready) ready = import(new URL(dir + '/picture.js', location.href).href).then(function (m) {
      if (typeof m.plan_open !== 'function') throw new Error('the Wasm module has no plan view (plan_open is missing)');
      mod = m; return m;
    });
    return ready;
  }

  // a session's data kept only for the sessions picked on the picture, with the links between them and the starts that leave
  function only(data, ids) {
    if (!ids || !ids.length) return data;
    var keep = {}, shorts = {};
    data.sessions.forEach(function (s) { if (ids.indexOf(s.id) >= 0 || ids.indexOf(s.short) >= 0) { keep[s.short] = 1; shorts[s.id] = s.short; } });
    if (!Object.keys(keep).length) return data;
    var st = data.structure || {}, out = Object.assign({}, data);
    out.sessions = data.sessions.filter(function (s) { return keep[s.short]; });
    out.structure = Object.assign({}, st, {
      links: (st.links || []).filter(function (l) { return keep[l.from] && keep[l.to]; }),
      leaving: (st.leaving || []).filter(function (l) { return keep[l.from]; }),
      twoParents: (st.twoParents || []).filter(function (k) { return keep[k]; }),
      nodes: out.sessions.length,
    });
    return out;
  }

  var raw = null, rawFor = null;
  function give(text) {
    raw = text;
    var t = text;
    if (picked) { try { t = JSON.stringify(only(JSON.parse(text), picked)); } catch (e) { t = text; } }
    count(); mod.plan_update(t); hasData = true;
  }

  function data() {
    if (hasData) return Promise.resolve();
    var q = picked && picked.length ? '?s=' + picked.map(encodeURIComponent).join(',') : '';
    return fetch('/plan.json' + q, { cache: 'no-store' }).then(function (r) {
      if (!r.ok) throw new Error('no plan data: GET /plan.json answered ' + r.status);
      return r.text();
    }).then(function (t) { rawFor = String(picked); give(t); });
  }

  function build() {
    if (dom) return dom;
    var root = document.createElement('div');
    root.id = 'planview';
    root.setAttribute('style', 'position:fixed;inset:0;z-index:50;background:#fff;display:none;flex-direction:column;font-family:"Segoe UI",system-ui,sans-serif;color:#18212d');
    root.innerHTML =
      '<div class="pv-bar" style="display:flex;align-items:center;gap:14px;padding:12px 24px;border-bottom:1px solid #e9ecf0;font-size:15px">' +
      '<button class="pv-up" style="font:inherit;font-size:13px;padding:5px 12px;border:1px solid #c3cad3;border-radius:6px;background:#fff;cursor:pointer">&#8593; Up one level</button>' +
      '<nav class="pv-crumbs" style="display:flex;gap:8px;align-items:center;flex:1;min-width:0"></nav>' +
      '<span class="pv-made" style="color:#5d6b7c;font-size:13px"></span>' +
      '<span style="display:inline-flex;border:1px solid #c3cad3;border-radius:6px;overflow:hidden">' +
      '<button class="pv-one" style="font:inherit;font-size:14px;padding:6px 14px;border:0;cursor:pointer">One level at a time</button>' +
      '<button class="pv-all" style="font:inherit;font-size:14px;padding:6px 14px;border:0;cursor:pointer">Everything at once</button></span>' +
      '<button class="pv-close" title="Back to the picture (Esc)" style="font:inherit;font-size:18px;padding:2px 10px;border:0;background:none;cursor:pointer">&#215;</button></div>' +
      '<div class="pv-err" style="display:none;color:#d42a1c;padding:6px 24px;font-size:14px"></div>' +
      '<div class="pv-stage" style="flex:1;overflow:auto">' +
      '<svg class="pv-svg" xmlns="' + NS + '" viewBox="0 0 1870 1050" style="display:block;width:100%;max-width:1870px;margin:0 auto;font-family:inherit">' +
      '<defs><marker id="pvah" viewBox="0 0 10 10" refX="8.5" refY="5" markerWidth="7" markerHeight="7" orient="auto"><path d="M0 0 L10 5 L0 10 z" fill="#3d4a5c"/></marker>' +
      '<marker id="pvahq" viewBox="0 0 10 10" refX="8.5" refY="5" markerWidth="7" markerHeight="7" orient="auto"><path d="M0 0 L10 5 L0 10 z" fill="#6f7d8f"/></marker></defs>' +
      '<g class="pv-lines"></g><g class="pv-nodes"></g><g class="pv-over"></g></svg></div>';
    document.body.appendChild(root);
    var q = function (c) { return root.querySelector('.' + c); };
    dom = { root: root, crumbs: q('pv-crumbs'), made: q('pv-made'), err: q('pv-err'), lines: q('pv-lines'), nodes: q('pv-nodes'), over: q('pv-over'), up: q('pv-up'), one: q('pv-one'), all: q('pv-all') };
    dom.up.addEventListener('click', function () { go('up'); });
    dom.one.addEventListener('click', function () { go('one'); });
    dom.all.addEventListener('click', function () { go('all'); });
    q('pv-close').addEventListener('click', hide);
    dom.crumbs.addEventListener('click', function (e) {
      var a = e.target.closest ? e.target.closest('[data-p]') : null;
      if (a) { e.preventDefault(); go(JSON.parse(a.getAttribute('data-p'))); }
    });
    q('pv-svg').addEventListener('click', function (e) {
      var g = e.target.closest ? e.target.closest('g[data-a]') : null;
      var a = g && g.getAttribute('data-a');
      if (a) go(JSON.parse(a));
    });
    document.addEventListener('keydown', function (e) {
      if (root.style.display === 'none') return;
      if (e.key === 'Escape') { e.stopPropagation(); hide(); }
      else if (e.key === 'Backspace') { e.preventDefault(); go('up'); }
    }, true);
    return dom;
  }

  function fail(e) {
    var d = build(); d.err.textContent = String(e && e.message ? e.message : e); d.err.style.display = 'block';
  }

  // one flat list: three lengths, then the nodes, lines and over buffers (glue/src/planview.rs)
  function paint(flat, st) {
    var d = build(), G = window.__glue, S = st.strings;
    var n1 = flat[0], n2 = flat[1], n3 = flat[2];
    var nodes = flat.subarray(3, 3 + n1), lines = flat.subarray(3 + n1, 3 + n1 + n2), over = flat.subarray(3 + n1 + n2, 3 + n1 + n2 + n3);
    var html = '';
    G.decode(nodes, S, true).forEach(function (n) {
      html += '<g class="pv-n ' + esc(n.kind) + '" data-k="' + esc(n.k) + '" transform="translate(' + n.x + ' ' + n.y + ')"' +
        (n.act ? ' data-a="' + esc(n.act) + '" style="cursor:pointer"' : '') + '>' + n.html + (n.tip ? '<title>' + esc(n.tip) + '</title>' : '') + '</g>';
    });
    d.nodes.innerHTML = html;
    d.lines.innerHTML = G.decode(lines, S, false);
    d.over.innerHTML = G.decode(over, S, false);
    var c = '';
    (st.crumbs || []).forEach(function (k, i, all) {
      var lastOne = i === all.length - 1;
      c += (i ? '<span style="color:#8a95a3">&#8250;</span>' : '') + (lastOne || st.whole
        ? '<b style="white-space:nowrap;overflow:hidden;text-overflow:ellipsis">' + esc(k.label) + '</b>'
        : '<a href="#" data-p="' + esc(JSON.stringify(k.path)) + '" style="color:#3d4a5c;white-space:nowrap">' + esc(k.label) + '</a>');
    });
    d.crumbs.innerHTML = c;
    d.up.disabled = st.up == null; d.up.style.opacity = st.up == null ? 0.45 : 1;
    var on = 'background:#3d4a5c;color:#fff', off = 'background:#fff;color:#3d4a5c';
    d.one.setAttribute('style', d.one.getAttribute('style').replace(/background:[^;]*;color:[^;]*/, '') + ';' + (st.whole ? off : on));
    d.all.setAttribute('style', d.all.getAttribute('style').replace(/background:[^;]*;color:[^;]*/, '') + ';' + (st.whole ? on : off));
    d.made.textContent = st.made ? 'transcripts read ' + new Date(st.made).toLocaleString('en-GB', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' }) : '';
    d.err.style.display = 'none';
  }

  // goes to a path and answers the state the checks read (without the string table)
  function go(path) {
    return module().then(data).then(function () {
      count(); var flat = mod.plan_open(JSON.stringify(path), tz());
      count(); var st = JSON.parse(mod.plan_state());
      build().root.style.display = 'flex';
      paint(flat, st);
      delete st.strings; last = st;
      return st;
    }).catch(function (e) { fail(e); throw e; });
  }

  function hide() { if (dom) dom.root.style.display = 'none'; }

  // the sessions picked on the picture open the group level of those sessions
  function show(path, sessions) {
    if (sessions && String(sessions) !== String(picked)) {
      picked = sessions.slice();
      // data read for other sessions is read again; data given by update() is cut to the picked ones
      if (rawFor != null) hasData = false; else if (raw && mod) give(raw);
    }
    return go(path == null ? [] : path);
  }

  // the sessions picked on the picture (the tool's view: a picked group, else the one session open), or none
  function fromPicture() {
    try {
      var v = (window.__tool && window.__tool.state ? window.__tool.state() : {}).view || {};
      if (v.group && v.group.length) return v.group.slice();
      if (v.open) return [v.open];
    } catch (e) { /* the picture has no state yet: every session of the data */ }
    return null;
  }
  // P on the picture opens the plan view of the sessions picked there, at the group level
  document.addEventListener('keydown', function (e) {
    if (e.ctrlKey || e.altKey || e.metaKey || (e.key !== 'p' && e.key !== 'P')) return;
    if (/^(INPUT|TEXTAREA)$/.test((e.target && e.target.tagName) || '')) return;
    if (dom && dom.root.style.display !== 'none') return;
    e.preventDefault(); show([], fromPicture()).catch(function () {});
  });

  window.__planview = {
    update: function (text) { return module().then(function () { rawFor = null; give(text); }); },
    show: show, hide: hide, go: go, fromPicture: fromPicture,
    state: function () { return last; },
  };
  window.__tool = window.__tool || {};
  window.__tool.plan = function (path) { return path === undefined && last ? Promise.resolve(last) : go(path === undefined ? [] : path); };
})();
