// The screen Stopping a session (picture 11; ts-S14; R-102, R-103): its renderer, given to the frame with Screens.slot("stop", fn(el, out, entry)).
// What it says is the Rust screen's statements, in the order picture::screens::stop gives them: what stops, the helpers
// running, what stays (one statement per session that keeps working), then the state of the stop. Each is drawn with its
// mark. "Stop the turn" posts to /outbox and the page shows only what the server then reports (window.Receipts:
// saved, delivered, stopped, each one only when it has happened), with Undo while the stop has not gone.
(function (S, win) {
  'use strict';
  var STYLE = '<style>.sx{position:relative;min-height:100%;background:rgba(40,40,35,.45);display:flex;align-items:center;justify-content:center;padding:40px 16px}' +
    '.sx .dlg{background:#fff;border-radius:10px;box-shadow:0 10px 40px rgba(0,0,0,.25);padding:28px 30px;max-width:600px;width:100%}' +
    '.sx h2{font-size:22px;margin:0 0 14px}.sx p{margin:0 0 10px;line-height:1.5}.sx ul{margin:0 0 10px;padding-left:20px}.sx .small{font-size:14px;color:#3a3f47}' +
    '.sx .btns{display:flex;justify-content:flex-end;gap:10px;margin-top:16px}.sx .btns button{border:1px solid #888;background:#fff;border-radius:6px;padding:8px 16px;font:inherit;font-weight:600;cursor:pointer}' +
    '.sx .btns .stop{background:#b3261e;border-color:#b3261e;color:#fff}.sx .btns [aria-disabled=true]{opacity:.5}.sx .state{min-height:1.3em;margin:10px 0 0}' +
    '.sx .state button{border:1px solid #888;background:#fff;border-radius:6px;padding:2px 10px;font:inherit;cursor:pointer;margin-left:8px}</style>';
  var OPEN = { accepted: 1, delivered: 1 };

  function esc(s) { return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;'); }
  function said(st) {
    var m = S.markOf(st);
    return '<span class="st ' + m.cls + '" title="' + esc(m.title) + '">' + (m.cls === 'mk-nk' ? '<i class="q" aria-hidden="true">?</i> ' : '') + esc(st.says || st.text || '') + '</span>';
  }
  // the screen's statements by place; null when the screen was not read (the frame then draws them plainly)
  function parts(out) {
    var l = out && out.statements;
    if (!l || l.length < 3) return null;
    return { stops: l[0], helpers: l[1], stays: l.slice(2, l.length - 1), state: l[l.length - 1] };
  }
  // there is a turn to stop only when the session is known to work
  function canStop(p) { return p.stops.how !== 'not known' && !/there is no turn to stop$/.test(p.stops.says || ''); }

  function html(out) {
    var p = parts(out);
    if (!p) return null;
    var can = canStop(p);
    return STYLE + '<div class="sx"><div class="dlg" role="dialog" aria-modal="true" aria-labelledby="sx-t"><h2 id="sx-t">Stop this session’s turn?</h2>' +
      '<p>' + said(p.stops) + '</p>' +
      '<p>Stopping ends the turn it is in. What it has written stays, and nothing is undone. ' + said(p.helpers) + '</p>' +
      (p.stays.length ? '<p class="small">What stays:</p><ul>' + p.stays.map(function (s) { return '<li>' + said(s) + '</li>'; }).join('') + '</ul>' : '') +
      '<p class="small">The tool then shows saved, delivered and stopped, each one only when it has happened.</p>' +
      '<p class="state" data-state role="status" aria-live="polite"></p>' +
      '<div class="btns"><button type="button" data-keep>Keep it running</button>' +
      '<button type="button" class="stop" data-stop' + (can ? '' : ' aria-disabled="true"') + '>Stop the turn</button></div></div></div>';
  }

  // posts a stop or its undo and follows its receipts; io = { post(body) -> Promise<{status, body}>, listen(fn) -> stop }
  function sender(io, R) {
    var rc = R.create();
    return function send(kind, session, onState) {
      return io.post({ kind: kind, session: session, text: '' }).then(function (res) {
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

  // Esc is the frame's: back to the screen before
  function back() {
    if (win.document && typeof win.KeyboardEvent === 'function') win.document.dispatchEvent(new win.KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
  }

  function render(el, out, entry, io) {
    var h = html(out);
    if (h === null) { el.innerHTML = S.plainHtml('stop', out); return; }
    el.innerHTML = h;
    var state = el.querySelector('[data-state]'), session = entry && entry.args && entry.args.session, stopBtn = el.querySelector('[data-stop]');
    var send = win.Receipts ? sender(io || pageIo(), win.Receipts) : null;
    function say(t) { state.textContent = t; }
    function words(r) {
      state.textContent = win.Receipts.words(r);
      if (r.kind === 'stop' && r.state === 'accepted') {
        var u = win.document.createElement('button');
        u.type = 'button'; u.setAttribute('data-undo', ''); u.textContent = 'Undo';
        state.appendChild(u);
      }
    }
    function go() {
      if (stopBtn.getAttribute('aria-disabled') === 'true') { say('There is no turn to stop: the session does not work now, or whether it does is not known.'); return; }
      if (!session) { say('This stop cannot be sent: no session is named for it.'); return; }
      if (!send) { say('This stop cannot be sent: the page has no way to show what becomes of it.'); return; }
      say('Sending...');
      send('stop', session, words);
    }
    el.addEventListener('click', function (e) {
      var b = e.target && e.target.closest ? e.target.closest('[data-keep],[data-stop],[data-undo]') : null;
      if (!b) return;
      if (b.hasAttribute('data-keep')) back();
      else if (b.hasAttribute('data-stop')) go();
      else if (send && session) send('undo-stop', session, function (r) { say(win.Receipts.words(r)); });
    });
  }

  var api = { html: html, parts: parts, canStop: canStop, sender: sender, render: render };
  if (win) win.ScreenStop = api;
  if (S) S.slot('stop', function (el, out, entry) { render(el, out, entry); });
})(typeof window !== 'undefined' ? window.Screens : globalThis.Screens, typeof window !== 'undefined' ? window : globalThis);
