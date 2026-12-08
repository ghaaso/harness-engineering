// The screen While you were away (picture 04; ts-S11; R-096): its renderer, given to the frame with
// Screens.slot("away", fn(el, out, entry)).
// What it says is the Rust screen's statements, in the order picture::screens::away gives them: the stretch; for each tree
// its title, its state and a count whose first word is the number of entries, then each entry as four statements (when,
// word, title, text); then the refusals of the stretch. Each statement is drawn with its mark; a report is quoted as it
// was written. A report stays new until he presses Mark all as seen (picture 04): the mark is posted to /seen and the
// screen then says what the server answered; no entry is hidden before that.
(function (S, win) {
  'use strict';
  var STYLE = '<style>.ax{max-width:1360px;margin:0 auto;padding:18px 24px}.ax .top{display:flex;justify-content:space-between;align-items:flex-start;gap:20px}' +
    '.ax h1{font-size:32px;margin:0 0 6px}.ax .sub{margin:0 0 22px;color:#3a3f47}.ax .all{border:1px solid #888;background:#fff;border-radius:6px;padding:8px 16px;font:inherit;cursor:pointer}' +
    '.ax h2{font-size:19px;margin:26px 0 6px;display:flex;align-items:center;gap:10px}.ax h2 .state{font-size:14px;font-weight:400;color:#3a3f47}' +
    '.ax .see{background:none;border:0;color:#1d4ed8;font:inherit;font-size:14px;font-weight:400;cursor:pointer;padding:0}' +
    '.ax .row{display:grid;grid-template-columns:110px 150px minmax(0,1fr);gap:0 14px;padding:14px 0;border-top:1px solid #e3e1da}' +
    '.ax .when{color:#3a3f47}.ax .w{font-weight:500}.ax .dot{display:inline-block;width:10px;height:10px;border-radius:50%;margin-right:10px;background:#1d4ed8}' +
    '.ax .dot.stopped{background:#b3261e;border-radius:2px}.ax .row b{display:block;font-weight:600;margin-bottom:2px}.ax .row q{quotes:none;display:block;line-height:1.5}' +
    '.ax .refused{margin:30px 0 0;padding-top:16px;border-top:1px solid #e3e1da}.ax .none{color:#3a3f47}.ax .state-line{min-height:1.3em;margin:10px 0 0}.ax,.ax *{overflow-wrap:anywhere}</style>';

  function esc(s) { return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;'); }
  function said(st) {
    var m = S.markOf(st);
    return '<span class="st ' + m.cls + '" title="' + esc(m.title) + '">' + (m.cls === 'mk-nk' ? '<i class="q" aria-hidden="true">?</i> ' : '') + esc(st.says || st.text || '') + '</span>';
  }
  // the statements by place; null when the screen was not read or does not add up (the frame then draws them plainly)
  function parts(out) {
    var l = out && out.statements;
    if (!l || l.length < 2) return null;
    var p = { stretch: l[0], trees: [], refusals: l[l.length - 1] };
    var i = 1, end = l.length - 1;
    while (i < end) {
      var count = l[i + 2], m = count && count.how !== 'not known' && /^(\d+)\s/.exec(count.says || '');
      if (!m) return null;
      var n = Number(m[1]), t = { title: l[i], state: l[i + 1], count: count, entries: [] };
      i += 3;
      for (var k = 0; k < n; k++) { if (i + 4 > end) return null; t.entries.push({ when: l[i], word: l[i + 1], title: l[i + 2], text: l[i + 3] }); i += 4; }
      p.trees.push(t);
    }
    return i === end ? p : null;
  }
  function sessionOf(tree) { var a = tree.state && tree.state.about; return a && a.session ? a.session : ''; }
  function entry(e) {
    var stopped = e.word.says === 'stopped';
    return '<div class="row"><span class="when">' + said(e.when) + '</span><span class="w"><i class="dot' + (stopped ? ' stopped' : '') + '" aria-hidden="true"></i>' + said(e.word) + '</span>' +
      '<span><b>' + said(e.title) + '</b><q>' + said(e.text) + '</q></span></div>';
  }
  function html(out) {
    var p = parts(out);
    if (!p) return null;
    var h = STYLE + '<div class="ax"><div class="top"><div><h1>While you were away</h1><p class="sub">' + said(p.stretch) + '. Newest first.</p></div>' +
      '<button type="button" class="all" data-seen' + (p.trees.length ? '' : ' disabled') + '>Mark all as seen</button></div><p class="state-line" data-state role="status" aria-live="polite"></p>';
    if (!p.trees.length) h += '<p class="none">' + (p.stretch.how === 'not known' ? 'Nothing can be said about the time you were away.' : 'Nothing new while you were away.') + '</p>';
    p.trees.forEach(function (t) {
      var id = sessionOf(t);
      h += '<h2>' + said(t.title) + ' <span class="state">&middot; ' + said(t.state) + '</span>' +
        (id ? ' <button type="button" class="see" data-open="' + esc(id) + '">See its session</button>' : '') + '</h2>' + t.entries.map(entry).join('');
    });
    return h + '<h2 class="refused">Refused calls</h2><p>' + said(p.refusals) + '</p></div>';
  }

  function pageIo() {
    return {
      post: function (body) {
        return win.fetch('/seen', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body) })
          .then(function (r) { return { status: r.status }; }).catch(function () { return { status: 0 }; });
      }
    };
  }
  // what the server answered, in words; nothing is said to be seen before it answered ok
  function words(status) {
    if (status === 200) return 'Marked all as seen. The count falls when the page next reads the records.';
    if (status === 0) return 'Not marked: the program did not answer.';
    return 'Not marked: the program refused it (' + status + ').';
  }
  function render(el, out, entry, io) {
    var h = html(out);
    if (h === null) { el.innerHTML = S.plainHtml('away', out); return; }
    el.innerHTML = h;
    var state = el.querySelector('[data-state]');
    el.addEventListener('click', function (e) {
      var b = e.target && e.target.closest ? e.target.closest('[data-seen],[data-open]') : null;
      if (!b) return;
      if (b.hasAttribute('data-open')) {
        if (win.document && typeof win.CustomEvent === 'function') win.document.dispatchEvent(new win.CustomEvent('screens:open', { detail: { screen: 'session', args: { session: b.getAttribute('data-open') } } }));
        return;
      }
      state.textContent = 'Marking...';
      (io || pageIo()).post({ all: true }).then(function (r) {
        state.textContent = words(r.status);
        if (r.status === 200 && win.document && typeof win.CustomEvent === 'function') win.document.dispatchEvent(new win.CustomEvent('screens:seen', { detail: { all: true } }));
      });
    });
    void entry;
  }

  var api = { html: html, parts: parts, words: words, render: render };
  if (win) win.ScreenAway = api;
  if (S) S.slot('away', function (el, out, entry) { render(el, out, entry); });
})(typeof window !== 'undefined' ? window.Screens : globalThis.Screens, typeof window !== 'undefined' ? window : globalThis);
