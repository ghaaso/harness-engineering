// The screen Hand over (picture 09; ts-S11; R-100): its renderer, given to the frame with Screens.slot("handover", fn(el, out, entry)).
// What it says is the Rust screen's statements, in the order picture::screens::handover gives them: the line that says how
// it was made; then four sections (needs a person, reported and not picked up, running, tokens), each a count whose first
// word is the number of rows, then each row as two statements (title, what it says). No model writes any of it: the rows
// are the statements as they are. Each row has a tick, on unless the row is only "not known"; Copy as text and Save as a
// file take the ticked rows only, as plain text.
(function (S, win) {
  'use strict';
  var SECTIONS = [
    { label: 'Needs a person', note: '' },
    { label: 'Reported and not picked up', note: 'their coordinator stopped after they came in' },
    { label: 'Running', note: '' },
    { label: 'Tokens', note: '' }
  ];
  var STYLE = '<style>.hx{max-width:1360px;margin:0 auto;padding:18px 24px}.hx .top{max-width:1280px;display:flex;justify-content:space-between;align-items:flex-end;gap:20px}' +
    '.hx h1{font-size:32px;margin:0 0 6px}.hx .sub{margin:0 0 18px;color:#3a3f47}.hx .btns{display:flex;gap:10px}' +
    '.hx .btns button{border:1px solid #888;background:#fff;border-radius:6px;padding:8px 16px;font:inherit;cursor:pointer}.hx .btns .copy{background:#1b1b1b;border-color:#1b1b1b;color:#fff}' +
    '.hx h2{font-size:19px;margin:26px 0 6px}.hx h2 small{font-size:13px;font-weight:400;color:#3a3f47}.hx .sec{max-width:1280px}' +
    '.hx .r{display:grid;grid-template-columns:28px minmax(0,1fr);gap:0 10px;padding:12px 0;border-top:1px solid #e3e1da}.hx .r b{display:block;font-weight:600}' +
    '.hx .r span.s{line-height:1.5}.hx .none{color:#3a3f47}.hx .state-line{min-height:1.3em;margin:10px 0 0}.hx,.hx *{overflow-wrap:anywhere}</style>';

  function esc(s) { return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;'); }
  function said(st) {
    var m = S.markOf(st);
    return '<span class="st ' + m.cls + '" title="' + esc(m.title) + '">' + (m.cls === 'mk-nk' ? '<i class="q" aria-hidden="true">?</i> ' : '') + esc(st.says || st.text || '') + '</span>';
  }
  // the statements by place; null when the screen was not read or does not add up (the frame then draws them plainly)
  function parts(out) {
    var l = out && out.statements;
    if (!l || l.length < 1 + SECTIONS.length) return null;
    var p = { made: l[0], sections: [] }, i = 1;
    for (var k = 0; k < SECTIONS.length; k++) {
      var count = l[i]; if (!count) return null;
      var m = count.how !== 'not known' && /^(\d+)\s/.exec(count.says || ''), none = count.how !== 'not known' && count.says === 'None';
      var n = m ? Number(m[1]) : 0, sec = { count: count, known: !!m || none, rows: [] };
      i += 1;
      for (var j = 0; j < n; j++) { if (i + 2 > l.length) return null; sec.rows.push({ title: l[i], says: l[i + 1], ticked: l[i + 1].how !== 'not known' }); i += 2; }
      p.sections.push(sec);
    }
    return i === l.length ? p : null;
  }
  // the text of the ticked rows, as plain text; `ticks[k][j]` overrides a row's tick (false leaves it out)
  function textOf(p, ticks) {
    var out = ['Hand over', p.made.says + '.'];
    p.sections.forEach(function (sec, k) {
      var rows = sec.rows.filter(function (r, j) { var t = ticks && ticks[k] && ticks[k][j]; return t === undefined ? r.ticked : t; });
      if (!rows.length) return;
      out.push('', SECTIONS[k].label);
      rows.forEach(function (r) { out.push('- ' + r.title.says + ': ' + r.says.says); });
    });
    return out.join('\n') + '\n';
  }
  function html(out) {
    var p = parts(out);
    if (!p) return null;
    var h = STYLE + '<div class="hx"><div class="top"><div><h1>Hand over</h1><p class="sub">' + said(p.made) + '. No model wrote any of it. Untick what you do not want to pass on.</p></div>' +
      '<div class="btns"><button type="button" data-save>Save as a file</button><button type="button" class="copy" data-copy>Copy as text</button></div></div>' +
      '<p class="state-line" data-state role="status" aria-live="polite"></p>';
    p.sections.forEach(function (sec, k) {
      h += '<div class="sec"><h2>' + esc(SECTIONS[k].label) + (SECTIONS[k].note ? ' <small>&middot; ' + esc(SECTIONS[k].note) + '</small>' : '') + '</h2>';
      if (!sec.known) h += '<p class="none">' + said(sec.count) + '</p>';
      else if (!sec.rows.length) h += '<p class="none">None.</p>';
      sec.rows.forEach(function (r, j) {
        h += '<div class="r"><input type="checkbox" data-row="' + k + ':' + j + '"' + (r.ticked ? ' checked' : '') + ' aria-label="Pass on: ' + esc(r.title.says) + '"><span class="s"><b>' + said(r.title) + '</b>' + said(r.says) + '</span></div>';
      });
      h += '</div>';
    });
    return h + '</div>';
  }

  // the ticks on show, as { section: { row: boolean } }
  function ticksOf(el) {
    var t = {};
    (el.querySelectorAll ? el.querySelectorAll('[data-row]') : []).forEach(function (c) {
      var a = String(c.getAttribute('data-row')).split(':');
      (t[a[0]] = t[a[0]] || {})[a[1]] = !!c.checked;
    });
    return t;
  }
  function pageIo() {
    return {
      copy: function (text) {
        var nav = win.navigator;
        if (nav && nav.clipboard && typeof nav.clipboard.writeText === 'function') return nav.clipboard.writeText(text).then(function () { return true; }, function () { return false; });
        return Promise.resolve(false);
      },
      save: function (text) {
        if (!win.document || typeof win.Blob !== 'function' || !win.URL || typeof win.URL.createObjectURL !== 'function') return false;
        var a = win.document.createElement('a');
        a.href = win.URL.createObjectURL(new win.Blob([text], { type: 'text/plain' }));
        a.download = 'hand-over.txt';
        a.click();
        return true;
      }
    };
  }
  function render(el, out, entry, io) {
    var h = html(out);
    if (h === null) { el.innerHTML = S.plainHtml('handover', out); return; }
    el.innerHTML = h;
    var p = parts(out), state = el.querySelector('[data-state]');
    function rows() { var t = ticksOf(el), n = 0; p.sections.forEach(function (sec, k) { sec.rows.forEach(function (r, j) { var v = t[k] && t[k][j]; if (v === undefined ? r.ticked : v) n += 1; }); }); return n; }
    el.addEventListener('click', function (e) {
      var b = e.target && e.target.closest ? e.target.closest('[data-copy],[data-save]') : null;
      if (!b) return;
      var text = textOf(p, ticksOf(el)), n = rows(), api = io || pageIo();
      if (b.hasAttribute('data-copy')) {
        api.copy(text).then(function (ok) { state.textContent = ok ? 'Copied ' + n + (n === 1 ? ' row' : ' rows') + ' as text.' : 'Not copied: this window gave no access to the clipboard. Use Save as a file.'; });
      } else {
        state.textContent = api.save(text) ? 'Saved ' + n + (n === 1 ? ' row' : ' rows') + ' as hand-over.txt.' : 'Not saved: this window cannot download a file. Use Copy as text.';
      }
    });
    void entry;
  }

  var api = { html: html, parts: parts, textOf: textOf, render: render };
  if (win) win.ScreenHandover = api;
  if (S) S.slot('handover', function (el, out, entry) { render(el, out, entry); });
})(typeof window !== 'undefined' ? window.Screens : globalThis.Screens, typeof window !== 'undefined' ? window : globalThis);
