// The frame of the screens of 8 December (unit ts-S6; his "Yes, these" to the fourteen pictures, r58-1012; R-090, R-093):
// the head (Now, While you were away with its count, Refused calls, Tokens, Hand over), the footer of marks, the sheet of
// keys (`?`), and the routing between screens with the screen and the place in the address.
//
// What a screen says is computed in Rust (picture::screens, through the Wasm export screen(name, args)); this file only
// draws it and moves between screens. Each screen has its own slot script (screen-<name>.js) that may give a renderer
// with Screens.slot(name, fn); a screen whose slot gives none is drawn by the plain renderer here: its statements, each
// with its mark. Now is the picture itself: on Now the mount is hidden and the picture is as he left it.
//
// The place: leaving a screen keeps where he was on it (the picture's scroll on Now, the screen's scroll elsewhere), and
// Esc goes back to the screen before at that place. The address holds the screen part after the picture's own
// (`screen=<name>&s=<session>&q=<query>&layer=<n>&sy=<scroll top>`); Now has no screen part.
//
// Plain script with no page access: the page uses window.Screens, node loads it with require (screens.test.mjs).
(function (root) {
  'use strict';
  var NAMES = ['now', 'tree', 'session', 'away', 'handover', 'refused', 'tokens', 'find', 'question', 'stop', 'older'];
  var TITLES = {
    now: 'Now', tree: 'One coordinator and its sessions', session: 'One session', away: 'While you were away',
    handover: 'Hand over', refused: 'Refused calls', tokens: 'Tokens', find: 'Find a session', question: 'A question',
    stop: 'Stopping a session', older: 'Older sessions'
  };
  // the head's buttons that open a screen, in the pictures' order; `count` takes the head's count (screen().head)
  var HEAD = [
    { screen: 'now', label: 'Now' },
    { screen: 'away', label: 'While you were away', count: true },
    { screen: 'refused', label: 'Refused calls' },
    { screen: 'tokens', label: 'Tokens' }
  ];
  var END = [{ screen: 'find', label: 'Find' }, { screen: 'handover', label: 'Hand over' }];
  // the footer of marks (the pictures' own words)
  var MARKS = [
    ['plain', 'mk-rec', 'read in a record'],
    ['dotted', 'mk-wo', 'worked out by a named rule'],
    ['?', 'mk-nk', 'not known'],
    ['“quoted”', 'mk-q', 'a session’s own words']
  ];
  // the sheet of keys: every key the page answers, where it acts
  var KEYS = [
    ['?', 'this sheet of keys'],
    ['Esc', 'back to the screen before, at the place you left it; on Now one view wider'],
    ['/', 'find a session, a hook or a file'],
    ['Ctrl+K', 'the same, also from a text box'],
    ['+ or the wheel', 'one step narrower where the pointer is'],
    ['- or Backspace', 'one view wider'],
    ['n, p', 'the next or the previous session that waits for you'],
    ['Space', 'play or pause the replay'],
    ['← →', 'a minute back or on in the replay; with a box in focus, move the box'],
    ['O', 'older sessions: every older top session, newest first'],
    ['P', 'the plan view'],
    ['Tab', 'every box and control in turn; Enter opens it']
  ];
  // the screens that are built in this round (a renderer of their own); the rest are drawn plainly from the head's buttons
  // but a control inside a screen that sends "screens:open" for them says that the screen is not built yet (R-094)
  var BUILT = ['now', 'session', 'question', 'stop', 'older', 'away', 'handover', 'tree', 'refused', 'tokens', 'find'];
  // a screen whose words are typed on it: new words on the screen on show replace its arguments, they are not a new place to go back to
  var REFINES = ['find'];
  var ARG_KEYS = { s: 'session', q: 'query', layer: 'layer' };

  function esc(s) { return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;'); }
  function isName(n) { return NAMES.indexOf(n) >= 0; }

  // ---------- the address ----------
  // the screen part of an address (with or without '#', mixed with the picture's keys): { screen, args, place }
  function parse(text) {
    var out = { screen: 'now', args: {}, place: null };
    String(text || '').replace(/^[#?]/, '').split('&').forEach(function (p) {
      var i = p.indexOf('='); if (i <= 0) return;
      var k = p.slice(0, i), v = decodeURIComponent(p.slice(i + 1));
      if (k === 'screen' && isName(v)) out.screen = v;
      else if (ARG_KEYS[k]) out.args[ARG_KEYS[k]] = k === 'layer' ? Number(v) : v;
      else if (k === 'sy' && isFinite(Number(v))) out.place = { sy: Number(v) };
    });
    if (out.screen === 'now') { out.args = {}; out.place = null; }
    return out;
  }
  // an entry ({ screen, args, place }) as its part of the address; Now is the empty part
  function format(at) {
    if (!at || at.screen === 'now') return '';
    var parts = ['screen=' + at.screen], a = at.args || {};
    Object.keys(ARG_KEYS).forEach(function (k) { var v = a[ARG_KEYS[k]]; if (v !== undefined && v !== null && v !== '') parts.push(k + '=' + encodeURIComponent(String(v))); });
    if (at.place && typeof at.place.sy === 'number') parts.push('sy=' + Math.round(at.place.sy));
    return parts.join('&');
  }

  // ---------- the routing ----------
  // io: { place(screen) -> the place on show now, restore(screen, place), show(entry), address(part) }
  function router(io) {
    var stack = [{ screen: 'now', args: {}, place: null }], early = false;
    function at() { return stack[stack.length - 1]; }
    function same(a, b) { return JSON.stringify(a || {}) === JSON.stringify(b || {}); }
    function settle() { var t = at(); io.show(t); io.restore(t.screen, t.place); io.address(format(t)); return t; }
    // opens `name`: the place of the screen on show is kept; Now from the head goes back to the bottom of the stack
    function open(name, args) {
      if (!isName(name)) throw new Error('no screen is named ' + JSON.stringify(name));
      var cur = at();
      if (cur.screen === name && same(cur.args, args)) return cur;
      early = false; cur.place = io.place(cur.screen);
      if (name === cur.screen && REFINES.indexOf(name) >= 0) { cur.args = args || {}; cur.place = null; return settle(); }
      if (name === 'now') stack = [stack[0]];
      else stack.push({ screen: name, args: args || {}, place: null });
      return settle();
    }
    // Esc: the screen before, at the place he left it; false on Now (the picture's own Esc then acts)
    function back() {
      if (stack.length < 2) return false;
      early = false; stack.pop(); settle(); return true;
    }
    // the place on show changed (a scroll): the address follows
    function moved() { var t = at(); if (t.screen === 'now') return; t.place = io.place(t.screen); io.address(format(t)); }
    // the screen the address names at boot, over Now
    // `ready` is false when the data the screen says its words from has not arrived: the screen is then drawn again, once, by arrived()
    function start(text, ready) {
      var a = parse(text);
      if (a.screen !== 'now') stack = [stack[0], { screen: a.screen, args: a.args, place: a.place }];
      early = a.screen !== 'now' && ready === false;
      return settle();
    }
    // the data arrived: a screen read from the address before it is drawn again with it, at its place; true if it was
    function arrived() {
      if (!early) return false;
      early = false;
      var t = at(); io.show(t); io.restore(t.screen, t.place);
      return true;
    }
    return { at: at, open: open, back: back, moved: moved, start: start, arrived: arrived, depth: function () { return stack.length; } };
  }

  // the page's answer to the event "screens:open" ({ screen, args }): a built screen is opened through the router; any other
  // control says in plain words that its screen is not built yet and does nothing else. { opened, message }
  function answer(r, detail) {
    var name = detail && detail.screen;
    if (!isName(name)) return { opened: false, message: 'This control cannot open anything: it names no screen.' };
    if (BUILT.indexOf(name) < 0) return { opened: false, message: 'The screen “' + TITLES[name] + '” is not built yet. Nothing was opened.' };
    r.open(name, (detail && detail.args) || {});
    return { opened: true, message: '' };
  }

  // ---------- the keys the frame answers ----------
  // what a key does on the frame: 'keys' (open or close the sheet), 'closeKeys', 'back', or '' (not the frame's: the
  // picture's own keys act). `typing` is true in a text box.
  function keyAction(key, state) {
    if (state.typing) return '';
    if (key === '?') return state.keysOpen ? 'closeKeys' : 'keys';
    if (key === 'Escape') return state.keysOpen ? 'closeKeys' : state.depth > 1 ? 'back' : '';
    return '';
  }

  // ---------- what the frame draws (HTML text) ----------
  // a statement's mark as a class and a title: plain recorded, dotted worked out, ? not known, quoted a session's words
  function markOf(st) {
    var how = st && st.how, cls = how === 'worked out' ? 'mk-wo' : how === 'not known' ? 'mk-nk' : st && st.quote ? 'mk-q' : 'mk-rec';
    return { cls: cls, title: (st && st.record) || how || 'not known' };
  }
  function said(st) {
    var m = markOf(st);
    return '<span class="st ' + m.cls + '" title="' + esc(m.title) + '">' + (m.cls === 'mk-nk' ? '<i class="q" aria-hidden="true">?</i> ' : '') + esc(st.says || st.text || '') + '</span>';
  }
  // the head's buttons; `on` the screen on show; `head` the head's statements of screen() (the count of the stretch)
  function headHtml(on, head) {
    var away = head && head[0];
    function button(b) {
      var p = b.screen === on, n = '';
      if (b.count) n = away ? ' <span class="cnt ' + markOf(away).cls + '" title="' + esc(markOf(away).title) + '">' + esc(away.how === 'not known' ? '?' : away.says) + '</span>' : ' <span class="cnt mk-nk" title="not known: the screens have not been read">?</span>';
      return '<button type="button" class="scr' + (p ? ' on' : '') + '" data-screen="' + b.screen + '" aria-pressed="' + p + '">' + esc(b.label) + n + '</button>';
    }
    return { nav: HEAD.map(button).join(''), end: END.map(button).join('') };
  }
  // the picture's lines carry the same marks: a solid line is read in a record, a dashed one worked out
  var LINE = { 'mk-rec': '<svg width="26" height="10" aria-hidden="true"><path d="M1 5 H25" class="ln"/></svg>', 'mk-wo': '<svg width="26" height="10" aria-hidden="true"><path d="M1 5 H25" class="ln wo"/></svg>' };
  function marksHtml() {
    return MARKS.map(function (m) { return '<span class="mk">' + (LINE[m[1]] || '') + '<b class="' + m[1] + '">' + esc(m[0]) + '</b> ' + esc(m[2]) + '</span>'; }).join('') +
      '<button type="button" class="keysb" data-keys aria-label="The sheet of keys"><kbd>?</kbd> keys</button>';
  }
  function keysHtml() {
    return '<div class="kh"><b>Keys</b><button type="button" class="x" data-keys aria-label="Close">&times;</button></div><dl>' +
      KEYS.map(function (k) { return '<dt><kbd>' + esc(k[0]) + '</kbd></dt><dd>' + esc(k[1]) + '</dd>'; }).join('') + '</dl>';
  }
  // the plain renderer: the screen's title, then every statement it makes with its mark; nothing is left out
  function plainHtml(name, out) {
    var list = (out && out.statements) || [];
    var h = '<h2>' + esc(TITLES[name] || name) + '</h2>';
    if (out && out.error) h += '<p class="serr">' + esc(out.error) + '</p>';
    if (!list.length) h += '<p>' + said({ says: 'What this screen says: not known', how: 'not known', record: 'not known: the screen was not read' }) + '</p>';
    return h + '<ul class="sts">' + list.map(function (st) { return '<li>' + said(st) + '</li>'; }).join('') + '</ul>';
  }

  // the slots: screen-<name>.js gives its renderer (el, out, entry) or null
  var slots = {};
  function slot(name, fn) { if (!isName(name)) throw new Error('no screen is named ' + JSON.stringify(name)); slots[name] = typeof fn === 'function' ? fn : null; }
  function renderer(name) { return slots[name] || null; }
  function slotted() { return Object.keys(slots); }

  var api = {
    NAMES: NAMES, BUILT: BUILT, answer: answer, TITLES: TITLES, HEAD: HEAD, END: END, KEYS: KEYS, MARKS: MARKS,
    parse: parse, format: format, router: router, keyAction: keyAction,
    markOf: markOf, headHtml: headHtml, marksHtml: marksHtml, keysHtml: keysHtml, plainHtml: plainHtml,
    slot: slot, renderer: renderer, slotted: slotted
  };
  if (typeof module !== 'undefined' && module.exports) module.exports = api; else root.Screens = api;
})(typeof window !== 'undefined' ? window : globalThis);
