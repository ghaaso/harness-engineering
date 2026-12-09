// The slot of the screen Find a session (picture 08; ts-S13; R-099): its renderer, given to the frame with Screens.slot("find", fn(el, out, entry)).
// What it says is the Rust screen's statements, in the order picture::screens::find gives them: the scope, then three for each
// hit (its title, its status word, why it matched), then (when nothing matched) the sentence saying so, then what was searched.
// The title carries its session (about.session): a hit opens that session's own sessions. The query is typed in the box at the
// top; each change asks the frame for the screen again with the words (screens:open with the query; the frame keeps one entry
// for the screen, so Esc leaves it). Keys: `/` opens the screen from anywhere but a text box, the arrows move over the hits,
// Enter opens the one marked, Esc (in the box too) goes back.
(function (S, win) {
  'use strict';
  var STYLE = '<style>.fd{max-width:980px;margin:0 auto;padding:18px 24px}.fd .qb{display:flex;gap:10px;align-items:center;border:2px solid #2f6fb3;border-radius:8px;padding:8px 12px;background:#fff}' +
    '.fd .qb input{flex:1;border:0;outline:0;font:inherit;font-size:16px;background:transparent;color:inherit}.fd ul{list-style:none;margin:10px 0 0;padding:0;border:1px solid #d9d9d4;border-radius:8px;background:#fff}' +
    '.fd li button{display:block;width:100%;text-align:left;background:none;border:0;border-bottom:1px solid #e6e6e1;padding:12px 14px;font:inherit;cursor:pointer;color:inherit}' +
    '.fd li.on button,.fd li button:hover{background:#e8f0f9}.fd li .t{font-weight:600;display:block}.fd li .w{margin-left:0;color:#3a3f47}.fd li small{display:block;margin-top:3px;color:#3a3f47}' +
    '.fd .sc{margin:12px 2px 0;color:#3a3f47}.fd .none{margin:12px 2px 0;font-weight:600}.fd mark{background:#fde58a;color:inherit}</style>';

  function esc(s) { return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;'); }
  function said(st) {
    var m = S.markOf(st);
    return '<span class="st ' + m.cls + '" title="' + esc(m.title) + '">' + (m.cls === 'mk-nk' ? '<i class="q" aria-hidden="true">?</i> ' : '') + esc(st.says || st.text || '') + '</span>';
  }
  // the statements by place: [scope, (title, word, why) x hits, none?, searched]; null when they are not that shape
  function parts(out) {
    var l = out && out.statements;
    if (!l || l.length < 2) return null;
    var rest = l.slice(1, l.length - 1), none = null;
    if (rest.length % 3 === 1) none = rest.pop();
    if (rest.length % 3 !== 0) return null;
    var hits = [];
    for (var i = 0; i < rest.length; i += 3) hits.push({ title: rest[i], word: rest[i + 1], why: rest[i + 2], session: (rest[i].about && rest[i].about.session) || '' });
    return { scope: l[0], hits: hits, none: none, searched: l[l.length - 1] };
  }
  function hitHtml(h, i, on) {
    return '<li role="option" data-row="' + i + '" class="' + (i === on ? 'on' : '') + '" aria-selected="' + (i === on) + '"><button type="button" data-open="tree" data-session="' + esc(h.session) + '">' +
      '<span class="t">' + said(h.title) + '</span><span class="w">' + said(h.word) + '</span><small>' + said(h.why) + '</small></button></li>';
  }
  // the screen with the box holding `query`, the hit marked `on`
  function html(out, query, on) {
    var p = parts(out);
    if (!p) return null;
    return STYLE + '<div class="fd" role="search"><div class="qb"><input type="text" data-q value="' + esc(query || '') + '" aria-label="Words to find a session by" placeholder="Words you remember of a session" autocomplete="off" spellcheck="false"><kbd>Esc</kbd></div>' +
      '<ul role="listbox" aria-label="Sessions found">' + p.hits.map(function (h, i) { return hitHtml(h, i, on || 0); }).join('') + '</ul>' +
      (p.none ? '<p class="none">' + said(p.none) + '</p>' : '') +
      '<p class="sc">' + said(p.scope) + '. ' + said(p.searched) + '</p></div>';
  }

  function typing(t) { return !!t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.isContentEditable === true); }
  var mounted = null, sel = 0, count = 0, current = '';
  function onShow(el) { return !!el && !el.hidden && !!el.querySelector && !!el.querySelector('.fd'); }
  function openFind(query) {
    if (win.document && win.CustomEvent) win.document.dispatchEvent(new win.CustomEvent('screens:open', { detail: { screen: 'find', args: query ? { query: query } : {} } }));
  }
  // `/` opens Find from anywhere but a text box; Ctrl+K (Cmd+K) opens it from anywhere (the sheet of keys and the old jump box keep their own keys)
  function onKey(ev) {
    var chord = (ev.ctrlKey || ev.metaKey) && !ev.altKey && (ev.key === 'k' || ev.key === 'K');
    if (!chord && (ev.key !== '/' || ev.ctrlKey || ev.altKey || ev.metaKey || typing(ev.target))) return false;
    ev.preventDefault(); ev.stopImmediatePropagation();
    if (onShow(mounted)) { var i = mounted.querySelector('[data-q]'); if (i && i.focus) i.focus(); } else openFind('');
    return true;
  }
  if (win && win.addEventListener) win.addEventListener('keydown', onKey, true);

  function mark(el, n) {
    sel = Math.max(0, Math.min(count - 1, n));
    var rows = el.querySelectorAll ? el.querySelectorAll('[data-row]') : [];
    Array.prototype.forEach.call(rows, function (r, i) { if (r.classList) r.classList.toggle('on', i === sel); r.setAttribute('aria-selected', String(i === sel)); });
  }
  function openHit(el, n) {
    var b = el.querySelector && el.querySelector('[data-row="' + n + '"] [data-open]');
    if (b && win.document && win.CustomEvent) {
      var a = {}, s = b.getAttribute('data-session'); if (s) a.session = s;
      win.document.dispatchEvent(new win.CustomEvent('screens:open', { detail: { screen: 'tree', args: a } }));
    }
  }
  function onInputKey(ev, el) {
    if (ev.key === 'ArrowDown') { ev.preventDefault(); mark(el, sel + 1); }
    else if (ev.key === 'ArrowUp') { ev.preventDefault(); mark(el, sel - 1); }
    else if (ev.key === 'Enter') { ev.preventDefault(); if (count) openHit(el, sel); }
    // the frame leaves a text box its Esc, so the box sends it on to the frame
    else if (ev.key === 'Escape' && win.KeyboardEvent && win.dispatchEvent) { ev.preventDefault(); win.dispatchEvent(new win.KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true })); }
  }

  function render(el, out, entry) {
    mounted = el;
    current = (entry && entry.args && entry.args.query) || '';
    var h = html(out, current, 0);
    if (h === null) { el.innerHTML = S.plainHtml('find', out); return; }
    count = parts(out).hits.length; sel = 0;
    el.innerHTML = h;
    var input = el.querySelector('[data-q]');
    if (input) {
      if (input.addEventListener) {
        input.addEventListener('input', function () { if (input.value !== current) openFind(input.value); });
        input.addEventListener('keydown', function (ev) { onInputKey(ev, el); });
      }
      if (input.focus) { input.focus(); if (input.setSelectionRange) input.setSelectionRange(current.length, current.length); }
    }
    if (!el.__find) {
      el.__find = true;
      el.addEventListener('click', function (e) {
        var t = e.target && e.target.closest ? e.target.closest('[data-open]') : null;
        if (t && win.document && win.CustomEvent) {
          var a = {}, s = t.getAttribute('data-session'); if (s) a.session = s;
          win.document.dispatchEvent(new win.CustomEvent('screens:open', { detail: { screen: t.getAttribute('data-open'), args: a } }));
        }
      });
    }
  }

  var api = { html: html, parts: parts, render: render, onKey: onKey, onInputKey: onInputKey };
  if (win) win.ScreenFind = api;
  if (S) S.slot('find', function (el, out, entry) { render(el, out, entry); });
})(typeof window !== 'undefined' ? window.Screens : globalThis.Screens, typeof window !== 'undefined' ? window : globalThis);
