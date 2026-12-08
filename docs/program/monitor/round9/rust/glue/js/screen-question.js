// The screen A question (picture 03; ts-S14; R-095, R-103): its renderer, given to the frame with Screens.slot("question", fn(el, out, entry)).
// What it says is the Rust screen's statements, in the order picture::screens::question gives them: asking, asked,
// question, report, offers, the answers it offers, then the state of his answer. Each is drawn with its mark. The box
// below sends his answer to /outbox and shows only what the server then reports (window.Receipts: saved, delivered,
// applied, each one only when it has happened). "Open in the app" says why it cannot act: nothing opens a session there.
(function (S, win) {
  'use strict';
  var STYLE = '<style>.qx{max-width:1180px;margin:0 auto;padding:18px 24px}.qx h2{font-size:28px;margin:0 0 4px}.qx .when{margin:0 0 16px;color:#4a4f57}' +
    '.qx .box{background:#fff3df;border:1px solid #e8c98f;border-radius:8px;padding:22px 24px}.qx .box h3{font-size:22px;margin:0 0 10px}' +
    '.qx blockquote{margin:0 0 16px;color:#3a3f47;line-height:1.5}.qx .offers{display:flex;flex-wrap:wrap;gap:10px;align-items:center;margin:0 0 16px}' +
    '.qx .offers button{border:1px solid #c9a35a;background:#fff;border-radius:18px;padding:6px 14px;font-weight:600;cursor:pointer}' +
    '.qx .row{display:flex;gap:10px;margin:0 0 10px}.qx .row input{flex:1;padding:10px 12px;border:1px solid #bbb;border-radius:6px;font:inherit}' +
    '.qx .row .go{background:#1b1b1b;color:#fff;border:0;border-radius:6px;padding:0 18px;font-weight:600;cursor:pointer}' +
    '.qx .hint{margin:0;color:#3a3f47}.qx .hint button{background:none;border:0;color:#1d4ed8;font:inherit;cursor:pointer;padding:0;text-decoration:underline}' +
    '.qx .state{margin:12px 0 0;min-height:1.3em}</style>';
  // the receipts that a relay may still carry on: listened for until one is final
  var OPEN = { accepted: 1, delivered: 1 };

  function esc(s) { return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;'); }
  // a statement with its mark: plain read, dotted worked out, ? not known, quoted a session's own words
  function said(st) {
    var m = S.markOf(st);
    return '<span class="st ' + m.cls + '" title="' + esc(m.title) + '">' + (m.cls === 'mk-nk' ? '<i class="q" aria-hidden="true">?</i> ' : '') + esc(st.says || st.text || '') + '</span>';
  }
  // the screen's statements by place; null when the screen was not read (the frame then draws them plainly)
  function parts(out) {
    var l = out && out.statements;
    if (!l || l.length < 6) return null;
    return { asking: l[0], asked: l[1], question: l[2], report: l[3], offers: l[4], answers: l.slice(5, l.length - 1), state: l[l.length - 1] };
  }
  // Rust says "It offers ..." only for a session that asks and whose question is in the record
  function waiting(p) { return /^It offers /.test(p.offers.says || ''); }

  function html(out) {
    var p = parts(out);
    if (!p) return null;
    var h = STYLE + '<div class="qx"><h2>' + said(p.asking) + '</h2><p class="when">' + said(p.asked) + '</p>';
    if (!waiting(p)) return h + '<p>' + said(p.question) + '</p></div>';
    return h + '<section class="box"><h3>' + said(p.question) + '</h3><blockquote>' + said(p.report) + '</blockquote>' +
      '<div class="offers"><span>' + said(p.offers) + '</span>' +
      p.answers.map(function (a) { return '<button type="button" data-pick="' + esc(a.says) + '">' + esc(a.says) + '</button>'; }).join('') + '</div>' +
      '<div class="row"><input type="text" data-text placeholder="Write your answer, or pick one above..." aria-label="Your answer"><button type="button" class="go" data-send>Send answer</button></div>' +
      '<p class="hint">Goes to this session only. After you send it the tool shows saved, delivered and applied, each one only when it has happened. ' +
      '<button type="button" data-app>Open in the app instead</button></p>' +
      '<p class="state" data-state role="status" aria-live="polite">' + said(p.state) + '</p></section></div>';
  }

  // What became of an answer: posts it, then follows the receipts. io = { post(body) -> Promise<{status, body}>,
  // listen(fn) -> stop } so that the page and the tests give their own; R = window.Receipts.
  function sender(io, R) {
    var rc = R.create();
    return function send(kind, session, text, onState) {
      return io.post({ kind: kind, session: session, text: text }).then(function (res) {
        var r = rc.reply(kind, '', res.status, res.body);
        onState(r);
        if (OPEN[r.state]) {
          var stop = io.listen(function (e) {
            var m = rc.event(e);
            if (m) { onState(m); if (!OPEN[m.state]) stop(); }
          });
        }
        return r;
      });
    };
  }

  function pageIo() {
    return {
      post: function (body) {
        return win.fetch('/outbox', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body) })
          .then(function (r) { return r.text().then(function (t) { var j = null; try { j = JSON.parse(t); } catch (e) { j = null; } return { status: r.status, body: j }; }); })
          .catch(function () { return { status: 0, body: null }; });
      },
      listen: function (fn) {
        if (typeof win.EventSource !== 'function') return function () {};
        var es = new win.EventSource('/live');
        es.addEventListener('receipt', function (ev) { var e = null; try { e = JSON.parse(ev.data); } catch (x) { return; } fn(e); });
        return function () { es.close(); };
      }
    };
  }

  function render(el, out, entry, io) {
    var h = html(out);
    if (h === null) { el.innerHTML = S.plainHtml('question', out); return; }
    el.innerHTML = h;
    var text = el.querySelector('[data-text]');
    if (!text) return;                                   // no question waits: nothing to send
    var state = el.querySelector('[data-state]'), session = entry && entry.args && entry.args.session;
    var send = win.Receipts ? sender(io || pageIo(), win.Receipts) : null;
    function say(t) { state.innerHTML = esc(t); }
    function go() {
      var t = text.value.trim();
      if (!session) { say('This answer cannot be sent: no session is named for it.'); return; }
      if (!t) { say('Write an answer first, or pick one of those the session offers.'); return; }
      if (!send) { say('This answer cannot be sent: the page has no way to show what becomes of it.'); return; }
      say('Sending...');
      send('answer', session, t, function (r) { say(win.Receipts.words(r)); });
    }
    el.addEventListener('click', function (e) {
      var b = e.target && e.target.closest ? e.target.closest('[data-pick],[data-send],[data-app]') : null;
      if (!b) return;
      if (b.hasAttribute('data-pick')) { text.value = b.getAttribute('data-pick'); text.focus(); }
      else if (b.hasAttribute('data-send')) go();
      else say('Opening a session in the app is not connected: nothing in the page or the app’s records can open it there.');
    });
    text.addEventListener('keydown', function (e) { if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) { e.preventDefault(); go(); } });
  }

  var api = { html: html, parts: parts, waiting: waiting, sender: sender, render: render };
  if (win) win.ScreenQuestion = api;
  if (S) S.slot('question', function (el, out, entry) { render(el, out, entry); });
})(typeof window !== 'undefined' ? window.Screens : globalThis.Screens, typeof window !== 'undefined' ? window : globalThis);
