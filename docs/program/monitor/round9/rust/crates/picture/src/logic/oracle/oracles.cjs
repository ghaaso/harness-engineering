// The JavaScript oracle of each logic unit (step 2.2): `node oracles.cjs <group>` calls that group of today's app.js on the
// frozen fixture (harness.cjs) and writes <group>.json beside this file: the inputs the Rust side needs and the expected
// output. Groups: calls, query, camera, aim, views, jump, clock, arrows (one phase-B unit each, `l2-logic-<group>`).
// `node oracles.cjs all` writes every file. The Rust tests read these files; they never write them (FM-01).
'use strict';
const H = require('./harness.cjs');
const { page, plain, write } = H;

const at = (D, hh, mm) => D.minuteOf(6, hh, mm);
const row = (g) => [g.id, g.t, g.sid, g.part, g.result, g.n];
const sessionsIn = (D) => D.sessions.map((s) => ({ id: s.id, tag: s.tag, name: s.name, start: s.start, helpers: s.helpers.map((h) => ({ start: h.start, parts: h.parts })) }));
const partsIn = (D, P) => D.parts.map((p) => ({ id: p.id, name: p.name, file: p.file || '', group: p.group, is_file: P.sb.partIsFile(p), has_file: P.sb.partHasFile(p) }));
const viewOf = (g) => ({ page: g.page, level: g.level, open: g.open, group: g.group.slice(), sel: g.sel, unfold: g.unfold, m: g.m, playing: g.playing, speed: g.speed });

