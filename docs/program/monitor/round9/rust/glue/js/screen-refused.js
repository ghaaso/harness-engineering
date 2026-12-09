// The screen Refused calls (picture 06; ts-S12; R-097, R-103): its renderer, given to the frame with
// Screens.slot("refused", fn(el, out, entry)).
// What it says is the Rust screen's statements, in the order picture::screens::refused gives them: the headline, the line
// on what is stuck, then each group of refusals by one hook: the hook (its name as the record gives it), how many times,
// how many sessions, when, how they ended, the hook's own words, when it runs and where it is set up (the line under its
// title, ts-W4), then each refusal with its time, session, own words and
// what the session did next (the count of "times" says how many rows follow). Each statement is drawn with its mark;
// what is not known is drawn as not known. The first group is open; a click on a group's head opens or shuts it.
(function (S, win) {
  'use strict';
  var STYLE = '<style>.rx{max-width:1500px;margin:0 auto;padding:18px 48px 40px}.rx h1{font-size:32px;margin:0 0 6px}' +
    '.rx .lead{margin:0 0 22px;color:#3a3f47}.rx .lead span{margin-right:8px}' +
    '.rx .grp{background:#fff;border:1px solid #e3e1da;border-radius:12px;margin:0 0 12px}' +
    '.rx .gh{display:grid;grid-template-columns:minmax(0,1fr) 120px 200px 260px 24px;gap:16px;align-items:center;width:100%;padding:16px 24px;background:none;border:0;font:inherit;text-align:left;cursor:pointer}' +
    '.rx .gh b{font-size:17px}.rx .gh .runs{display:block;font-size:13px;color:#555;margin-top:2px}.rx .gh .chev{justify-self:end;color:#555}' +
    '.rx .body{padding:0 24px 18px}.rx pre{margin:0 0 16px;padding:14px 16px;background:#f3f1ea;border-radius:8px;white-space:pre-wrap;font:13px/1.5 ui-monospace,Consolas,monospace}' +
    '.rx table{border-collapse:collapse;width:100%}.rx th{font-weight:400;color:#555;text-align:left;padding:6px 8px 6px 0;border-bottom:1px solid #d8d6ce}' +
    '.rx td{padding:10px 8px 10px 0;border-bottom:1px solid #ece9e1;vertical-align:top}.rx td .own{display:block;margin-top:4px;font:12px/1.4 ui-monospace,Consolas,monospace;color:#555}.rx,.rx *{overflow-wrap:anywhere}</style>';

  // a group's head: the hook, times, sessions, when, how they ended, its words, when it runs and where it is set up
  var HEAD = 7;
  function esc(s) { return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;'); }
  function said(st) {
    var m = S.markOf(st);
    return '<span class="st ' + m.cls + '" title="' + esc(m.title) + '">' + (m.cls === 'mk-nk' ? '<i class="q" aria-hidden="true">?</i> ' : '') + esc(st.says || st.text || '') + '</span>';
  }
  // how many rows a group holds: the first number of its "times" statement, when that is known
  function count(st) {
    var m = st && st.how !== 'not known' && /^(\d+)\s/.exec(st.says || '');
    return m ? Number(m[1]) : 0;
  }
  // the statements by place; null when the screen was not read or does not add up (the frame then draws them plainly)
  function parts(out) {
    var l = out && out.statements;
    if (!l || l.length < 2) return null;
    var i = 2, groups = [];
    while (i < l.length) {
      if (i + HEAD > l.length) return null;
      var g = { reason: l[i], count: l[i + 1], sessions: l[i + 2], span: l[i + 3], outcome: l[i + 4], words: l[i + 5], runs: l[i + 6], rows: [] };
      i += HEAD;
      var n = count(g.count);
      if (!n || i + 4 * n > l.length) return null;
      for (var k = 0; k < n; k++) { g.rows.push({ when: l[i], session: l[i + 1], words: l[i + 2], next: l[i + 3] }); i += 4; }
      groups.push(g);
    }
    return { headline: l[0], stuck: l[1], groups: groups };
  }
  function known(st) { return st && st.how !== 'not known'; }
  function groupHtml(g, open, n) {
    var passed = known(g.outcome) && /^all passed/.test(g.outcome.says || '');
    return '<section class="grp" data-group="' + n + '"><button type="button" class="gh" data-toggle aria-expanded="' + open + '">' +
      '<span><b>' + said(g.reason) + '</b><small class="runs">' + said(g.runs) + '</small></span><span>' + said(g.count) + '</span><span>' + said(g.sessions) + '<br>' + said(g.span) + '</span>' +
      '<span>' + (passed ? '<span aria-hidden="true">✓</span> ' : '') + said(g.outcome) + '</span>' +
      '<span class="chev" aria-hidden="true">' + (open ? '⌄' : '›') + '</span></button>' +
      '<div class="body"' + (open ? '' : ' hidden') + '><pre>' + said(g.words) + '</pre>' +
      '<table><thead><tr><th>When</th><th>Session</th><th>What the session did next</th></tr></thead><tbody>' +
      g.rows.map(function (r) {
        // a refusal's own words are shown only where they differ from the group's, or are not known
        var own = (known(r.words) ? r.words.says !== g.words.says : known(g.words)) ? '<span class="own">' + said(r.words) + '</span>' : '';
        return '<tr><td>' + said(r.when) + '</td><td>' + said(r.session) + own + '</td><td>' + said(r.next) + '</td></tr>';
      }).join('') + '</tbody></table></div></section>';
  }
  function html(out) {
    var p = parts(out);
    if (!p) return null;
    return STYLE + '<div class="rx"><h1>Refused calls</h1><p class="lead"><span>' + said(p.headline) + '</span><span>' + said(p.stuck) + '</span></p>' +
      p.groups.map(function (g, i) { return groupHtml(g, i === 0, i); }).join('') + '</div>';
  }

  function render(el, out, entry) {
    var h = html(out);
    if (h === null) { el.innerHTML = S.plainHtml('refused', out); return; }
    el.innerHTML = h;
    if (el.__refusedBound) return;
    el.__refusedBound = true;
    el.addEventListener('click', function (e) {
      var b = e.target && e.target.closest ? e.target.closest('[data-toggle]') : null;
      if (!b) return;
      var body = b.nextElementSibling;
      var open = b.getAttribute('aria-expanded') !== 'true';
      b.setAttribute('aria-expanded', open ? 'true' : 'false');
      if (body) { if (open) body.removeAttribute('hidden'); else body.setAttribute('hidden', ''); }
    });
    void entry;
  }

  var api = { html: html, parts: parts, count: count, render: render };
  if (win) win.ScreenRefused = api;
  if (S) S.slot('refused', function (el, out, entry) { render(el, out, entry); });
})(typeof window !== 'undefined' ? window.Screens : globalThis.Screens, typeof window !== 'undefined' ? window : globalThis);
