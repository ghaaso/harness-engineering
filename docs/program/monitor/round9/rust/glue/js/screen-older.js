// The screen Older sessions (picture 14; ts-S15; R-101, R-103): its renderer, given to the frame with Screens.slot("older", fn(el, out, entry)).
// What it says is the Rust screen's statements, in the order picture::screens::older gives them: the headline, then three for
// each older top session he started (its title, its last record, what is under it), then the count whose starter is not known.
// The title carries its session (about.session): a row opens that session's own sessions. The first six rows show and the rest
// open from "N more". The key O opens the screen from Now (glue.js) and closes it here; closing is Esc, the frame's own.
(function (S, win) {
  'use strict';
  var SHOWN = 6;
  var STYLE = '<style>.ol{max-width:1180px;margin:0 auto;padding:18px 24px}.ol h2{font-size:15px;font-weight:600;margin:0 0 10px;color:#3a3f47}' +
    '.ol h2 .n{font-weight:400;margin-left:10px}.ol ul{list-style:none;margin:0;padding:0;border-top:1px solid #d9d9d4}' +
    '.ol li{border-bottom:1px solid #d9d9d4}.ol li button{display:grid;grid-template-columns:1fr 250px 290px 24px;gap:12px;align-items:center;width:100%;' +
    'text-align:left;background:none;border:0;padding:14px 4px;font:inherit;cursor:pointer;color:inherit}.ol li button:hover{background:#efeee9}' +
    '.ol li .t{font-weight:600}.ol li .go{text-align:right}.ol li.more button{grid-template-columns:1fr 24px;font-weight:600}' +
    '.ol .nk{margin:18px 0 0;color:#3a3f47}</style>';

  function esc(s) { return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;'); }
  // a statement with its mark: plain read, dotted worked out, ? not known, quoted a session's own words
  function said(st) {
    var m = S.markOf(st);
    return '<span class="st ' + m.cls + '" title="' + esc(m.title) + '">' + (m.cls === 'mk-nk' ? '<i class="q" aria-hidden="true">?</i> ' : '') + esc(st.says || st.text || '') + '</span>';
  }
  // the screen's statements by place; null when the screen was not read (the frame then draws them plainly)
  function parts(out) {
    var l = out && out.statements;
    if (!l || l.length < 2 || (l.length - 2) % 3 !== 0) return null;
    var rows = [];
    for (var i = 1; i + 2 < l.length - 1; i += 3) rows.push({ title: l[i], last: l[i + 1], under: l[i + 2], session: (l[i].about && l[i].about.session) || '' });
    return { headline: l[0], rows: rows, notKnown: l[l.length - 1] };
  }
  function rowHtml(r, i) {
    return '<li data-row="' + i + '"><button type="button" data-open="tree" data-session="' + esc(r.session) + '"><span class="t">' + said(r.title) + '</span>' +
      '<span>' + said(r.last) + '</span><span>' + said(r.under) + '</span><span class="go" aria-hidden="true">&rsaquo;</span></button></li>';
  }
  // the list with the first rows shown; `all` shows every row
  function html(out, all) {
    var p = parts(out);
    if (!p) return null;
    var shown = all ? p.rows : p.rows.slice(0, SHOWN), left = p.rows.length - shown.length;
    var h = STYLE + '<div class="ol"><h2>Older, started by you <span class="n">' + said(p.headline) + '</span></h2><ul>' + shown.map(rowHtml).join('');
    if (left > 0) h += '<li class="more"><button type="button" data-more><span>' + left + ' more</span><span class="go" aria-hidden="true">&rsaquo;</span></button></li>';
    return h + '</ul><p class="nk">' + said(p.notKnown) + '</p></div>';
  }

  function typing(t) { return !!t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.isContentEditable === true); }
  // the list is on show: it is in the screen's place and that place is not hidden
  function onShow(el) { return !!el && !el.hidden && !!el.querySelector && !!el.querySelector('.ol'); }
  var mounted = null;
  // O on this screen closes it: Esc is the frame's own way back, so the key sends it (the frame stops every other key here)
  function onKey(ev) {
    if (!(ev.key === 'o' || ev.key === 'O') || ev.ctrlKey || ev.altKey || ev.metaKey || typing(ev.target) || !onShow(mounted)) return false;
    ev.preventDefault(); ev.stopImmediatePropagation();
    if (win.KeyboardEvent) win.dispatchEvent(new win.KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
    return true;
  }
  if (win && win.addEventListener) win.addEventListener('keydown', onKey, true);

  var shownOut = null;
  function onClick(e) {
    var t = e.target && e.target.closest ? e.target : null;
    if (!t || !mounted) return;
    var more = t.closest('[data-more]'), open = t.closest('[data-open]');
    if (more) { e.stopPropagation(); mounted.innerHTML = html(shownOut, true); return; }
    if (open && win.document && win.CustomEvent) {
      var a = {}, s = open.getAttribute('data-session'); if (s) a.session = s;
      win.document.dispatchEvent(new win.CustomEvent('screens:open', { detail: { screen: open.getAttribute('data-open'), args: a } }));
    }
  }

  function render(el, out) {
    mounted = el; shownOut = out;
    var h = html(out, false);
    if (h === null) { el.innerHTML = S.plainHtml('older', out); return; }
    el.innerHTML = h;
    if (!el.__older) { el.__older = true; el.addEventListener('click', onClick); }
  }

  var api = { html: html, parts: parts, render: render, onKey: onKey, SHOWN: SHOWN };
  if (win) win.ScreenOlder = api;
  if (S) S.slot('older', function (el, out) { render(el, out); });
})(typeof window !== 'undefined' ? window.Screens : globalThis.Screens, typeof window !== 'undefined' ? window : globalThis);
