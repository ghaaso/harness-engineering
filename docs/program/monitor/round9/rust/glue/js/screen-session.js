// The screen One session (picture 05; ts-S10; R-095, R-096, R-102): its renderer, given to the frame with
// Screens.slot("session", fn(el, out, entry)).
// What it says is the Rust screen's statements, in the order picture::screens::session gives them. Each list comes after
// a head whose first word is the count of the entries that follow it ("3 earlier reports"); a head that is not a count
// ("None found", "... not known") has none. Each statement is drawn with its mark; what is not known is drawn as not
// known. "Open in the app" says why it cannot act: nothing opens a session there.
(function (S, win) {
  'use strict';
  var STYLE = '<style>.sx{max-width:1360px;margin:0 auto;padding:18px 24px;display:grid;grid-template-columns:minmax(0,1fr) 360px;gap:32px}' +
    '.sx h1{font-size:32px;margin:0 0 4px}.sx .line{margin:0 0 20px;color:#3a3f47}.sx h3{font-size:15px;margin:22px 0 8px}' +
    '.sx blockquote{margin:0 0 8px;line-height:1.5}.sx .more{background:none;border:0;color:#1d4ed8;font:inherit;cursor:pointer;padding:0}' +
    '.sx .earlier{margin:6px 0 0;padding:0;list-style:none}.sx .earlier li{margin:0 0 8px;line-height:1.5}' +
    '.sx dl{margin:0;display:grid;grid-template-columns:170px 1fr;gap:0}.sx dt,.sx dd{margin:0;padding:10px 0;border-top:1px solid #e3e1da}' +
    '.sx dt{font-weight:600}.sx dd ul{margin:0;padding:0;list-style:none}.sx table{border-collapse:collapse;width:100%}' +
    '.sx th{font-weight:400;color:#555;text-align:left;padding:6px 0;border-bottom:1px solid #d8d6ce}.sx td{padding:10px 0;border-bottom:1px solid #ece9e1}' +
    '.sx .refused{margin:0;padding:0;list-style:none}.sx .refused li{margin:0 0 8px}' +
    '.sx aside{background:#fff;border:1px solid #e3e1da;border-radius:10px;padding:20px 22px;align-self:start}' +
    '.sx .bar{height:7px;border-radius:4px;background:#e4e2db;margin:8px 0}.sx .bar i{display:block;height:100%;border-radius:4px;background:#3b5bdb}' +
    '.sx .plan{margin:8px 0;padding:0;list-style:none}.sx .plan li{display:flex;gap:10px;margin:0 0 9px}' +
    '.sx .app{background:#1b1b1b;color:#fff;border:0;border-radius:6px;padding:12px 18px;font-weight:600;cursor:pointer;margin-top:12px}' +
    '.sx .why{margin:10px 0 0;min-height:1.3em}</style>';
  var MIN = 18;   // the statements that are always there: the fixed ones of the screen

  function esc(s) { return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;'); }
  function said(st, text) {
    var m = S.markOf(st);
    return '<span class="st ' + m.cls + '" title="' + esc(m.title) + '">' + (m.cls === 'mk-nk' ? '<i class="q" aria-hidden="true">?</i> ' : '') + esc(text === undefined ? (st.says || st.text || '') : text) + '</span>';
  }
  // how many entries follow a head: its first word, when the head is a known count
  function count(head) {
    var m = head && head.how !== 'not known' && /^(\d+)\s/.exec(head.says || '');
    return m ? Number(m[1]) : 0;
  }
  // the statements by place; null when the screen was not read or does not add up (the frame then draws them plainly)
  function parts(out) {
    var l = out && out.statements;
    if (!l || l.length < MIN) return null;
    var i = 0;
    function one() { var s = l[i]; i += 1; return s; }
    function many(n, per) { var a = []; for (var k = 0; k < n; k++) { a.push(l.slice(i, i + per)); i += per; } return a; }
    var p = { header: one(), word: one(), started: one(), kind: one(), reported: one(), report: one() };
    p.earlierHead = one(); p.earlier = many(count(p.earlierHead), 1).map(function (x) { return x[0]; });
    p.filesHead = one(); p.files = many(count(p.filesHead), 1).map(function (x) { return x[0]; });
    p.untracked = one();
    p.commitsHead = one(); p.commits = many(count(p.commitsHead), 1).map(function (x) { return x[0]; });
    p.checksHead = one(); p.checks = many(count(p.checksHead), 1).map(function (x) { return x[0]; });
    p.tokens = one(); p.split = one(); p.cap = one();
    p.helpersHead = one(); p.helpers = many(count(p.helpersHead), 4);
    p.refusalsHead = one(); p.refusals = many(count(p.refusalsHead), 1).map(function (x) { return x[0]; });
    p.planHead = one(); p.plan = many(count(p.planHead), 2);
    p.planNote = one();
    return i === l.length && p.planNote ? p : null;
  }
  function list(cls, items) { return '<ul' + (cls ? ' class="' + cls + '"' : '') + '>' + items.map(function (s) { return '<li>' + said(s) + '</li>'; }).join('') + '</ul>'; }
  // the bar of the cap: only where the cap statement says how much of it is used
  function bar(cap) {
    var m = cap && cap.how !== 'not known' && /^(\d+) %/.exec(cap.says || '');
    return m ? '<div class="bar" role="img" aria-label="' + esc(m[1]) + ' % of its cap"><i style="width:' + Math.min(100, Number(m[1])) + '%"></i></div>' : '';
  }
  var GLYPH = { 'done': '\u25cf', 'in progress': '\u25d0', 'not started': '\u25cb' };

  function html(out) {
    var p = parts(out);
    if (!p) return null;
    var h = STYLE + '<div class="sx"><div><h1>' + said(p.header) + '</h1><p class="line">' + [said(p.word), said(p.reported), said(p.started), said(p.kind)].join(' &middot; ') + '</p>' +
      '<h3>What it says it did &middot; its last report</h3><blockquote>' + said(p.report) + '</blockquote>';
    if (p.earlier.length) h += '<button type="button" class="more" data-earlier aria-expanded="false">' + esc(p.earlierHead.says) + ' &rsaquo;</button><ul class="earlier" data-earlier-list hidden>' + p.earlier.map(function (s) { return '<li>' + said(s) + '</li>'; }).join('') + '</ul>';
    else h += '<p>' + said(p.earlierHead) + '</p>';
    h += '<h3>What it left</h3><dl><dt>Files it wrote</dt><dd>' + (p.files.length ? '<p>' + said(p.filesHead) + '</p>' + list('', p.files) : said(p.filesHead)) +
      '<p>' + said(p.untracked) + '</p></dd><dt>Commit</dt><dd>' + (p.commits.length ? said(p.commitsHead) + list('', p.commits) : said(p.commitsHead)) +
      '</dd><dt>Checks</dt><dd>' + (p.checks.length ? said(p.checksHead) + list('', p.checks) : said(p.checksHead)) + '</dd></dl>';
    h += '<h3>Helpers &middot; ' + said(p.helpersHead) + '</h3>';
    if (p.helpers.length) h += '<table><thead><tr><th>What it was started for</th><th>Model</th><th>Ran</th><th>Tokens</th></tr></thead><tbody>' +
      p.helpers.map(function (r) { return '<tr>' + r.map(function (c) { return '<td>' + said(c) + '</td>'; }).join('') + '</tr>'; }).join('') + '</tbody></table>';
    h += '<h3>Refused calls &middot; ' + said(p.refusalsHead) + '</h3>' + (p.refusals.length ? list('refused', p.refusals) : '');
    h += '</div><aside><b>Tokens</b>' + bar(p.cap) + '<p>' + said(p.tokens) + ' &middot; ' + said(p.cap) + '</p><p>' + said(p.split) + '</p>' +
      '<h3>Plan as it left it &middot; ' + said(p.planHead) + '</h3>' +
      (p.plan.length ? '<ul class="plan">' + p.plan.map(function (r) { return '<li><span aria-hidden="true">' + (GLYPH[r[0].says] || '?') + '</span><span>' + said(r[0]) + ' ' + said(r[1]) + '</span></li>'; }).join('') + '</ul>' : '') +
      '<p>' + said(p.planNote) + '</p><button type="button" class="app" data-app>Open in the app</button><p class="why" data-why role="status" aria-live="polite"></p></aside></div>';
    return h;
  }

  function render(el, out, entry) {
    var h = html(out);
    if (h === null) { el.innerHTML = S.plainHtml('session', out); return; }
    el.innerHTML = h;
    var why = el.querySelector('[data-why]'), list = el.querySelector('[data-earlier-list]');
    el.addEventListener('click', function (e) {
      var b = e.target && e.target.closest ? e.target.closest('[data-earlier],[data-app]') : null;
      if (!b) return;
      if (b.hasAttribute('data-app')) {
        if (why) why.innerHTML = esc('Opening a session in the app is not connected: nothing in the page or the app’s records can open it there.');
      } else if (list) {
        var open = list.hasAttribute('hidden');
        if (open) list.removeAttribute('hidden'); else list.setAttribute('hidden', '');
        b.setAttribute('aria-expanded', open ? 'true' : 'false');
      }
    });
    void entry;
  }

  var api = { html: html, parts: parts, count: count, render: render };
  if (win) win.ScreenSession = api;
  if (S) S.slot('session', function (el, out, entry) { render(el, out, entry); });
})(typeof window !== 'undefined' ? window.Screens : globalThis.Screens, typeof window !== 'undefined' ? window : globalThis);