const GROUPS = {
  // expand, bySession, schedule, the busiest-minute CAP, firstFired, parseT
  calls() {
    const P = page({ query: '?paused&t=03:29' }), L = P.L, D = P.D, g = L.get();
    const events = D.events.map((e) => [e.t, e.session, e.part, e.result, e.n || 0]);
    const sample = (a) => a.filter((_, i) => i % 97 === 0).map((c) => [c.t, c.sid, c.tag, c.part, c.result]);
    const perSession = (by) => Object.fromEntries(Object.keys(by).sort().map((k) => [k, by[k].length]));
    const schedules = {};
    for (const sp of [1, 10, 60]) {
      const rt = sp / 60000, h = L.schedule(g.HOOKC, rt, 'h'), f = L.schedule(g.FILEC, rt, 'f');
      schedules[sp] = { hook: { flights: h.flights.map(row), folds: h.folds.map(row) }, file: { flights: f.flights.map(row), folds: f.folds.map(row) } };
    }
    const tcases = ['03:29', '3:29', '03:29.5', '03:29:30', '00:00', '23:59', '24:00', '9:5', 'x', '', '03-29'];
    return write('calls', {
      input: { t0: D.replayStart, t1: D.replayEnd, events, sessions: sessionsIn(D), parts: partsIn(D, P) },
      expected: { hook_calls: g.HOOKC.length, file_calls: g.FILEC.length, hook_sample: sample(g.HOOKC), file_sample: sample(g.FILEC),
        hook_per_session: perSession(g.hookBy), file_per_session: perSession(g.fileBy), fail_per_session: perSession(g.failBy),
        cap: g.CAP, first_fired: g.firstFired, schedules, parse_t: tcases.map((s) => [s, L.parseT(s)]) },
    });
  },
  // hookPass, filesOf, fired, failedEarlier at four minutes; the answered and stopped overlay of wrapState
  query() {
    const P = page({ query: '?paused&t=03:29' }), L = P.L, D = P.D;
    const hooks = D.parts.filter((p) => p.id.indexOf('hook:') === 0).map((p) => p.id), cases = [];
    for (const [hh, mm] of [[0, 5], [3, 29], [13, 3], [14, 45]]) {
      const m = at(D, hh, mm); L.set('m', m);
      for (const s of D.sessions) cases.push({ m, sid: s.id, hook_pass: L.hookPass(s.id), files_of: plain(L.filesOf(s.id)), failed_earlier: L.failedEarlier(s.id) });
      cases.push({ m, fired: hooks.filter((h) => L.fired(h)) });
    }
    const m = at(D, 3, 29), pick = (st, f) => st.sessions.filter(f)[0];
    const st0 = plain(D.stateAt(m)), w = pick(st0, (x) => x.state === 'waiting' && x.wait), s2 = pick(st0, (x) => x.state !== 'ended' && (!w || x.id !== w.id));
    const ans = {}, stop = {};
    if (w) ans[w.id] = { from: w.wait.from, text: 'go on' };
    if (s2) stop[s2.id] = m - 1;
    L.set('answered', ans); L.set('stopped', stop);
    const st1 = plain(D.stateAt(m)), keep = (st) => ({ counts: st.counts, sessions: st.sessions.filter((x) => (w && x.id === w.id) || (s2 && x.id === s2.id)) });
    return write('query', { overlay: { t: m, answered: ans, stopped: stop, before: keep(st0), after: keep(st1) }, cases });
  },
  // fitCam over views and stage sizes; the rule in apply() that keeps the camera when the new picture fits in the old view
  camera() {
    const cases = [];
    const states = [{ level: 0 }, { level: 1 }, { level: 2, open: 'BR1' }, { level: 3, open: 'BR1', sel: 'doc:briefs' }, { level: 2, open: 'BR1', group: ['BR1', 'BR2', 'HAP', 'UX'] }];
    for (const [W, Hh] of [[1965, 1000], [900, 700], [1300, 600], [600, 1100]]) {
      const P = page({ query: '?paused&t=03:29', W, H: Hh }), L = P.L;
      let prev = null;
      for (const s of states) {
        for (const k of ['level', 'open', 'sel', 'group']) L.set(k, s[k] === undefined ? (k === 'level' ? 0 : k === 'group' ? [] : '') : s[k]);
        for (const jump of [false, true]) for (const instant of [false, true]) {
          L.set('curCam', prev); L.set('jump', jump); L.set('instantNext', instant); L.render();
          const g = L.get(), bb = plain(g.R.bb);
          cases.push({ stage: [W, Hh], pad: L.pad(), bb, prev: prev && plain(prev), jump, instant, fit: plain(L.fitCam(g.R.bb)), cam: plain(g.curCam) });
        }
        prev = L.get().curCam;
      }
    }
    return write('camera', { floor: 0.95, cases });
  },
  // aim: the session at the cursor, the two it lies between, or none; boxPick: what a dragged box covers
  aim() {
    const out = [];
    for (const s of [{ q: '?paused&t=03:29' }, { q: '?paused&t=03:29&level=1' }, { q: '?paused&t=03:29&level=2&open=BR1' }, { q: '?paused&t=13:03' }, { q: '?paused&t=03:29', W: 900 }]) {
      const P = page({ query: s.q, W: s.W || 1965 }), L = P.L;
      L.set('jump', true); L.render();
      const g = L.get(), cam = g.curCam, boxes = plain(g.R.boxes), toC = (p) => [p[0] * cam.s + cam.tx, p[1] * cam.s + cam.ty];
      const ss = boxes.filter((b) => b.k === 's'), pts = [[-1e6, -1e6]];
      ss.forEach((b, i) => {
        const cy = (b.y0 + b.y1) / 2, cx = (b.x0 + b.x1) / 2;
        pts.push([cx, cy], [b.x1 + 10, cy], [b.x1 + 26, cy], [b.x1 + 30, cy], [b.x1 + 52, cy], [b.x1 + 60, cy], [cx, b.y0 - 20], [b.x0 - 0.5, b.y0 - 0.5]);
        const o = ss[i + 1]; if (o) pts.push([(b.x1 + o.x0) / 2, (cy + (o.y0 + o.y1) / 2) / 2]);
      });
      const aims = pts.map(toC).map((c) => ({ client: c, p: L.picPt(c[0], c[1]), tags: L.aim(c[0], c[1]) }));
      const rects = [], hs = boxes.filter((b) => b.k === 'h');
      if (ss.length > 3) rects.push([ss[0].x0 - 5, ss[0].y0 - 5, ss[3].x1 + 5, ss[3].y1 + 5]);
      if (ss.length) rects.push([ss[0].x0 + 2, ss[0].y0 + 2, ss[0].x0 + 8, ss[0].y0 + 8]);
      hs.slice(0, 3).forEach((h) => rects.push([h.x0 + 1, h.y0 + 1, h.x1 - 1, h.y1 - 1]));
      rects.push([g.R.bb.x0 - 50, g.R.bb.y0 - 50, g.R.bb.x1 + 50, g.R.bb.y1 + 50], [g.R.bb.x1 + 100, g.R.bb.y1 + 100, g.R.bb.x1 + 200, g.R.bb.y1 + 200]);
      const picks = rects.map((r) => { const a = toC([r[0], r[1]]), b = toC([r[2], r[3]]), d = { x: b[0], y: b[1], x1: a[0], y1: a[1] };
        return { client: [d.x, d.y, d.x1, d.y1], a: L.picPt(Math.min(d.x, d.x1), Math.min(d.y, d.y1)), b: L.picPt(Math.max(d.x, d.x1), Math.max(d.y, d.y1)), pick: plain(L.boxPick(d)) }; });
      out.push({ start: s.q, stage: [P.env.W, P.env.H], cam: plain(cam), boxes, aims, picks });
    }
    return write('aim', { near: 26, reach: 52, states: out });
  },
  // the views: setLevel, wider, zoomIn (fed the aim it gets), a click on the picture, the keys; from five start states
  views() {
    const P = page({ query: '?paused&t=03:29' }), L = P.L, D = P.D;
    P.dom.document.getElementById('sheet').hidden = true; P.dom.document.getElementById('jump').hidden = true;
    L.set('jump', true); L.render();
    const g0 = L.get(), cam = g0.curCam, ss = g0.R.boxes.filter((b) => b.k === 's'), byTag = (t) => ss.filter((b) => b.tag === t)[0];
    const ctr = (b) => b ? [((b.x0 + b.x1) / 2) * cam.s + cam.tx, ((b.y0 + b.y1) / 2) * cam.s + cam.ty] : [-1e6, -1e6];
    const two = (a, b) => { const p = ctr(a), q = ctr(b); return [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2]; };
    const starts = [{ level: 0 }, { level: 1 }, { level: 2, open: 'BR1' }, { level: 2, open: 'BR1', group: ['BR1', 'BR2'] }, { level: 3, open: 'BR1', sel: 'doc:briefs' }, { level: 2, open: 'BR1', page: 'history' }];
    const acts = [['setLevel', 0], ['setLevel', 1], ['setLevel', 2], ['setLevel', 3], ['setLevel', 2, 'BR4'], ['setLevel', 3, 'T7'], ['setLevel', 2, ['BR1', 'BR2']], ['setLevel', 2, ['BR1', 'ZZZ']], ['setLevel', 2, 'ZZZ'],
      ['wider'], ['zoomIn', null], ['zoomIn', ctr(byTag('BR1'))], ['zoomIn', ctr(byTag('UX'))], ['zoomIn', two(byTag('HAP'), byTag('UX'))], ['zoomIn', [-1e6, -1e6]],
      ['click', 'hooks'], ['click', 's:BR1'], ['click', 's:UX'], ['click', 't:' + at(D, 2, 0)], ['click', 'f:doc:briefs'], ['click', 'unfold'],
      ['key', 'Escape'], ['key', '-'], ['key', 'Backspace'], ['key', '+'], ['key', ' '], ['key', 'ArrowRight'], ['key', 'ArrowLeft'], ['drop', ['BR1', 'HAP', 'UX']], ['drop', ['UX']], ['drop', []]];
    const cases = [];
    for (const s of starts) for (const a of acts) {
      for (const k of ['level', 'open', 'sel', 'group', 'page']) L.set(k, s[k] === undefined ? (k === 'group' ? [] : k === 'page' ? 'now' : k === 'level' ? 0 : '') : s[k]);
      L.set('m', at(D, 3, 29)); L.set('unfold', false); L.set('playing', false); L.set('saved', null); L.set('R', g0.R); L.set('curCam', cam); L.set('mouse', null);
      P.dom.document.getElementById('toast').innerHTML = ''; P.env.wall += 10000;
      const before = viewOf(L.get()); let aimed = null;
      if (a[0] === 'setLevel') L.setLevel(a[1], a[2] === undefined ? '' : a[2]);
      else if (a[0] === 'wider') L.wider();
      else if (a[0] === 'zoomIn') { aimed = a[1] ? L.aim(a[1][0], a[1][1]) : null; L.zoomIn(a[1]); }
      else if (a[0] === 'click') P.fire('pic', 'click', { target: { getAttribute: (k) => (k === 'data-k' || k === 'data-a' ? a[1] : null), parentNode: null, closest: () => null } });
      else if (a[0] === 'key') P.fire('document', 'keydown', { key: a[1] });
      else if (a[0] === 'drop') { if (a[1].length > 1) L.setLevel(2, a[1]); else if (a[1].length) L.setLevel(2, a[1][0]); }
      const t = P.toast(), said = /Click a session/.test(t) ? 'ask_pick' : /Point at/.test(t) ? 'hint' : t ? 'toast' : '';
      cases.push({ before, act: a[0], arg: a[1] === undefined ? null : a[1], tag: a[2] === undefined ? null : a[2], aimed, after: viewOf(L.get()), said });
    }
    return write('views', { sessions: sessionsIn(D).map((s) => ({ tag: s.tag, start: s.start })), t0: D.replayStart, t1: D.replayEnd, cases });
  },
  // the jump list: jumpItems, sessionUsing, jumpGo
  jump() {
    const P = page({ query: '?paused&t=03:29' }), L = P.L, D = P.D, items = [], using = [], go = [];
    P.dom.document.getElementById('jump').hidden = true;
    for (const [hh, mm] of [[0, 5], [3, 29]]) {
      L.set('m', at(D, hh, mm));
      for (const q of ['', 'br', 'tier', 'board', 'hook', 'zzz', 'BR1', ' ux ', 'é']) items.push({ m: at(D, hh, mm), q, items: plain(L.jumpItems(q)) });
      for (const open of ['', 'BR1']) { L.set('open', open); for (const p of D.parts) if (P.sb.partHasFile(p)) using.push({ m: at(D, hh, mm), open, pid: p.id, tag: L.sessionUsing(p.id) }); }
    }
    L.set('m', at(D, 3, 29));
    for (const q of ['tier', 'board', 'br4', 'lookup']) for (const it of L.jumpItems(q).slice(0, 2)) {
      L.set('level', 0); L.set('open', ''); L.set('sel', ''); L.set('group', []); L.set('flash', null); P.dom.document.getElementById('toast').innerHTML = '';
      L.jumpGo(it); const g = L.get();
      go.push({ item: plain(it), level: g.level, open: g.open, sel: g.sel, flash: g.flash ? g.flash.id : null, toast: P.toast() });
    }
    return write('jump', { sessions: sessionsIn(D), parts: partsIn(D, P), rw: P.X.rw, items, using, go });
  },
  // the clock: step() over frames at three speeds, the end of the replay, the play button, the keys, the pages, playFrom
  clock() {
    const runs = [];
    const frames = (P, n, gaps) => { const L = P.L, out = []; let ts = 1000;
      for (let i = 0; i < n; i++) { ts += gaps[i % gaps.length]; const v = L.get().version; L.step(ts); const g = L.get(); out.push({ ts, m: g.m, playing: g.playing, render: g.version !== v }); } return out; };
    for (const [q, n, gaps, setM] of [['?t=03:29&speed=10', 90, [16.7, 16.6, 16.7, 500]], ['?t=03:29&speed=60', 60, [16.7, 33.3]], ['?t=03:29&speed=1', 40, [16.7]], ['?paused&t=03:29&speed=10', 20, [16.7]], ['?t=03:29&speed=60', 40, [16.7, 100, 250], 'end']]) {
      const P = page({ query: q }), D = P.D;
      if (setM === 'end') P.L.set('m', D.replayEnd - 0.05);
      const g = P.L.get(); runs.push({ start: q, m0: g.m, t0: g.T0, t1: g.T1, speed: g.speed, playing0: g.playing, frames: frames(P, n, gaps) });
    }
    const P = page({ query: '?paused&t=03:29&speed=10' }), L = P.L, D = P.D, acts = [];
    P.dom.document.getElementById('sheet').hidden = true; P.dom.document.getElementById('jump').hidden = true;
    const rec = (what, f) => { const b = viewOf(L.get()); f(); const g = L.get(); acts.push({ what, before: b, after: viewOf(g), saved: g.saved && plain(g.saved), follow: g.follow }); };
    rec('play at end', () => { L.set('m', D.replayEnd); P.fire('play', 'click', {}); });
    rec('play', () => P.fire('play', 'click', {}));
    rec('space', () => P.fire('document', 'keydown', { key: ' ' }));
    rec('right at end', () => P.fire('document', 'keydown', { key: 'ArrowRight' }));
    rec('left', () => P.fire('document', 'keydown', { key: 'ArrowLeft' }));
    rec('left at start', () => { L.set('m', D.replayStart + 0.5); P.fire('document', 'keydown', { key: 'ArrowLeft' }); });
    rec('history', () => { L.set('m', at(D, 3, 29)); L.set('speed', 60); L.setPage('history'); });
    rec('now', () => L.setPage('now'));
    rec('now again', () => L.setPage('now'));
    rec('playFrom early', () => { L.setSpeed(1); L.playFrom(D.replayStart - 30); });
    rec('playFrom late', () => { L.setPage('now'); L.setSpeed(60); L.playFrom(D.replayEnd + 30); });
    rec('speed 1', () => L.setSpeed(1));
    return write('clock', { hook_times_from: 'calls.json input (expand of the hook events)', max_dt: 100, runs, acts });
  },
  // the arrows of one frame: flights in the air and landed, result labels and their places, the counts on hooks, the flash ring
  arrows() {
    const states = [];
    // windows with calls in them: BR2's refusal at 03:27 (R-004), and the busiest minute of the day at 60x
    for (const [q, from, flashAt] of [['?paused&level=1&speed=10', 3 * 60 + 26.8], ['?paused&speed=10', 3 * 60 + 26.8], ['?paused&level=2&open=BR2&speed=10', 3 * 60 + 26.8], ['?paused&t=03:24&level=3&open=BR1&speed=10', 3 * 60 + 24], ['?paused&level=1&speed=60', 'busiest', 1]]) {
      const P = page({ query: q }), L = P.L, D = P.D, fl0 = L.get().SCH_H.flights;
      let m0 = D.replayStart + (from === 'busiest' ? 0 : from);
      if (from === 'busiest') { let best = -1; fl0.forEach((f, i) => { let n = 0; while (fl0[i + n] && fl0[i + n].t < f.t + 1) n++; if (n > best) { best = n; m0 = f.t - 0.2; } }); }
      L.set('m', m0); L.set('jump', true); L.render(); L.set('hideUntil', 0);
      const g = L.get(), R = g.R, frames = [];
      let recs = [];
      P.sb.__keyed = (store, id, html) => { const r = { store, id, html, opacity: null, pl: {}, hd: {}, dot: {} }; recs.push(r);
        const node = (o) => ({ setAttribute: (k, v) => { o[k] = String(v); } });
        const dot = node(r.dot), hd = Object.assign(node(r.hd), { nextSibling: dot }), pl = Object.assign(node(r.pl), { nextSibling: hd });
        return { firstChild: pl, style: { set opacity(v) { r.opacity = +v; }, get opacity() { return r.opacity; } } }; };
      const hookIds = Object.keys(R.anchors.hook);
      for (let i = 0; i < 70; i++) {
        const m = m0 + i * 0.0125; L.set('m', m);
        const fl = flashAt && hookIds.length ? { id: hookIds[0], until: P.env.wall + 300 } : null; L.set('flash', fl);
        recs = []; L.drawArrows();
        frames.push({ m, flash: fl && { id: fl.id, left_ms: 300 }, arrows: recs.filter((r) => r.store === 'live').map((r) => ({ id: r.id, points: r.pl.points, stroke: r.pl.stroke, width: +r.pl['stroke-width'], head: r.hd.transform, dot: [+r.dot.cx, +r.dot.cy], opacity: r.opacity })),
          tops: recs.filter((r) => r.store === 'tops').map((r) => ({ id: r.id, opacity: r.opacity, rects: [...r.html.matchAll(/<rect ([^>]*)\/>/g)].map((x) => Object.fromEntries([...x[1].matchAll(/([\w-]+)="([^"]*)"/g)].map((y) => [y[1], y[2]]))),
            text: (/<text[^>]*>([^<]*)<\/text>/.exec(r.html) || [])[1] || null, mark: (/<(path|circle|g)\b/.exec(r.html.replace(/^<rect[^>]*\/>/, '')) || [])[1] || null })) });
      }
      states.push({ start: q, m0, level: g.level, speed: g.speed, rate: g.rate, anchors: plain(R.anchors), boxes: plain(R.boxes), keep: plain(R.keep || []), bb: plain(R.bb), frames });
    }
    return write('arrows', { travel_ms: 900, hold_ms: 1700, fade_ms: 500, schedules_from: 'calls.json expected.schedules (the speed of each state)', states });
  },
};

const want = process.argv[2] || '';
const names = want === 'all' ? Object.keys(GROUPS) : [want];
if (!names.every((n) => GROUPS[n])) { console.error('usage: node oracles.cjs <' + Object.keys(GROUPS).join('|') + '|all>'); process.exit(2); }
for (const n of names) { const t = Date.now(), f = GROUPS[n](); console.log(n, require('fs').statSync(f).size, 'bytes', Date.now() - t, 'ms'); }
