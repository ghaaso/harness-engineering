// Oracle of the first-page cases (fp-B3, see fp-common.mjs for what the facts carry and what they cannot): `node fp.mjs`
// writes expected/fp-input.json (what the Rust layout reads: the day with the facts in it, per layout the configuration
// with its callbacks evaluated, and the facts as crates/truth's Known) and expected/fp-<group>.json for the five groups
// whose cases change with the starter and the status (tree, cards, lines, whole, group), picked as tree.mjs, cards.mjs,
// lines.mjs, whole.mjs and group.mjs pick. The round8 cases (input.json, <group>.json) stay as they are: none is deleted
// (FM-02); a test of the new tree reads these files beside them. The layouts: the oracle's minute; levels 0 to 3, open on
// the first session that waits for him; Now and History; 1913 and 816 px; and level 2 with a group (the waiting session and
// its starter, the two first waiting sessions) at 1913, 1190 and 816 px.
import fs from 'node:fs';
import path from 'node:path';
import { OUT } from './common.mjs';
import { fpDay, approx, links, inn, normal, layoutPicture, ORACLE_DIR } from './fp-common.mjs';

const F = fpDay(), D = F.D, now = F.now;
const short = (id) => String(id).slice(0, 8);
const pageBy = new Map(F.page.sessions.map((s) => [short(s.id), s]));
const st0 = D.stateAt(now), tagOf = (id) => D.sessionById[id].tag;
const waiting = st0.sessions.filter((x) => x.state === 'waiting').map((x) => x.id);
if (!waiting.length) throw new Error('no session waits for him at the oracle\'s minute');
const open = tagOf(waiting[0]), par = D.sessionById[waiting[0]].parent;
// groups: the waiting session with its starter, or else with the first session on show it started, or else with the first
// other session on show; and the same with the next two sessions on show
const others = st0.sessions.filter((x) => x.id !== waiting[0]).map((x) => x.id);
const kid = others.find((id) => D.sessionById[id].parent === waiting[0]);
const mate = par && D.sessionById[par] ? par : kid || others[0];
const groups = [[waiting[0], mate], [waiting[0]].concat(others.filter((id) => id !== mate).slice(0, 2))].map((g) => g.filter(Boolean).map(tagOf)).filter((g) => g.length >= 2);
// what today's stateAt lists at that minute against the oracle: sessions the oracle has as running that today's rule drops
const live = new Set(st0.sessions.map((x) => short(x.id)));
const dropped = F.page.sessions.filter((s) => s.status.how !== 'not known' && ['working', 'waits for you', 'quiet'].includes(s.status.value) && !live.has(short(s.id))).map((s) => s.id);

const runs = [];
for (const history of [false, true]) for (const maxW of [1913, 816]) for (const level of [0, 1, 2, 3]) runs.push({ history, maxW, level, open, group: null });
for (const g of groups) for (const history of [false, true]) for (const maxW of [1913, 1190, 816]) runs.push({ history, maxW, level: 2, open: g[0], group: g });
const fails = {}; D.events.forEach((e) => { if (e.result === 'failed') (fails[e.session] = fails[e.session] || []).push(e); });
const cfgOf = (r) => ({ now, level: r.level, open: r.open, group: r.group, history: r.history, maxW: r.maxW, mem: {}, hookPass: () => ['hook:window-ceiling'],
  filesOf: () => [{ part: 'doc:briefs', last: now - 2 }, { part: 'script:lookup', last: now - 60 }], fired: () => true,
  failedEarlier: (sid) => (fails[sid] || []).filter((e) => e.t <= now).map((e) => e.part), rw: () => undefined, links: { out: links, inn }, sel: r.level === 3 ? 'doc:briefs' : '' });
const layouts = runs.map((run, i) => { const cfg = cfgOf(run); return { i, run: [run.history, run.maxW, run.level, run.open, run.group], cfg, out: normal(layoutPicture(D, cfg, approx)) }; });

// fp-input.json, in input.json's shape, with the facts beside it
const pairs = (o) => Object.keys(o || {}).map((k) => [k, o[k]]);
const hookIds = Object.keys(D.partById).filter((k) => k.indexOf('hook:') === 0);
const day = { wkDay: 1440, dayNames: [...new Set(D.sessions.map((s) => Math.floor(s.start / 1440)).concat([Math.floor(now / 1440)]))].sort((a, b) => a - b).map((d) => [d, D.dayName(d * 1440)]),
  sessions: D.sessions.map((s) => ({ id: s.id, tag: s.tag, name: s.name, start: s.start, end: s.end === undefined ? null : s.end, parent: s.parent || null, segs: s.segs,
    helpers: s.helpers.map((h) => ({ id: h.id, kind: h.kind, model: h.model, start: h.start, end: h.end, parts: h.parts })), waits: s.waits.map((w) => [w[0], w[1], String(w[2] || '')]) })),
  parts: Object.fromEntries(Object.keys(D.partById).map((k) => { const p = D.partById[k]; return [k, { name: p.name, group: p.group || '', file: p.file === undefined ? null : p.file, dummy: !!p.dummy }]; })),
  away: ((D.owner && D.owner.away) || []).map((a) => ({ left: a.left, back: a.back })) };
