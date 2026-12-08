// The screen Tokens (picture 07; ts-S12; R-098, R-103): its renderer, given to the frame with
// Screens.slot("tokens", fn(el, out, entry)).
// What it says is the Rust screen's statements, in the order picture::screens::tokens gives them: the headline, the total
// of 24 hours, the plan's meter (its head, "N windows", each window as label, percent and reset, a note), then each top
// session with its tokens, cap and "N sessions it started", followed by those sessions (title, tokens, cap). A bar is drawn
// only where the statements give the numbers for it: tokens against a cap quoted from a record, a percent of the meter.
// What is not known is drawn as not known, with no bar. A top session with a cap is open; one without is behind a button.
(function (S, win) {
  'use strict';
  var STYLE = '<style>.tx{max-width:1400px;margin:0 auto;padding:18px 48px 40px}.tx h1{font-size:32px;margin:0 0 6px}' +
    '.tx .lead{margin:0 0 26px;color:#3a3f47}.tx h2{font-size:18px;margin:30px 0 6px}.tx .row{display:grid;grid-template-columns:450px minmax(0,1fr) 190px;gap:24px;align-items:center;margin:0 0 14px}' +
    '.tx .row.top{font-size:17px}.tx .bar{height:8px;border-radius:4px;background:#e4e2db}.tx .bar i{display:block;height:100%;border-radius:4px;background:#3b5bdb}' +
    '.tx .bar.full i{background:#c2570c}.tx .num{text-align:right}.tx .note{margin:0 0 14px;color:#3a3f47}' +
    '.tx .more{display:block;width:60%;text-align:left;background:#fff;border:1px solid #e3e1da;border-radius:8px;padding:14px 16px;font:inherit;cursor:pointer;margin:0 0 14px}' +
    '.tx .kids[hidden]{display:none}</style>';

  function esc(s) { return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;'); }
  function said(st) {
    var m = S.markOf(st);
    return '<span class="st ' + m.cls + '" title="' + esc(m.title) + '">' + (m.cls === 'mk-nk' ? '<i class="q" aria-hidden="true">?</i> ' : '') + esc(st.says || st.text || '') + '</span>';
  }
  function known(st) { return st && st.how !== 'not known'; }
  // the number a statement starts with, when it is known: "5 sessions it started" gives 5; "It started no session" gives 0
  function lead(st) {
    var m = known(st) && /^(\d+)\s/.exec(st.says || '');
    return m ? Number(m[1]) : 0;
  }
  // tokens in the screen's words ("98.1 M", "24 k") as a number
  function tokensOf(text) {
    var m = /^([\d.]+) ([Mk])\b/.exec(text || '');
    return m ? Number(m[1]) * (m[2] === 'M' ? 1e6 : 1e3) : null;
  }
  // the cap a statement quotes: { tokens, size ("110 M"), quote } or null; the cap is a number only where a record states it
  function capOf(st) {
    if (!known(st)) return null;
    var m = /^(?:\d+ % of its |Cap )([\d.]+) ([Mk])(?: cap)?,\s*“(.*)”$/.exec(st.says || '');
    return m ? { tokens: Number(m[1]) * (m[2] === 'M' ? 1e6 : 1e3), size: m[1] + ' ' + m[2], quote: m[3] } : null;
  }
  // a tree's or session's tokens as a bar and its words: only with known tokens and a known cap
  function line(title, used, cap, cls) {
    var u = known(used) ? tokensOf(used.says) : null, c = capOf(cap), bar = '', num;
    if (u !== null && c && c.tokens > 0) {
      var pct = Math.min(100, Math.round(u / c.tokens * 100));
      bar = '<div class="bar' + (pct >= 85 ? ' full' : '') + '" role="img" aria-label="' + pct + ' % of its cap"><i style="width:' + pct + '%"></i></div>';
      num = '<b>' + esc(used.says.replace(/ [Mk]$/, '')) + '</b> of ' + esc(c.size);
    } else {
      num = said(used);
    }
    return '<div class="row' + (cls ? ' ' + cls : '') + '"><span>' + said(title) + '</span>' + (bar || '<span>' + said(cap) + '</span>') + '<span class="num">' + num + '</span></div>';
  }
  // the statements by place; null when the screen was not read or does not add up (the frame then draws them plainly)
  function parts(out) {
    var l = out && out.statements;
    if (!l || l.length < 5) return null;
    var p = { headline: l[0], total: l[1], meter: l[2], windowsHead: l[3], windows: [], note: null, trees: [] }, i = 4;
    var n = lead(p.windowsHead);
    if (i + 3 * n + 1 > l.length) return null;
    for (var k = 0; k < n; k++) { p.windows.push({ label: l[i], percent: l[i + 1], resets: l[i + 2] }); i += 3; }
    p.note = l[i]; i += 1;
    while (i < l.length) {
      if (i + 4 > l.length) return null;
      var t = { title: l[i], used: l[i + 1], cap: l[i + 2], started: l[i + 3], kids: [] };
      i += 4;
      var c = lead(t.started);
      if (i + 3 * c > l.length) return null;
      for (var j = 0; j < c; j++) { t.kids.push({ title: l[i], used: l[i + 1], cap: l[i + 2] }); i += 3; }
      p.trees.push(t);
    }
    return p;
  }
  function meterHtml(p) {
    var h = '<h2>' + said(p.meter) + '</h2>';
    if (!p.windows.length) h += '<p class="note">' + said(p.windowsHead) + '</p>';
    p.windows.forEach(function (w) {
      var m = known(w.percent) && /^(\d+) %/.exec(w.percent.says || '');
      var bar = m ? '<div class="bar" role="img" aria-label="' + m[1] + ' % used"><i style="width:' + Math.min(100, Number(m[1])) + '%"></i></div>' : '<span></span>';
      h += '<div class="row"><span>' + said(w.label) + '</span>' + bar + '<span class="num">' + (m ? '<b>' + m[1] + ' %</b> · ' : said(w.percent) + ' ') + said(w.resets) + '</span></div>';
    });
    return h + '<p class="note">' + said(p.note) + '</p>';
  }
  function treeHtml(t, n) {
    var capped = !!capOf(t.cap), open = capped;
    var h = line(t.title, t.used, t.cap, 'top');
    if (capped) h += '<p class="note">' + said(t.cap) + '</p>';
    if (!t.kids.length) return h + '<p class="note">' + said(t.started) + '</p>';
    var kids = t.kids.map(function (k) { return line(k.title, k.used, k.cap, ''); }).join('');
    if (open) return h + '<p class="note">' + said(t.started) + '</p><div class="kids" data-kids="' + n + '">' + kids + '</div>';
    return h + '<button type="button" class="more" data-more="' + n + '" aria-expanded="false">' + said(t.started) + ' ›</button><div class="kids" data-kids="' + n + '" hidden>' + kids + '</div>';
  }
  function html(out) {
    var p = parts(out);
    if (!p) return null;
    return STYLE + '<div class="tx"><h1>' + said(p.headline) + '</h1><p class="lead">' + said(p.total) + '</p>' +
      p.trees.map(treeHtml).join('') + meterHtml(p) + '</div>';
  }

  function render(el, out, entry) {
    var h = html(out);
    if (h === null) { el.innerHTML = S.plainHtml('tokens', out); return; }
    el.innerHTML = h;
    if (el.__tokensBound) return;
    el.__tokensBound = true;
    el.addEventListener('click', function (e) {
      var b = e.target && e.target.closest ? e.target.closest('[data-more]') : null;
      if (!b) return;
      var kids = el.querySelector('[data-kids="' + b.getAttribute('data-more') + '"]');
      var open = b.getAttribute('aria-expanded') !== 'true';
      b.setAttribute('aria-expanded', open ? 'true' : 'false');
      if (kids) { if (open) kids.removeAttribute('hidden'); else kids.setAttribute('hidden', ''); }
    });
    void entry;
  }

  var api = { html: html, parts: parts, lead: lead, tokensOf: tokensOf, capOf: capOf, render: render };
  if (win) win.ScreenTokens = api;
  if (S) S.slot('tokens', function (el, out, entry) { render(el, out, entry); });
})(typeof window !== 'undefined' ? window.Screens : globalThis.Screens, typeof window !== 'undefined' ? window : globalThis);
