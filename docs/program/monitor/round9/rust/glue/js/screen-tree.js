// The screen One coordinator and its sessions (picture 02; ts-S9; R-090, R-095, R-096, R-098): its renderer, given to the
// frame with Screens.slot("tree", fn(el, out, entry)).
// What it says is the Rust screen's statements, in the order picture::screens::tree gives them: the coordinator's title,
// "6 sessions it started" (how many rows follow the coordinator's), seven statements a row (title, word, when it reported,
// plan, the words that started it, continued by, tokens), then the panel: how its word is known, why it stopped, the plan's
// head ("3 steps, 0 marked done") and its steps, when it last reported, its last report, when he last wrote to it, his last
// word, the tree's tokens and the cap. The rows come column by column: a row that continued the row before it follows it,
// and that row's "continued by" names it. The tree is laid out here (layout): the coordinator on top, a solid line from it
// to each session it started, a dashed "continued by" line from a session to the one that continued it, inside its
// column, so no line crosses a box. Each statement is drawn with its mark; what is not known is drawn as not known. A box
// opens that session's screen; "Open in the app" says why it cannot act.
(function (S, win) {
  'use strict';
  var STYLE = '<style>.tx{max-width:1800px;margin:0 auto;padding:14px 24px;display:grid;grid-template-columns:minmax(0,1fr) 450px;gap:40px}' +
    '.tx .crumb{grid-column:1/-1;margin:0;font-size:15px}.tx .crumb button{background:none;border:0;color:#1d4ed8;font:inherit;cursor:pointer;padding:0}' +
    '.tx .tw{overflow-x:auto;padding-bottom:8px}.tx .tc{position:relative;margin:0 auto}.tx svg.tl{position:absolute;left:0;top:0;overflow:visible}' +
    '.tx svg.tl path{fill:none;stroke:#9a9a94;stroke-width:1.5}.tx svg.tl path.dash{stroke-dasharray:4 4}.tx .lab{position:absolute;font-size:13px;color:#3a3f47;text-decoration:underline dotted}' +
    '.tx .tb{position:absolute;box-sizing:border-box;text-align:left;background:#fff;border:1px solid #dcd9d0;border-radius:8px;padding:16px 16px;font:inherit;color:inherit;cursor:pointer;overflow:hidden}' +
    '.tx .tb:focus-visible{outline:3px solid #1d4ed8;outline-offset:2px}.tx .tb.root{border:2px solid #3b5bdb;box-shadow:0 0 0 3px #fff,0 0 0 4px #3b5bdb}' +
    '.tx .tb.stop{background:#fdecec;border-color:#e8b4b4}.tx .tb.gone{background:#f6f5f1}.tx .tb b{display:block;font-size:15px;font-weight:600;line-height:1.35;margin:0 0 6px}' +
    '.tx .tb .ln{display:block;font-size:15px;margin:0 0 8px}.tx .tb .sm{display:block;font-size:13px;color:#3a3f47;margin:4px 0 8px}' +
    '.tx .tb .br{display:block;font-size:12px;color:#555;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}' +
    '.tx .seg{display:flex;gap:4px;height:5px}.tx .seg i{flex:1;border-radius:2px;background:#e4e2db}.tx .seg i.on{background:#3a3a3a}' +
    '.tx .bar{display:block;height:7px;border-radius:4px;background:#e4e2db;margin:6px 0 4px}.tx .bar i{display:block;height:100%;border-radius:4px;background:#3b5bdb}.tx .bar.hot i{background:#c2570c}' +
    '.tx .w-stop{color:#b42318;font-weight:600}.tx .w-new{color:#1d4ed8}.tx .g{display:inline-block;width:1.1em}' +
    '.tx aside{background:#fff;border:1px solid #e3e1da;border-radius:10px;padding:22px 26px;align-self:start}.tx aside h1{font-size:24px;margin:0 0 6px}' +
    '.tx aside .how{background:#f3f2ee;border-radius:6px;padding:12px 14px;margin:12px 0 18px;font-size:14px;line-height:1.5}' +
    '.tx aside h3{font-size:15px;margin:18px 0 8px}.tx aside ul{margin:0;padding:0;list-style:none}.tx aside li{margin:0 0 8px}' +
    '.tx aside blockquote{margin:0;line-height:1.55}.tx .app{background:#1b1b1b;color:#fff;border:0;border-radius:6px;padding:12px 18px;font-weight:600;cursor:pointer;margin-top:16px}' +
    '.tx .why{margin:10px 0 0;min-height:1.3em}@media (max-width:1000px){.tx{grid-template-columns:1fr}}</style>';
  // the layout of the tree, in px: a box's width, the gap between columns, the room for the line beside a column, the
  // gap between two boxes of a column, and between the coordinator and the line to its sessions
  var W0 = 330, GAP0 = 105, GUT = 24, LEFT = 40, VGAP = 56, BUS = 46, DROP = 36;
  // when the columns at that size do not fit the room the page gives the tree, they narrow to fit: the gap down to TIGHT, the
  // box down to NARROW (below that the tree is wider than its room and scrolls); the room is the page's width less the panel
  var TIGHT = 36, NARROW = 150, PANEL_W = 450, PAGE_MAX = 1800, PAD = 48, SIDE_GAP = 40, STACKS = 1000;
  var PANEL_FIXED = 6;   // when it last reported, its last report, when he last wrote, his last word, tokens, cap

  function esc(s) { return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;'); }
  function said(st, cls) {
    var m = S.markOf(st);
    return '<span class="st ' + m.cls + (cls ? ' ' + cls : '') + '" title="' + esc(m.title) + '">' + (m.cls === 'mk-nk' ? '<i class="q" aria-hidden="true">?</i> ' : '') + esc(st.says || st.text || '') + '</span>';
  }
  function known(st) { return !!st && st.how !== 'not known'; }
  // how many entries follow a head: its first word, when the head is a known count
  function count(head) {
    var m = known(head) && /^(\d+)\s/.exec(head.says || '');
    return m ? Number(m[1]) : 0;
  }
  // the statements by place; null when the screen was not read or does not add up (the frame then draws them plainly)
  function parts(out) {
    var l = out && out.statements;
    if (!l || l.length < 2) return null;
    var i = 0;
    function one() { var s = l[i]; i += 1; return s; }
    var p = { title: one(), shown: one(), rows: [] };
    var n = known(p.shown) ? count(p.shown) + 1 : 0;
    for (var k = 0; k < n; k++) {
      p.rows.push({ title: one(), word: one(), reported: one(), plan: one(), reason: one(), continued: one(), tokens: one() });
    }
    p.how = one(); p.why = one(); p.planHead = one(); p.steps = [];
    for (var s = count(p.planHead); s > 0; s--) p.steps.push(one());
    p.reportAt = one(); p.report = one(); p.wordAt = one(); p.lastWord = one(); p.tokens = one(); p.cap = one();
    // added after the panel (ts-W4): its last record and side note, then each row's last record and side chats
    if (i < l.length) {
      p.lastAt = one(); p.sideNote = one();
      p.rows.forEach(function (r) { r.last = one(); r.side = one(); });
    }
    return i === l.length && l.length >= 2 + 7 * n + 3 + PANEL_FIXED ? p : null;
  }
  // the session a row is of: its word is about it
  // the time beside a box's word: its report's for "reported" and "new report", else its last record's, when known
  function timeOf(row) {
    var w = row.word && row.word.says;
    return (w !== 'reported' && w !== 'new report' && known(row.last)) ? row.last : row.reported;
  }
  // a side-chat line is drawn where there is one, or where whether there is one is not known
  function sideLine(st) { return !!st && !(known(st) && /^No side chat/.test(st.says || '')); }
  function sessionOf(row) { var a = row && row.word && row.word.about; return (a && a.session) || ''; }
  // whether row b continued row a: a's "continued by" names b's title
  function continues(a, b) { return !!a && !!b && known(a.continued) && a.continued.says === 'Continued by ' + b.title.says; }

  // how tall a box is: its title wrapped at about 38 characters a line, and its fixed lines
  function height(row, w) {
    var lines = Math.max(1, Math.ceil(String(row.title.says || '').length / Math.max(14, Math.floor(((w || W0) - 34) / 7.8))));
    return 32 + lines * 21 + 30 + 13 + 26 + 15 + 26 + 22 + (sideLine(row.side) ? 26 : 0);
  }
  // the tree laid out: { w, h, boxes: [{ i, x, y, w, h, root }], lines: [{ kind: 'start'|'continued', d: [[x, y], ...] }],
  // labels: [{ x, y, text }] }. Columns from the rows' order; the coordinator centred over them.
  function layout(rows, avail) {
    var out = { w: 0, h: 0, boxes: [], lines: [], labels: [] };
    if (!rows.length) return out;
    var cols = [];
    for (var i = 1; i < rows.length; i++) {
      if (i > 1 && cols.length && continues(rows[i - 1], rows[i])) cols[cols.length - 1].push(i); else cols.push([i]);
    }
    var n = Math.max(1, cols.length), W = W0, GAP = GAP0;
    if (avail && n > 1 && n * W + (n - 1) * GAP + LEFT * 2 > avail) {
      GAP = TIGHT; W = Math.max(NARROW, Math.floor((avail - LEFT * 2 - (n - 1) * GAP) / n));
    }
    var pitch = W + GAP, span = cols.length ? cols.length * W + (cols.length - 1) * GAP : W;
    var rh = height(rows[0], W), rx = LEFT + Math.max(0, (span - W) / 2), bus = rh + BUS, top = bus + DROP;
    out.boxes.push({ i: 0, x: rx, y: 0, w: W, h: rh, root: true });
    var rc = rx + W / 2, bottom = rh;
    if (cols.length) out.lines.push({ kind: 'start', d: [[rc, rh], [rc, bus]] });
    var lo = rc, hi = rc;
    cols.forEach(function (col, c) {
      var x = LEFT + c * pitch, cx = x + W / 2, y = top, prev = null;
      col.forEach(function (ri, k) {
        var h = height(rows[ri], W);
        out.boxes.push({ i: ri, x: x, y: y, w: W, h: h, root: false });
        if (k === 0) { out.lines.push({ kind: 'start', d: [[cx, bus], [cx, y]] }); lo = Math.min(lo, cx); hi = Math.max(hi, cx); }
        else {
          // the coordinator started it too: a solid line down the room beside the column, into its side
          var gx = x - GUT, my = y + Math.min(h / 2, 40);
          out.lines.push({ kind: 'start', d: [[gx, bus], [gx, my], [x, my]] }); lo = Math.min(lo, gx); hi = Math.max(hi, gx);
          out.lines.push({ kind: 'continued', d: [[cx, prev.y + prev.h], [cx, y]] });
          out.labels.push({ x: cx + 12, y: prev.y + prev.h + VGAP / 2 - 9, text: 'continued by' });
        }
        prev = { y: y, h: h }; y += h + VGAP; bottom = Math.max(bottom, prev.y + prev.h);
      });
    });
    if (cols.length && hi > lo) out.lines.push({ kind: 'start', d: [[lo, bus], [hi, bus]] });
    out.w = LEFT * 2 + Math.max(span, W); out.h = bottom + 8;
    return out;
  }
  // whether a line of the layout runs through a box: each of its straight pieces against each box's inside
  function crossings(lay) {
    var hits = [];
    lay.lines.forEach(function (ln, li) {
      for (var k = 1; k < ln.d.length; k++) {
        var a = ln.d[k - 1], b = ln.d[k], x0 = Math.min(a[0], b[0]), x1 = Math.max(a[0], b[0]), y0 = Math.min(a[1], b[1]), y1 = Math.max(a[1], b[1]);
        lay.boxes.forEach(function (bx) {
          if (x1 > bx.x + 1 && x0 < bx.x + bx.w - 1 && y1 > bx.y + 1 && y0 < bx.y + bx.h - 1) hits.push({ line: li, box: bx.i });
        });
      }
    });
    return hits;
  }

  var GLYPH = { 'stopped, no report': ['!', 'w-stop'], 'reported': ['✓', ''], 'new report': ['●', 'w-new'], 'working': ['●', ''], 'asks you': ['?', 'w-stop'], 'finished': ['✓', ''] };
  // the plan's bar from "a of b steps marked done": b steps, a of them dark
  function planBar(st) {
    var m = known(st) && /^(\d+) of (\d+) steps/.exec(st.says || '');
    if (!m) return '';
    var a = Number(m[1]), b = Number(m[2]);
    if (b <= 0) return '';
    if (b > 16) return '<span class="bar" role="img" aria-label="' + a + ' of ' + b + ' steps"><i style="width:' + Math.round(100 * a / b) + '%;background:#3a3a3a"></i></span>';
    var s = ''; for (var k = 0; k < b; k++) s += '<i' + (k < a ? ' class="on"' : '') + '></i>';
    return '<span class="seg" role="img" aria-label="' + a + ' of ' + b + ' steps">' + s + '</span>';
  }
  // the tokens' bar from "x of y M ...": only where a cap is stated
  function tokenBar(st) {
    var m = known(st) && /^([\d.]+) of ([\d.]+) M/.exec(st.says || '');
    if (!m || !(Number(m[2]) > 0)) return '';
    var f = Math.min(1, Number(m[1]) / Number(m[2]));
    return '<span class="bar' + (f >= 0.8 ? ' hot' : '') + '" role="img" aria-label="' + Math.floor(f * 100) + ' % of its cap"><i style="width:' + (f * 100).toFixed(1) + '%"></i></span>';
  }
  function box(row, b) {
    var w = row.word.says, g = known(row.word) ? GLYPH[w] : null;
    var cls = 'tb' + (b.root ? ' root' : '') + (w === 'stopped, no report' ? ' stop' : '');
    return '<button type="button" class="' + cls + '" data-tsession="' + esc(sessionOf(row)) + '" style="left:' + b.x + 'px;top:' + b.y + 'px;width:' + b.w + 'px;height:' + b.h + 'px">' +
      '<b>' + said(row.title) + '</b><span class="ln">' + (g ? '<span class="g ' + g[1] + '" aria-hidden="true">' + g[0] + '</span>' : '') + said(row.word, g ? g[1] : '') + ' &middot; ' + said(timeOf(row)) + '</span>' +
      (sideLine(row.side) ? '<span class="sm side">' + said(row.side) + '</span>' : '') +
      planBar(row.plan) + '<span class="sm">' + said(row.plan) + '</span>' + tokenBar(row.tokens) + '<span class="sm">' + said(row.tokens) + '</span>' +
      '<span class="br" title="' + esc(row.reason.says || '') + '">' + (b.root ? 'Your first message: ' : 'Its brief: ') + said(row.reason) + '</span>' +
      '<span class="br">' + said(row.continued) + '</span></button>';
  }
  // the room the page gives the tree at a window width: beside the panel, or the whole width where the page stacks
  function roomFor(width) {
    if (!(width > 0)) return 0;
    var inner = Math.min(width, PAGE_MAX) - PAD;
    return width <= STACKS ? inner : inner - PANEL_W - SIDE_GAP;
  }
  function treeHtml(p) {
    var lay = layout(p.rows, roomFor(win && win.innerWidth));
    var svg = '<svg class="tl" width="' + lay.w + '" height="' + lay.h + '" aria-hidden="true">' + lay.lines.map(function (ln) {
      return '<path class="' + (ln.kind === 'continued' ? 'dash' : 'solid') + '" d="M' + ln.d.map(function (q) { return q[0] + ' ' + q[1]; }).join(' L') + '"/>';
    }).join('') + '</svg>';
    var labs = lay.labels.map(function (l) { return '<span class="lab" style="left:' + l.x + 'px;top:' + l.y + 'px" aria-hidden="true">' + esc(l.text) + '</span>'; }).join('');
    var boxes = lay.boxes.map(function (b) { return box(p.rows[b.i], b); }).join('');
    return '<div class="tw"><div class="tc" role="group" aria-label="The coordinator and the sessions it started" style="width:' + lay.w + 'px;height:' + lay.h + 'px">' + svg + labs + boxes + '</div></div>';
  }
  function html(out) {
    var p = parts(out);
    if (!p) return null;
    var root = p.rows[0];
    var h = STYLE + '<div class="tx"><p class="crumb"><button type="button" data-tnow>&lsaquo; Now</button> / ' + said(p.title) + ' &middot; ' + said(p.shown) + '</p>';
    h += p.rows.length ? treeHtml(p) : '<div class="tw"><p>' + said(p.shown) + '</p></div>';
    h += '<aside><h1>' + said(p.title) + '</h1>' + (root ? '<p>' + said(root.word, root.word.says === 'stopped, no report' ? 'w-stop' : '') + ' &middot; ' + said(timeOf({ word: root.word, last: p.lastAt, reported: root.reported })) + '</p>' : '') +
      '<div class="how"><b>How this is known.</b> ' + said(p.how) + ' ' + said(p.why) + '</div>' +
      '<h3>Plan &middot; ' + said(p.planHead) + '</h3>' + (p.steps.length ? '<ul>' + p.steps.map(function (s) { return '<li>' + said(s) + '</li>'; }).join('') + '</ul>' : '') +
      '<h3>Its last report &middot; ' + said(p.reportAt) + '</h3><blockquote>' + said(p.report) + '</blockquote>' +
      '<h3>Your last word to it &middot; ' + said(p.wordAt) + '</h3><p>' + said(p.lastWord) + '</p>' +
      '<h3>Tokens, this session and every session under it</h3>' + tokenBar(p.tokens) + '<p>' + said(p.tokens) + '</p><p>Cap in its records: ' + said(p.cap) + '</p>' + (sideLine(p.sideNote) ? '<p class="sm side">' + said(p.sideNote) + '</p>' : '') +
      '<button type="button" class="app" data-tapp>Open in the app</button><p class="why" data-twhy role="status" aria-live="polite"></p></aside></div>';
    return h;
  }

  function send(el, detail) {
    var doc = el.ownerDocument || (win && win.document), C = win && win.CustomEvent;
    if (doc && C) doc.dispatchEvent(new C('screens:open', { detail: detail }));
  }
  // one listener on the mount, whatever it draws later
  function onClick(el, sendTo) {
    return function (e) {
      var b = e.target && e.target.closest ? e.target.closest('[data-tsession],[data-tnow],[data-tapp]') : null;
      if (!b) return;
      if (b.hasAttribute('data-tapp')) {
        var why = el.querySelector('[data-twhy]');
        if (why) why.innerHTML = esc('Opening a session in the app is not connected: nothing in the page or the app’s records can open it there.');
      } else if (b.hasAttribute('data-tnow')) sendTo({ screen: 'now', args: {} });
      else {
        var id = b.getAttribute('data-tsession');
        if (id) sendTo({ screen: 'session', args: { session: id } });
      }
    };
  }
  function render(el, out, entry) {
    var h = html(out);
    el.innerHTML = h === null ? S.plainHtml('tree', out) : h;
    if (!el.__treeWired) { el.__treeWired = true; el.addEventListener('click', onClick(el, function (d) { send(el, d); })); }
    void entry;
  }

  var api = { html: html, parts: parts, timeOf: timeOf, sideLine: sideLine, count: count, layout: layout, crossings: crossings, continues: continues, sessionOf: sessionOf, onClick: onClick, render: render };
  if (win) win.ScreenTree = api;
  if (S) S.slot('tree', function (el, out, entry) { render(el, out, entry); });
})(typeof window !== 'undefined' ? window.Screens : globalThis.Screens, typeof window !== 'undefined' ? window : globalThis);