const ls = layouts.map(({ cfg }) => {
  const st = D.stateAt(cfg.now);
  return { cfg: { now: cfg.now, level: cfg.level, open: cfg.open, group: cfg.group, history: cfg.history, maxW: cfg.maxW, sel: cfg.sel, unfold: false,
    hookPass: Object.fromEntries(D.sessions.map((s) => [s.id, cfg.hookPass(s.id)])), fired: Object.fromEntries(hookIds.map((h) => [h, !!cfg.fired(h)])),
    failedEarlier: Object.fromEntries(D.sessions.map((s) => [s.id, cfg.failedEarlier(s.id)])), filesOf: cfg.filesOf(null) },
    state: { clock: st.clock, day: st.day, counts: { working: st.counts.working, helpers: st.counts.helpers }, marks: st.marks.map((k) => ({ tag: k.tag, part: k.part, result: k.result })),
      sessions: st.sessions.map((x) => ({ id: x.id, tag: x.tag, state: x.state, step: x.step || '', wait: x.wait ? { from: x.wait.from, report: String(x.wait.report) } : null,
        helpersRunning: x.helpersRunning.map(() => 0), helpersDone: x.helpersDone || 0, marks: x.marks.map((k) => ({ tag: k.tag || '', part: k.part, result: k.result })), stopped: !!x.stopped, since: x.since === undefined ? null : x.since })) } };
});
const facts = D.sessions.map((s) => { const k = pageBy.get(short(s.id)); return { id: s.id, tag: s.tag, starter: k.starter, status: k.status, tookOverFrom: k.tookOverFrom }; });
fs.writeFileSync(path.join(OUT, 'fp-input.json'), JSON.stringify({ oracle: ORACLE_DIR, asOf: F.page.asOf, now, joined: F.joined, unheld: F.unheld, notOnShow: F.notOnShow,
  noWaitRecord: F.noWaitRecord(), droppedByTodaysRule: dropped, files: { links: { out: links, inn }, rw: [] }, day, layouts: ls, facts }));

// the five groups, picked as their own scripts pick (common.mjs writeGroup)
const at = (o, p) => { const [route, filt] = p.split('|'); let v = route.split('.').reduce((a, k) => (a == null ? a : a[k]), o); if (filt && Array.isArray(v)) { const [fk, fv] = filt.split('='); v = v.filter((e) => String(e[fk]) === fv); } return v === undefined ? null : v; };
const focus = (L) => L.out.header && L.out.header.focus;
const PICK = {
  tree: (L) => ({ prefixes: focus(L) ? undefined : ['tm:', 'aw:', 'band:', 'bandt:'], fields: ['header.rails', 'header.tags'] }),
  cards: (L) => ({ prefixes: focus(L) ? ['s:', 'op:', 'tm:'] : ['s:', 'op:'], fields: ['boxes|k=s'] }),
  lines: (L) => ({ prefixes: ['you'], lines: L.cfg.level === 3 || (L.cfg.level === 2 && focus(L)) ? 'prefix' : 'full' }),
  whole: () => ({ prefixes: ['*'], fields: ['bb', 'anchors', 'boxes', 'keep', 'header'], lines: 'full', over: true }),
  group: (L) => (L.cfg.level === 2 && L.out.header && L.out.header.group ? { prefixes: ['lab:rel', 'lab:helpers', 'hg:', 'lab:parts', 'p:'], fields: ['header.rel'] } : null),
};
for (const group of Object.keys(PICK)) {
  const out = [];
  for (const L of layouts) {
    const s = PICK[group](L); if (!s) continue;
    const e = { i: L.i, missing: L.out.missing };
    if (!L.out.missing) {
      if (s.prefixes) e.nodes = { prefixes: s.prefixes, items: L.out.nodes.filter((n) => s.prefixes.some((p) => p === '*' || n.k === p || (p.endsWith(':') && n.k.indexOf(p) === 0))) };
      if (s.fields) e.fields = Object.fromEntries(s.fields.map((p) => [p, at(L.out, p)]));
      if (s.lines) e.lines = { mode: s.lines, items: L.out.lines };
      if (s.over) e.over = { items: L.out.over };
    }
    out.push(e);
  }
  fs.writeFileSync(path.join(OUT, 'fp-' + group + '.json'), JSON.stringify({ group, input: 'fp-input.json', layouts: out }));
  console.log('fp-' + group + ':', out.length, 'layouts');
}
console.log('sessions', D.sessions.length, 'joined', F.joined.length, 'unheld', F.unheld.length, 'notOnShow', F.notOnShow.length, 'noWaitRecord', F.noWaitRecord().length, 'dropped by today\'s rule', dropped.length, 'open', open, 'groups', JSON.stringify(groups));
