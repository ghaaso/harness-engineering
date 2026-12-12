// The kit's commit-point machine, checked (P2b, 1 December 2026). Node, no packages.
// Usage: node check-machine.mjs            (prints one line per case and property, then ALL PASS or FAILED)
//        node check-machine.mjs --trace X  (prints the named history X step by step, for debugging)
// Every transition is driven by the rows of transitions.json: an event goes to an object, the first row of its
// (object, state, event) cell whose guard holds fires, its actions run, its state is set. The guards and actions are
// the small functions below; the world (which change fixes or breaks which test, text conflicts, P3's overlap answer)
// is an instance; the oracle judges every head decision against one-at-a-time testing on that world.
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = dirname(fileURLToPath(import.meta.url));
const T = JSON.parse(readFileSync(join(HERE, 'transitions.json'), 'utf8'));
const lines = []; let failedAny = false;
const say = (ok, id, words) => { lines.push(`${ok ? 'PASS' : 'FAIL'} ${id} ${words}`); if (!ok) failedAny = true; };

// ---------------------------------------------------------------- the table, indexed; totality and static checks
const STATES = Object.fromEntries(Object.entries(T.objects).map(([k, v]) => [k, v.states]));
const IDX = new Map();
for (const r of T.rows) for (const s of (r.from === '*' ? STATES[r.obj] : r.from)) {
  const k = `${r.obj}|${s}|${r.on}`; if (!IDX.has(k)) IDX.set(k, []); IDX.get(k).push(r);
}
const tableFaults = [];
let cells = 0;
for (const [obj, evs] of Object.entries(T.addressed)) for (const s of STATES[obj]) for (const e of evs) {
  cells++; const rs = IDX.get(`${obj}|${s}|${e}`) || [];
  if (!rs.length || rs[rs.length - 1].if !== 'always') tableFaults.push(`${obj}|${s}|${e} has no final 'always' row`);
}
for (const r of T.rows) {
  if (!STATES[r.obj]) tableFaults.push(`${r.id}: unknown object`);
  if (!T.addressed[r.obj]?.includes(r.on)) tableFaults.push(`${r.id}: event ${r.on} not addressed to ${r.obj}`);
  for (const s of (r.from === '*' ? [] : r.from)) if (!STATES[r.obj].includes(s)) tableFaults.push(`${r.id}: state ${s}`);
  if (r.to !== '=' && !STATES[r.obj].includes(r.to)) tableFaults.push(`${r.id}: target ${r.to}`);
}

// ---------------------------------------------------------------- small set helpers on trees (sorted change ids)
const key = (tr) => (tr.length ? tr.join('+') : 'M0');
const uni = (a, b) => [...new Set([...a, ...b])].sort();
const sub = (a, b) => a.every((x) => b.includes(x));
const minus = (a, b) => a.filter((x) => !b.includes(x));
const itemOf = (c) => c.replace(/\d+$/, '');
const clone = (x) => JSON.parse(JSON.stringify(x));
function canon(x) {
  if (Array.isArray(x)) return '[' + x.map(canon).join(',') + ']';
  if (x && typeof x === 'object') return '{' + Object.keys(x).sort().map((k) => k + ':' + canon(x[k])).join(',') + '}';
  return JSON.stringify(x);
}
function h64(s) {
  let a = 0x811c9dc5, b = 0x9747b28c;
  for (let i = 0; i < s.length; i++) { const c = s.charCodeAt(i); a = Math.imul(a ^ c, 16777619); b = Math.imul(b ^ c, 0x5bd1e995); b ^= b >>> 15; }
  return (a >>> 0).toString(36) + '.' + (b >>> 0).toString(36);
}

// ---------------------------------------------------------------- the world: what a test does on a tree
function wv(I, tree, t) {
  const d = I.tests[t];
  if (d.newBy && !tree.some((c) => itemOf(c) === d.newBy)) return 'absent';
  let v = d.newBy ? 'f' : d.base;
  const ch = (c) => I.changes[c] || {};
  if (tree.some((c) => (ch(c).fix || []).includes(t))) v = 'p';
  if (v === 'p' && tree.some((c) => (ch(c).flk || []).includes(t))) v = 'x';
  if (tree.some((c) => (ch(c).brk || []).includes(t))) v = 'f';
  for (const [a, b, tt] of I.clash || []) if (tt === t && tree.includes(a) && tree.includes(b)) v = 'f';
  return v;
}
function outcomes(I, tree) {
  let outs = [{}];
  for (const t of Object.keys(I.tests).sort()) {
    const v = wv(I, tree, t); if (v === 'absent') continue;
    const vs = v === 'x' ? ['p', 'f'] : [v];
    outs = outs.flatMap((o) => vs.map((x) => ({ ...o, [t]: x })));
  }
  return outs;
}
const flakyOn = (I, tree) => Object.keys(I.tests).filter((t) => wv(I, tree, t) === 'x');
const conflicts = (I, c, set) => set.some((d) => (I.conflict || []).some(([x, y]) => (x === c && y === d) || (x === d && y === c)));
const ov = (I, c, d) => (I.overlap || {})[`${c}|${d}`] || (I.overlap || {})[`${d}|${c}`] || 'no';
const ownerTree = (S) => (S.job.ownerMoved ? ['I0'] : []);

// ---------------------------------------------------------------- the account
const inflight = (S) => S.sess.reduce((x, s) => x + s.curW, 0) + S.queue.reduce((x, e) => x + e.w, 0);
const openRes = (S) => S.sess.reduce((x, s) => x + s.ir + s.cc, 0) + S.queue.reduce((x, e) => x + e.rs, 0) + S.acct.planRes;
const balance = (S, I) => I.alpha * S.acct.U + I.E - S.acct.charged - inflight(S) - openRes(S);
const spend = (S) => S.acct.U + S.acct.charged + inflight(S);

// ---------------------------------------------------------------- state and engine
function initState(I) {
  const items = {};
  for (const x of I.initial) items[x] = { st: 'ready', own: 0, ver: 0, price: I.r0, steps: 0 };
  const tests = Object.keys(I.tests);
  const helper = () => ({ st: 'none', gen: 0, cur: null, local: [], ir: 0, cc: 0, curW: 0 });
  return {
    job: { st: 'running', level: I.level ?? 2, tip: [], ownerMoved: false, delivered: false, width: 2, wi: 0, plan: I.text ? 'none' : 'na', g: 0,
      uBeat: 0, capped: false, tipSeen: false, tipProbed: false, tipObs: null, ownerObs: null, rank: [...I.initial], adv: 0,
      stopReq: false, foreignDone: false },
    acct: { st: 'open', U: 0, charged: 0, planRes: 0 },
    sess: [{ st: 'live', gen: 0, cur: null, local: [], ir: 0, cc: 0, curW: 0 }, ...Array.from({ length: I.helpers }, helper)],
    items, queue: [], obs: {}, obl: Object.fromEntries(tests.map((t) => [t, 'none'])),
    runs: I.eagerBase ? [{ id: 'base:M0', kind: 'base', tree: [], st: 'running' }] : [],
  };
}
function getSt(S, obj, ref) {
  switch (obj) {
    case 'job': return S.job.st; case 'session': return S.sess[ref].st; case 'item': return S.items[ref].st;
    case 'entry': return S.queue.find((e) => e.item === ref).st; case 'run': return S.runs.find((r) => r.id === ref).st;
    case 'obligation': return S.obl[ref]; case 'account': return S.acct.st;
  }
}
function setSt(S, obj, ref, st) {
  switch (obj) {
    case 'job': S.job.st = st; break; case 'session': S.sess[ref].st = st; break; case 'item': S.items[ref].st = st; break;
    case 'entry': S.queue.find((e) => e.item === ref).st = st; break; case 'run': S.runs.find((r) => r.id === ref).st = st; break;
    case 'obligation': S.obl[ref] = st; break; case 'account': S.acct.st = st; break;
  }
}
function send(C, obj, ref, ev, args = {}) {
  const st = getSt(C.S, obj, ref);
  const rows = IDX.get(`${obj}|${st}|${ev}`);
  if (!rows) throw new Error(`no cell ${obj}|${st}|${ev}`);
  for (const r of rows) {
    if (!guard(C, r.if, obj, ref, args)) continue;
    C.fired.push(r.id); if (r.unreachable) C.bad.push(`row ${r.id} (${obj} ${ref} ${st} ${ev}) fired`);
    if (r.commit) C.commitRows.push(r.id);
    if (r.to !== '=') setSt(C.S, obj, ref, r.to);
    for (const a of r.do) { if (!ACT[a]) throw new Error(`no action ${a}`); ACT[a](C, ref, args, r); }
    return r;
  }
  throw new Error(`no row fired ${obj}|${st}|${ev}`);
}
function guard(C, expr, obj, ref, args) {
  if (expr === 'always') return true;
  return expr.split('&').every((term) => {
    const neg = term.startsWith('!'); const name = neg ? term.slice(1) : term;
    if (!G[name]) throw new Error(`no guard ${name}`);
    return neg ? !G[name](C, ref, args) : !!G[name](C, ref, args);
  });
}

// the item a fresh helper given this batch claims first (as nextClaimable would, before any of its own landings)
function firstOfBatch(S, I, batch) {
  const done = (p) => ['published', 'met'].includes(S.items[p]?.st);
  return S.job.rank.find((x) => batch.includes(x) && (I.items[x].preds || []).every(done)) ?? null;
}
// claimable: ready, held by the session, every predecessor published or met, or landed by this same session
function nextClaimable(S, I, ref) {
  for (const x of S.job.rank) {
    const it = S.items[x]; if (!it || it.st !== 'ready' || it.own !== ref) continue;
    const ok = (I.items[x].preds || []).every((p) => {
      const ps = S.items[p]; if (!ps) return false;
      if (ps.st === 'published' || ps.st === 'met') return true;
      if (ps.st === 'landed') { const e = S.queue.find((q) => q.item === p); return !!e && e.sess === ref; }
      return false;
    });
    if (ok) return x;
  }
  return null;
}
const ownQueued = (S, ref) => S.queue.filter((e) => e.sess === ref).map((e) => e.ch);
function prefixes(S, I) {
  const out = []; let acc = [...S.job.tip]; let ok = true;
  for (const e of S.queue) {
    if (!ok || !sub(e.base, acc) || conflicts(I, e.ch, minus(acc, e.base))) { out.push(null); ok = false; continue; }
    acc = uni(acc, [e.ch]); out.push(acc);
  }
  return out;
}
// the verdict of a head unit from stored per-test observations, against the current obligations
function judge(C, O, ents) {
  const S = C.S, I = C.I, J = S.job;
  const integ = ents.some((e) => e.item === 'I');
  const newIds = new Set();
  for (const e of ents) {
    const tg = I.items[e.item].targets || { kind: 'none' };
    if (tg.kind === 'tests') { for (const t of tg.ids) if (O[t] !== 'p') return 'fail'; }
    else if (tg.kind === 'new') { for (const t of tg.ids) { if (O[t] !== 'f') return 'fail'; newIds.add(t); } }
  }
  let probe = false, reg = false;
  for (const t of Object.keys(S.obl)) {
    if (newIds.has(t)) continue;
    const ob = S.obl[t], o = O[t];
    if (o === 'p') continue;
    if (ob === 'none') { if (o === 'f' && !J.tipSeen) probe = true; continue; }
    if (ob !== 'passed') continue;
    if (integ && !(J.ownerObs && J.ownerObs[t] === 'p')) continue;
    if (o === undefined) { reg = true; continue; }
    if (J.tipProbed) reg = true; else probe = true;
  }
  return reg ? 'fail' : probe ? 'probe' : 'pass';
}
function headChecks(C, e, P) {
  const S = C.S, I = C.I;
  if (['met', 'closed'].includes(S.items[e.item].st)) return 'open';
  if (!sub(e.base, P)) return 'cascade';
  const delta = minus(P, e.base);
  if (conflicts(I, e.ch, delta)) return 'stale';
  if (delta.some((d) => ov(I, e.ch, d) === 'clash')) return 'clash';
  if (delta.some((d) => ov(I, e.ch, d) !== 'no')) return 'overlap';
  return null;
}
function groupTree(C) {
  const S = C.S, I = C.I;
  if (I.G < 2 || S.queue.length < 2) return null;
  const [e0, e1] = S.queue;
  if (e0.item === 'I' || e1.item === 'I') return null;
  if (headChecks(C, e0, S.job.tip)) return null;
  const T1 = uni(S.job.tip, [e0.ch]);
  if (headChecks(C, e1, T1)) return null;
  return { T1, T2: uni(T1, [e1.ch]) };
}
const head = (S) => S.queue[0];
const ownObs = (S) => S.obs[key(uni(S.job.tip, [head(S).ch]))];

// ---------------------------------------------------------------- guards
const G = {
  planPending: (C) => C.S.job.plan === 'pending',
  admit: (C, r, a) => !!a.admit,
  splitOk: (C, r, a) => {
    const S = C.S, I = C.I, J = S.job;
    const h = S.sess.findIndex((s, i) => i > 0 && s.st === 'none');
    return h > 0 && J.width >= 2 && I.wCeil >= 2 && batches(S, I).some((b) => b.join() === a.batch.join()) &&
      balance(S, I) >= I.rStart + I.cCall + S.items[firstOfBatch(S, I, a.batch)].price;
  },
  widthDrop: (C, r, a) => a.to < 2,
  atCap: (C) => spend(C.S) >= C.I.cap,
  capped: (C) => C.S.job.capped,
  tipObsPending: (C) => !!C.S.job.tipObs,
  headPresent: (C) => C.S.queue.length > 0,
  allDone: (C) => {
    const S = C.S;
    return Object.values(S.items).every((it) => ['published', 'met', 'closed'].includes(it.st)) && !S.queue.length &&
      S.sess.every((s, i) => (i === 0 ? s.cur === null : s.st === 'none')) && S.job.plan !== 'pending';
  },
  quiescent: (C) => {
    const S = C.S;
    return !S.queue.length && !S.runs.length && S.job.plan !== 'pending' &&
      S.sess.every((s, i) => (i === 0 ? s.st !== 'cancelling' && s.cur === null : s.st === 'none'));
  },
  ownerOk: (C) => !C.S.job.ownerMoved || C.S.job.tip.some((c) => itemOf(c) === 'I'),
  quiescentStop: (C) => !C.S.runs.length && C.S.sess.every((s) => s.st === 'none' || s.st === 'ended'),
  hasCur: (C, r) => C.S.sess[r].cur !== null,
  noCur: (C, r) => C.S.sess[r].cur === null,
  curOpen: (C, r) => C.S.items[C.S.sess[r].cur].st === 'claimed',
  isHolder: (C, r) => r === 0,
  isHelper: (C, r) => r > 0,
  endTurn: (C, r, a) => a.reason === 'end_turn',
  canPayStart: (C) => balance(C.S, C.I) >= C.I.rStart,
  canPayExtend: (C, r) => balance(C.S, C.I) >= C.S.items[C.S.sess[r].cur].price,
  canPaySync: (C) => balance(C.S, C.I) >= C.I.rSync,
  canPayClaim: (C, r) => balance(C.S, C.I) >= C.S.items[nextClaimable(C.S, C.I, r)].price,
  behindTip: (C, r) => !sub(C.S.job.tip, C.S.sess[r].local),
  claimable: (C, r) => nextClaimable(C.S, C.I, r) !== null,
  sameGen: (C, r, a) => a.gen === C.S.sess[r].gen,
  isIntegration: (C, r) => r === 'I',
  itemNotOpen: (C) => headChecks(C, head(C.S), C.S.job.tip) === 'open',
  cascade: (C) => headChecks(C, head(C.S), C.S.job.tip) === 'cascade',
  stale: (C) => headChecks(C, head(C.S), C.S.job.tip) === 'stale',
  clash: (C) => headChecks(C, head(C.S), C.S.job.tip) === 'clash',
  overlap: (C) => headChecks(C, head(C.S), C.S.job.tip) === 'overlap',
  rereadAsked: (C) => head(C.S).rr === 'asked',
  rereadGone: (C) => { const e = head(C.S); return e.rr === 'asked' && (e.sess < 0 || C.S.sess[e.sess].st !== 'live' || C.S.sess[e.sess].gen !== e.gen); },
  canReread: (C) => { const e = head(C.S); return e.sess >= 0 && C.S.sess[e.sess].st === 'live' && C.S.sess[e.sess].gen === e.gen && balance(C.S, C.I) >= C.I.rSync; },
  noCheck: (C) => C.S.job.level === 0,
  hasAsked: (C, r) => C.S.queue.some((e) => e.sess === r && e.rr === 'asked'),
  same: (C, r, a) => a.result === 'same',
  needOwnerObs: (C) => head(C.S).item === 'I' && !C.S.job.ownerObs,
  groupPass: (C) => {
    const g = groupTree(C); if (!g || C.S.obs[key(g.T1)]) return false;
    const O = C.S.obs[key(g.T2)]; return !!O && judge(C, O, C.S.queue.slice(0, 2)) === 'pass';
  },
  noOwnObs: (C) => !ownObs(C.S),
  needProbe: (C) => judge(C, ownObs(C.S), [head(C.S)]) === 'probe',
  ownFail: (C) => judge(C, ownObs(C.S), [head(C.S)]) === 'fail',
  vp: (C, r, a) => a.v === 'p',
  srcProbe: (C, r, a) => a.src === 'probe',
  srcIntegrate: (C, r, a) => a.src === 'integrate',
  canPay: (C, r, a) => balance(C.S, C.I) >= a.amount,
};
function batches(S, I) {
  const free = S.job.rank.filter((x) => x !== 'I' && S.items[x]?.st === 'ready' && S.items[x].own === 0);
  const done = (p) => ['published', 'met'].includes(S.items[p]?.st);
  const out = [];
  for (let i = 0; i < free.length; i++) {
    const x = free[i];
    if (!(I.items[x].preds || []).every(done)) continue;
    out.push([x]);
    if ((I.maxBatch ?? 2) < 2) continue;
    for (let j = 0; j < free.length; j++) {
      const y = free[j]; if (y === x) continue;
      if ((I.items[y].preds || []).every((p) => done(p) || p === x) && (j > i || (I.items[y].preds || []).includes(x))) out.push([x, y]);
    }
  }
  return out;
}

// ---------------------------------------------------------------- actions
function reserveAmt(C, amount) { C.resOk = null; send(C, 'account', 0, 'Reserve', { amount }); if (!C.resOk) throw new Error('reservation refused after its guard passed'); }
function toHolder(C, x) { if (C.S.items[x].st === 'ready' || C.S.items[x].st === 'claimed' || C.S.items[x].st === 'landed') send(C, 'item', x, 'Return', { to: 0 }); }
function unclaimedToHolder(C, ref) {
  for (const x of C.S.job.rank) { const it = C.S.items[x]; if (it && it.st === 'ready' && it.own === ref) send(C, 'item', x, 'Return', { to: 0 }); }
}
function logDecision(C, d) { C.decisions.push(d); }
function publishCommon(C, ents, T2) {
  const S = C.S, I = C.I, J = S.job;
  const O = S.obs[key(T2)] || {};
  logDecision(C, { type: 'publish', P: [...J.tip], T: T2, ents: ents.map((e) => ({ ...e })), oblBefore: { ...S.obl },
    tipProbed: J.tipProbed, ownerObs: J.ownerObs ? { ...J.ownerObs } : null, O: { ...O } });
  const src = ents.some((e) => e.item === 'I') ? 'integrate' : 'publish';
  for (const t of Object.keys(O).sort()) send(C, 'obligation', t, 'Absorb', { v: O[t], src });
  J.tip = T2; J.tipSeen = true; J.tipProbed = false; J.tipObs = null;
  for (const e of ents) {
    S.acct.U += e.w;
    if (S.items[e.item].st === 'landed') send(C, 'item', e.item, 'Publish');
    S.queue = S.queue.filter((q) => q !== S.queue.find((z) => z.item === e.item));
  }
  // an item whose test targets all pass on the published tip is met (closed as done), here and only here
  for (const x of Object.keys(S.items).sort()) {
    const it = S.items[x], tg = I.items[x].targets || { kind: 'none' };
    if (!['ready', 'claimed', 'landed'].includes(it.st) || tg.kind !== 'tests' || !tg.ids.length) continue;
    if (!tg.ids.every((t) => S.obl[t] === 'passed')) continue;
    if (it.st === 'landed') send(C, 'entry', x, 'Discard');
    send(C, 'item', x, 'Meet');
  }
}
const ACT = {
  // job
  stopAll: (C) => {
    const S = C.S; S.job.stopReq = true;
    S.sess.forEach((s, i) => { if (s.st === 'live') send(C, 'session', i, 'Cancel'); });
    for (const r of [...S.runs]) if (r.st === 'running') send(C, 'run', r.id, 'Cancel');
    if (S.job.plan === 'pending') { S.job.plan = 'cancelled'; S.acct.charged += S.acct.planRes; S.acct.planRes = 0; }
  },
  ownerMove: (C) => { C.S.job.ownerMoved = true; C.S.job.foreignDone = true; C.S.job.ownerObs = null; },
  addIntegration: (C) => {
    const S = C.S;
    S.items.I = { st: 'ready', own: 0, ver: 1, price: C.I.r0, steps: 0 };
    if (!S.job.rank.includes('I')) S.job.rank.push('I');
    S.queue.push({ st: 'queued', item: 'I', ch: 'I0', base: [...S.job.tip], sess: -1, gen: 0, w: 0, rr: 'none', rs: 0 });
    send(C, 'item', 'I', 'Commit');
  },
  planAdmit: (C) => {
    const S = C.S; S.job.plan = 'admitted'; S.acct.charged += S.acct.planRes; S.acct.planRes = 0;
    for (const x of C.I.planItems) { S.items[x] = { st: 'ready', own: 0, ver: 0, price: C.I.r0, steps: 0 }; S.job.rank.push(x); }
  },
  planRefuse: (C) => { const S = C.S; S.job.plan = 'none'; S.job.g += 1; S.job.uBeat = 0; S.acct.charged += S.acct.planRes; S.acct.planRes = 0; },
  startHelper: (C, r, a) => { const h = C.S.sess.findIndex((s, i) => i > 0 && s.st === 'none'); send(C, 'session', h, 'Start', { batch: a.batch }); },
  applyAdvice: (C, r, a) => {
    const S = C.S; S.job.adv += 1;
    if (a.kind === 'order') { S.job.rank = [...S.job.rank].reverse(); return; }
    const h = S.sess.findIndex((s, i) => i > 0 && s.st === 'live');
    if (h < 0) return;
    const x = S.job.rank.find((y) => y !== 'I' && S.items[y]?.st === 'ready');
    if (x) send(C, 'item', x, 'Return', { to: S.items[x].own === 0 ? h : 0 });
  },
  setWidth: (C, r, a) => { C.S.job.width = a.to; C.S.job.wi += 1; },
  takeBackHelpers: (C) => { C.S.sess.forEach((s, i) => { if (i > 0 && s.st === 'live') send(C, 'session', i, 'Cancel'); }); },
  capClose: (C) => {
    const S = C.S; S.job.capped = true;
    S.sess.forEach((s, i) => { if (s.st === 'live') send(C, 'session', i, 'Cancel'); });
    if (S.job.plan === 'pending') { S.job.plan = 'cancelled'; S.acct.charged += S.acct.planRes; S.acct.planRes = 0; }
  },
  absorbTipObs: (C) => {
    const J = C.S.job, o = J.tipObs; J.tipObs = null;
    for (const t of Object.keys(o.res).sort()) send(C, 'obligation', t, 'Absorb', { v: o.res[t], src: 'probe' });
    J.tipSeen = true; J.tipProbed = J.tipProbed || o.probe;
  },
  stepHead: (C) => send(C, 'entry', head(C.S).item, 'HeadStep'),
  closeDependents: (C) => {
    const S = C.S, I = C.I; let again = true;
    while (again) {
      again = false;
      for (const x of Object.keys(S.items).sort()) {
        const it = S.items[x];
        if (!['ready', 'claimed', 'landed'].includes(it.st)) continue;
        if ((I.items[x].preds || []).some((p) => S.items[p]?.st === 'closed')) { send(C, 'item', x, 'PredClosed'); again = true; }
      }
    }
  },
  holderTakeBack: (C) => {
    const S = C.S, I = C.I, h = S.sess[0];
    if (h.st !== 'live' || h.cur !== null || nextClaimable(S, I, 0) || S.job.width < 1) return;
    const done = (p) => ['published', 'met'].includes(S.items[p]?.st);
    const x = S.job.rank.find((y) => S.items[y]?.st === 'ready' && S.items[y].own > 0 && (I.items[y].preds || []).every(done));
    if (x) send(C, 'item', x, 'Return', { to: 0 });
  },
  claims: (C) => {
    C.S.sess.forEach((s, i) => { if (s.st === 'live' && s.cur === null && C.S.job.width >= (i === 0 ? 1 : 2)) send(C, 'session', i, 'Claim'); });
  },
  helperExit: (C) => {
    C.S.sess.forEach((s, i) => { if (i > 0 && s.st === 'live' && s.cur === null && !nextClaimable(C.S, C.I, i)) send(C, 'session', i, 'Exit'); });
  },
  planBeat: (C) => {
    const S = C.S, I = C.I, J = S.job;
    if (!I.text || J.plan !== 'none') return;
    const due = (I.planAtStart && J.g === 0) || J.uBeat * I.alpha >= 2 ** J.g * I.rPlan;
    if (!due || balance(S, I) < I.rPlan) return;
    reserveAmt(C, I.rPlan); S.acct.planRes = I.rPlan; J.plan = 'pending';
  },
  runs: (C) => {
    const S = C.S, I = C.I, J = S.job;
    const pref = prefixes(S, I), n = J.level === 0 ? 0 : S.queue.length, need = [];
    const mk = (kind, tree) => ({ id: `${kind}:${key(tree)}`, kind, tree: [...tree] });
    if (n) {
      const e0 = S.queue[0];
      if (e0.item === 'I' && !J.ownerObs) need.push(mk('owner', ownerTree(S)));
      let wantProbe = false;
      if (pref[0] && S.obs[key(pref[0])] && judge(C, S.obs[key(pref[0])], [e0]) === 'probe') wantProbe = true;
      const g = groupTree(C);
      if (g && S.obs[key(g.T2)] && judge(C, S.obs[key(g.T2)], S.queue.slice(0, 2)) === 'probe') wantProbe = true;
      if (wantProbe && !J.tipObs) need.push(mk('probe', J.tip));
      const order = [];
      if (I.G >= 2) { const w = Math.min(I.G, n); for (let k = w - 1; k >= 0; k--) order.push(k); for (let k = w; k < n; k++) order.push(k); }
      else for (let k = 0; k < n; k++) order.push(k);
      for (const k of order) if (pref[k] && !S.obs[key(pref[k])]) need.push(mk('check', pref[k]));
    }
    const needIds = new Set(need.map((r) => r.id));
    const prefKeys = new Set(pref.filter(Boolean).map(key));
    for (const r of [...S.runs]) {
      if (r.st !== 'running') continue;
      let keep = needIds.has(r.id);
      if (r.kind === 'check' && prefKeys.has(key(r.tree))) keep = true;
      if ((r.kind === 'base' || r.kind === 'probe') && key(r.tree) === key(J.tip) && (J.st === 'running' || n > 0)) keep = true;
      if (r.kind === 'owner' && n > 0 && S.queue[0].item === 'I' && key(r.tree) === key(ownerTree(S))) keep = true;
      if (!keep) send(C, 'run', r.id, 'Cancel');
    }
    for (const k of Object.keys(S.obs)) if (!prefKeys.has(k)) delete S.obs[k];
    let busy = S.runs.length;
    for (const r of need) { if (busy >= I.c) break; if (S.runs.some((x) => x.id === r.id)) continue; S.runs.push({ ...r, st: 'running' }); busy++; C.runsStarted++; }
  },
  beginClose: (C) => {},
  deliver: (C) => { const S = C.S; S.job.delivered = true; settleAll(C); },
  settle: (C) => settleAll(C),
  // sessions
  commitCur: (C, ref) => {
    const S = C.S, I = C.I, s = S.sess[ref], x = s.cur, it = S.items[x];
    const ch = x + it.ver; let w = 0;
    if (ref === 0) { S.acct.U += 1; S.job.uBeat += 1; }
    else { s.curW += 1; s.ir -= 1; w = s.curW; s.curW = 0; s.ir = 0; }
    S.queue.push({ st: 'queued', item: x, ch, base: [...s.local], sess: ref, gen: s.gen, w, rr: 'none', rs: 0 });
    s.local = uni(s.local, [ch]);
    it.ver = Math.min(it.ver + 1, I.items[x].versions - 1);
    send(C, 'item', x, 'Commit'); s.cur = null;
  },
  absorbWork: (C, ref) => {
    const S = C.S, s = S.sess[ref];
    if (ref === 0) { S.acct.U += 1; S.job.uBeat += 1; } else { s.curW += 1; s.ir -= 1; S.acct.charged += s.curW; s.curW = 0; s.ir = 0; }
    s.cur = null;
  },
  holderEndTurn: (C, ref) => { const S = C.S, s = S.sess[0]; S.acct.U += 1; S.job.uBeat += 1; send(C, 'item', s.cur, 'EndTurn'); s.cur = null; },
  holderSuccessor: (C) => { C.S.acct.U += 1; C.S.job.uBeat += 1; },
  helperEndTurn: (C, ref) => {
    const S = C.S, s = S.sess[ref], x = s.cur;
    s.curW += 1; s.ir -= 1; S.acct.charged += s.curW; s.curW = 0; s.ir = 0; s.cc = 0; s.cur = null; s.local = [];
    send(C, 'item', x, 'Return', { to: 0 }); unclaimedToHolder(C, ref);
  },
  successorStart: (C) => { reserveAmt(C, C.I.rStart); C.S.acct.charged += C.I.rStart; },
  meterHolder: (C) => { C.S.acct.U += 1; C.S.job.uBeat += 1; },
  extend: (C, ref) => {
    const S = C.S, s = S.sess[ref], it = S.items[s.cur];
    s.curW += s.ir; s.ir = 0; const amt = it.price; reserveAmt(C, amt); s.ir = amt; it.price = 2 * amt; it.steps += 1;
  },
  takeBack: (C, ref) => { const s = C.S.sess[ref]; s.curW += s.ir; s.ir = 0; unclaimedToHolder(C, ref); },
  takeBackUnclaimed: (C, ref) => { if (ref > 0) unclaimedToHolder(C, ref); },
  ackCancel: (C, ref) => {
    const S = C.S, s = S.sess[ref];
    if (ref === 0) { if (s.cur !== null) S.acct.U += 1; }
    else { S.acct.charged += s.curW + (s.cc > 0 ? 1 : 0); s.curW = 0; s.cc = 0; s.ir = 0; s.local = []; }
    if (s.cur !== null && S.items[s.cur].st === 'claimed') send(C, 'item', s.cur, 'Return', { to: 0 });
    s.cur = null; if (ref > 0) unclaimedToHolder(C, ref);
  },
  holderSync: (C) => { const S = C.S; reserveAmt(C, C.I.rSync); S.acct.charged += C.I.rSync; S.sess[0].local = uni(S.job.tip, ownQueued(S, 0)); },
  initHelper: (C, ref, a) => {
    const S = C.S, s = S.sess[ref];
    s.gen += 1; s.cur = null; s.local = [...S.job.tip]; s.curW = 0; s.ir = 0;
    reserveAmt(C, C.I.rStart + C.I.cCall); S.acct.charged += C.I.rStart; s.cc = C.I.cCall;
    for (const x of a.batch) send(C, 'item', x, 'Return', { to: ref });
    send(C, 'session', ref, 'Claim');
  },
  claimNext: (C, ref) => { const x = nextClaimable(C.S, C.I, ref); send(C, 'item', x, 'Claim', { to: ref }); C.S.sess[ref].cur = x; },
  reserveClaim: (C, ref) => {
    const S = C.S, x = nextClaimable(S, C.I, ref), it = S.items[x], amt = it.price;
    reserveAmt(C, amt); S.sess[ref].ir = amt; it.price = 2 * amt; it.steps += 1;
  },
  exitHelper: (C, ref) => {
    const S = C.S, s = S.sess[ref];
    S.acct.charged += s.curW; s.curW = 0; s.ir = 0; s.cc = 0; s.cur = null; s.local = []; unclaimedToHolder(C, ref);
  },
  backToBatch: (C, ref, a) => { const S = C.S; send(C, 'item', a.item, 'Return', { to: ref }); S.sess[ref].local = uni(S.job.tip, ownQueued(S, ref)); },
  returnToHolder: (C, ref, a) => send(C, 'item', a.item, 'Return', { to: 0 }),
  rereadSame: (C, ref) => {
    const S = C.S, e = S.queue.find((q) => q.sess === ref && q.rr === 'asked');
    S.acct.charged += e.rs; e.rs = 0; e.rr = 'done'; e.base = [...S.job.tip]; S.sess[ref].local = uni(S.job.tip, ownQueued(S, ref));
  },
  rereadAmend: (C, ref) => {
    const S = C.S, e = S.queue.find((q) => q.sess === ref && q.rr === 'asked');
    S.acct.charged += e.rs; e.rs = 0; send(C, 'entry', e.item, 'Discard'); ACT.landFail(C);
  },
  setOwner: (C, ref, a) => { C.S.items[ref].own = a.to; },
  // entries
  discardEntry: (C, ref, a, row) => {
    const S = C.S, e = S.queue.find((q) => q.item === ref);
    logDecision(C, { type: 'remove', row: row.id, P: [...S.job.tip], e: { ...e }, oblBefore: { ...S.obl }, tipProbed: S.job.tipProbed,
      O: S.obs[key(uni(S.job.tip, [e.ch]))] ? { ...S.obs[key(uni(S.job.tip, [e.ch]))] } : null });
    S.acct.charged += e.w;
    S.queue = S.queue.filter((q) => q !== e);
    if (e.sess >= 0 && S.sess[e.sess].gen === e.gen) S.sess[e.sess].local = minus(S.sess[e.sess].local, [e.ch]);
    C.lastRemoved = e;
  },
  landFail: (C) => {
    const e = C.lastRemoved;
    if (e.sess > 0) send(C, 'session', e.sess, 'LandFail', { item: e.item, gen: e.gen });
    else send(C, 'item', e.item, 'Return', { to: 0 });
  },
  askReread: (C) => { const e = head(C.S); reserveAmt(C, C.I.rSync); e.rs = C.I.rSync; e.rr = 'asked'; },
  publishOne: (C) => { const e = head(C.S); publishCommon(C, [e], uni(C.S.job.tip, [e.ch])); },
  publishGroup: (C) => { const g = groupTree(C); publishCommon(C, C.S.queue.slice(0, 2), g.T2); },
  // runs
  storeObs: (C, ref, a) => {
    const S = C.S, r = S.runs.find((x) => x.id === ref);
    if (r.kind === 'check') S.obs[key(r.tree)] = a.res;
    else if (r.kind === 'owner') { if (key(r.tree) === key(ownerTree(S))) S.job.ownerObs = a.res; }
    else if (key(r.tree) === key(S.job.tip)) S.job.tipObs = { res: a.res, probe: r.kind === 'probe' };
    S.runs = S.runs.filter((x) => x !== r);
  },
  dropRun: (C, ref) => { C.S.runs = C.S.runs.filter((x) => x.id !== ref); },
  // account
  reserve: (C) => { C.resOk = true; },
  refuse: (C) => { C.resOk = false; },
};
function settleAll(C) {
  const S = C.S;
  for (const e of S.queue) S.acct.charged += e.w;
  S.queue = [];
  S.sess.forEach((s) => { s.ir = 0; s.cc = 0; });
  send(C, 'session', 0, 'End');
  S.acct.charged += S.acct.planRes; S.acct.planRes = 0;
  send(C, 'account', 0, 'Settle');
}

// ---------------------------------------------------------------- one step: an input event, then the internal events to a fixpoint
function settle(C) {
  for (let n = 0; n < 100; n++) {
    const h0 = JSON.stringify(C.S);
    send(C, 'job', 0, 'CapCheck');
    for (let k = 0; k < 20; k++) { const b = JSON.stringify(C.S); send(C, 'job', 0, 'HeadChange'); if (JSON.stringify(C.S) === b) break; }
    send(C, 'job', 0, 'Dispatch');
    send(C, 'job', 0, 'Close');
    if (JSON.stringify(C.S) === h0) return;
  }
  throw new Error('internal events did not settle');
}
function newCtx(S, I) { return { S: clone(S), I, fired: [], commitRows: [], bad: [], decisions: [], resOk: null, runsStarted: 0, lastRemoved: null }; }
function step(S, I, ev) {
  const C = newCtx(S, I);
  send(C, ev.obj, ev.ref, ev.on, ev.args || {});
  if (ev.on === 'AdviceReady') C.afterInput = clone(C.S);
  settle(C);
  return C;
}
function inputs(S, I) {
  const ev = [], J = S.job, ended = J.st === 'closed' || J.st === 'stopped';
  for (const r of S.runs) for (const res of outcomes(I, r.tree)) {
    const fl = flakyOn(I, r.tree).map((t) => `${t}=${res[t]}`).join(',');
    ev.push({ lab: `res:${r.kind}:${key(r.tree)}${fl ? ':' + fl : ''}`, obj: 'run', ref: r.id, on: 'CheckResult', args: { res } });
  }
  S.sess.forEach((s, i) => {
    const w = i === 0 ? J.width >= 1 : J.width >= 2;
    if (s.st === 'live' && w && s.cur !== null) {
      ev.push({ lab: `commit:${i}`, obj: 'session', ref: i, on: 'ItemCommitted' });
      for (const reason of (I.stops?.[i] || [])) ev.push({ lab: `stop:${i}:${reason}`, obj: 'session', ref: i, on: 'Stopped', args: { reason } });
      if (i > 0 ? I.meter : I.longHolder) ev.push({ lab: `meter:${i}`, obj: 'session', ref: i, on: 'ReservationReached' });
    }
    if (s.st === 'live' && w && S.queue.some((e) => e.sess === i && e.rr === 'asked')) for (const result of ['same', 'amend']) ev.push({ lab: `reread:${i}:${result}`, obj: 'session', ref: i, on: 'Reread', args: { result } });
    if (s.st === 'cancelling') ev.push({ lab: `ack:${i}`, obj: 'session', ref: i, on: 'CancelAcked' });
    if (i === 0 && s.st === 'live' && w && I.sync !== false && !sub(J.tip, s.local)) ev.push({ lab: 'sync', obj: 'session', ref: 0, on: 'Sync' });
  });
  if (J.st === 'running' && I.split) for (const b of batches(S, I)) ev.push({ lab: `split:${b.join('')}`, obj: 'job', ref: 0, on: 'Split', args: { batch: b } });
  if (J.plan === 'pending') for (const admit of [true, false]) ev.push({ lab: `plan:${admit ? 'admit' : 'refuse'}`, obj: 'job', ref: 0, on: 'PlanReady', args: { admit } });
  if (!ended && I.ownerStop && !J.stopReq) ev.push({ lab: 'ownerstop', obj: 'job', ref: 0, on: 'OwnerStop' });
  if (!ended && I.foreign && !J.foreignDone) ev.push({ lab: 'foreign', obj: 'job', ref: 0, on: 'ForeignCommit' });
  if (!ended && I.widths && J.wi < I.widths.length) ev.push({ lab: `width:${I.widths[J.wi]}`, obj: 'job', ref: 0, on: 'ResourceChange', args: { to: I.widths[J.wi] } });
  if (ended) for (const [lab, on, args] of [['late:ownerstop', 'OwnerStop', {}], ['late:foreign', 'ForeignCommit', {}], ['late:width', 'ResourceChange', { to: 1 }], ['late:advice', 'AdviceReady', { kind: 'order' }], ['late:split', 'Split', { batch: [] }]])
    ev.push({ lab, obj: 'job', ref: 0, on, args });
  if (J.st === 'running' && I.advice && J.adv < I.advice.length) ev.push({ lab: `advice:${I.advice[J.adv]}`, obj: 'job', ref: 0, on: 'AdviceReady', args: { kind: I.advice[J.adv] } });
  return ev;
}

// ---------------------------------------------------------------- the properties checked after every event (S2 to S11)
const lasting = (S) => canon({ tip: S.job.tip, obl: S.obl, delivered: S.job.delivered,
  items: Object.fromEntries(Object.entries(S.items).filter(([, it]) => ['published', 'met'].includes(it.st)).map(([x, it]) => [x, it.st])) });
const acctView = (S, I) => canon({ U: S.acct.U, charged: S.acct.charged, B: balance(S, I), open: openRes(S), inflight: inflight(S) });
const flakyTests = (I) => Object.keys(I.tests).filter((t) => I.tests[t].base === 'x' || Object.values(I.changes).some((c) => (c.flk || []).includes(t)));
function chainBound(I) { return Math.floor(Math.log2((I.alpha * I.cap + I.E) / I.r0)) + 1; }
function checkStep(pre, C, ev, I, F) {
  const S = C.S, J = S.job;
  const add = (id, msg) => { if (!F[id]) F[id] = msg; };
  for (const b of C.bad) add('S10', b);
  // S2: lasting changes only by rows of the commit point
  if (lasting(pre) !== lasting(S) && !C.commitRows.length) add('S2', `lasting change on ${ev.lab} with no commit row`);
  for (const x of Object.keys(pre.items)) if (pre.items[x].st === 'landed' && S.items[x]?.st === 'ready' && !C.commitRows.length) add('S2', `redo of ${x} authorised off the head`);
  // S3: every head decision equals one-at-a-time testing of the same unit on the world
  for (const d of C.decisions) {
    if (d.type === 'publish') {
      const integ = d.ents.some((e) => e.item === 'I');
      for (const t of Object.keys(d.oblBefore)) {
        if (d.oblBefore[t] !== 'passed') continue;
        if (integ && !(d.ownerObs && d.ownerObs[t] === 'p')) continue;
        const v = wv(I, d.T, t); if (v === 'f' || v === 'absent') add('S3', `published ${key(d.T)} failing obligation ${t}`);
      }
      for (const e of d.ents) {
        const tg = I.items[e.item].targets || { kind: 'none' };
        if (tg.kind === 'tests') for (const t of tg.ids) if (wv(I, d.T, t) === 'f') add('S3', `published ${key(d.T)} with target ${t} failing`);
        if (tg.kind === 'new') for (const t of tg.ids) if (!['f', 'x'].includes(wv(I, d.T, t))) add('S3', `registered ${t} not failing`);
      }
      const det = !flakyOn(I, d.P).length && !flakyOn(I, d.T).length && !Object.values(d.oblBefore).includes('unknown');
      if (det) {
        const ownerT = ownerTree({ job: { ownerMoved: integ } });
        const ok = Object.keys(I.tests).every((t) => wv(I, d.P, t) !== 'p' || (integ && wv(I, ownerT, t) !== 'p') || wv(I, d.T, t) === 'p');
        if (!ok) add('S3', `publication of ${key(d.T)} where one-at-a-time testing removes it`);
      }
      if (d.ents.length === 2) C.groupDiff = (C.groupDiff || 0) + (Object.keys(I.tests).some((t) => wv(I, d.P, t) === 'p' && wv(I, uni(d.P, [d.ents[0].ch]), t) === 'f') ? 1 : 0);
    } else if (d.row === 'E14') {
      const T2 = uni(d.P, [d.e.ch]);
      const tg = I.items[d.e.item].targets || { kind: 'none' };
      const tgFail = tg.kind === 'tests' ? tg.ids.some((t) => ['f', 'x'].includes(wv(I, T2, t))) : tg.kind === 'new' ? tg.ids.some((t) => !['f', 'x'].includes(wv(I, T2, t))) : false;
      const regFail = Object.keys(d.oblBefore).some((t) => d.oblBefore[t] === 'passed' && ['f', 'x'].includes(wv(I, T2, t)) && ['p', 'x'].includes(wv(I, d.P, t)));
      if (!tgFail && !regFail) add('S3', `removed ${d.e.ch} on ${key(d.P)} where the world shows no failure`);
    } else if (d.row === 'E03') {
      if (!conflicts(I, d.e.ch, minus(d.P, d.e.base))) add('S3', `stale removal of ${d.e.ch} without a published conflict`);
    } else if (d.row === 'E04') {
      if (!minus(d.P, d.e.base).some((x) => ov(I, d.e.ch, x) === 'clash')) add('S3', `clash removal of ${d.e.ch} without a published clash`);
    } else if (d.row === 'E08') {
      if (!minus(d.P, d.e.base).some((x) => ov(I, d.e.ch, x) !== 'no')) add('S3', `overlap removal of ${d.e.ch} without a published overlap`);
    }
    // S12: a landing is published only over the tree it was built on, or after its session re-read what was published since
    if (d.type === 'publish') {
      let acc = d.P;
      for (const e of d.ents) {
        const delta = minus(acc, e.base);
        if (conflicts(I, e.ch, delta) || delta.some((x) => ov(I, e.ch, x) !== 'no')) add('S12', `${e.ch} published over ${delta.join('+')} without a re-read`);
        acc = uni(acc, [e.ch]);
      }
    }
  }
  for (const t of Object.keys(S.obl)) {
    if (pre.obl[t] !== 'none' && S.obl[t] === 'none') add('S3', `obligation ${t} struck`);
    const v = wv(I, J.tip, t);
    if (S.obl[t] === 'passed' && v === 'f') add('S3', `obligation ${t} passed on ${key(J.tip)} where it fails`);
    if (S.obl[t] === 'failed' && v === 'p' && !I.foreign) add('S3', `obligation ${t} failed on ${key(J.tip)} where it passes`);
    if (S.obl[t] === 'unknown' && !flakyTests(I).includes(t)) add('S3', `obligation ${t} unknown without a flaky observation`);
  }
  if (J.level === 0 && (C.runsStarted > 0 || S.runs.length)) add('S12', `a run started with no check (${I.name})`);
  if (J.level === 0 && Object.values(S.items).some((it) => it.st === 'met')) add('S12', `an item met with no check (${I.name})`);
  // S4: the account
  const B = balance(S, I);
  if (B < 0) add('S4', `balance ${B} < 0 after ${ev.lab}`);
  if (spend(S) > (1 + I.alpha) * S.acct.U + I.E) add('S4', `spend ${spend(S)} > (1+alpha)U+E after ${ev.lab}`);
  for (const [x, it] of Object.entries(S.items)) if (it.steps > chainBound(I)) add('S4', `chain of ${x} has ${it.steps} steps > ${chainBound(I)}`);
  S.sess.forEach((s, i) => { if (i > 0 && s.gen > pre.sess[i].gen && s.cur === null) add('S4', `a start paid with no first claim on ${ev.lab}`); });
  // S5: closed and stopped absorb every event
  if (['closed', 'stopped'].includes(pre.job.st) && canon(pre) !== canon(S)) add('S5', `${pre.job.st} changed on ${ev.lab}`);
  // S6: one item, one session; one queued landing per item
  for (const x of Object.keys(S.items)) {
    const holders = S.sess.filter((s) => ['live', 'cancelling'].includes(s.st) && s.cur === x).length;
    if (holders > 1) add('S6', `${x} held by ${holders} sessions`);
    if (S.queue.filter((e) => e.item === x).length > 1) add('S6', `${x} has two queued landings`);
    if (S.items[x].st === 'claimed' && !S.sess.some((s) => s.cur === x)) add('S6', `${x} claimed by no session`);
  }
  // S7: sessions read only published trees (plus their own queued landings)
  S.sess.forEach((s, i) => { if (['live', 'cancelling'].includes(s.st) && !sub(minus(s.local, ownQueued(S, i)), J.tip)) add('S7', `session ${i} reads an unpublished tree`); });
  // S8: only the owner's stop enters stopping; only the owner's stop, the cap and the close end the holder
  if (pre.job.st !== 'stopping' && J.st === 'stopping' && ev.on !== 'OwnerStop') add('S8', `stopping entered on ${ev.lab}`);
  if (pre.sess[0].st === 'live' && S.sess[0].st !== 'live' && !(ev.on === 'OwnerStop' || J.capped || ['closing', 'closed'].includes(J.st))) add('S8', `holder ended on ${ev.lab}`);
  if (pre.job.st === 'stopping' && spend(S) - spend(pre) > (ev.on === 'CancelAcked' ? 1 : 0)) add('S8', `spend after the owner's stop on ${ev.lab}`);
  // S9: advice changes no publication, obligation or balance
  if (ev.on === 'AdviceReady') {
    C.adviceSteps = 1;
    if (lasting(pre) !== lasting(C.afterInput) || acctView(pre, I) !== acctView(C.afterInput, I)) add('S9', `advice changed a lasting component or the account`);
    if (lasting(pre) !== lasting(S) || balance(pre, I) !== balance(S, I)) add('S9', `advice led to a publication, obligation or balance change in the same step`);
  }
  // S11: the owner's line gets the result once, at the close; never after a stop
  if (!pre.job.delivered && J.delivered && !C.fired.includes('J26')) add('S11', 'delivered outside the close');
  if (J.st === 'stopped' && J.delivered) add('S11', 'delivered on a stop');
}

// ---------------------------------------------------------------- exhaustive search of every event order
function explore(I, F) {
  const C0 = newCtx(initState(I), I); settle(C0);
  const seen = new Set(), stack = new Set();
  let states = 0, trans = 0, groups = 0, advice = 0; const fired = new Set();
  const add = (id, msg) => { if (!F[id]) F[id] = msg; };
  function dfs(S, h, depth) {
    seen.add(h); stack.add(h); states++;
    let moved = false;
    for (const ev of inputs(S, I)) {
      let C;
      try { C = step(S, I, ev); } catch (err) { add('S1', `${I.name}: ${err.message} on ${ev.lab}`); continue; }
      trans++; for (const r of C.fired) fired.add(r);
      checkStep(S, C, ev, I, F);
      groups += C.groupDiff || 0; advice += C.adviceSteps || 0;
      const h2 = h64(canon(C.S));
      if (h2 === h) continue;
      moved = true;
      if (stack.has(h2)) { add('S5', `${I.name}: a cycle through ${ev.lab}`); continue; }
      if (!seen.has(h2)) dfs(C.S, h2, depth + 1);
    }
    if (!moved && !['closed', 'stopped'].includes(S.job.st)) add('S5', `${I.name}: deadlock in ${S.job.st} with ${JSON.stringify(S.items)}`);
    stack.delete(h);
  }
  dfs(C0.S, h64(canon(C0.S)), 0);
  return { states, trans, groups, advice, fired };
}

// ---------------------------------------------------------------- the instances (small worlds at the bounds)
const BASE = { alpha: 1, E: 4, cap: 12, r0: 2, rStart: 1, cCall: 1, rSync: 1, rPlan: 1, c: 1, G: 1, helpers: 1, wCeil: 2, split: true };
const inst = (o) => ({ ...BASE, ...o });
const INST = {
  list: inst({ name: 'list', tests: { t1: { base: 'f' }, t2: { base: 'f' }, t3: { base: 'p' } },
    items: { a: { targets: { kind: 'tests', ids: ['t1'] }, versions: 1 }, b: { targets: { kind: 'tests', ids: ['t2'] }, preds: ['a'], versions: 1 }, c: { targets: { kind: 'none' }, versions: 1 } },
    initial: ['a', 'b', 'c'], changes: { a0: { fix: ['t1'] }, b0: { fix: ['t2'] }, c0: {} }, eagerBase: true, stops: { 0: ['end_turn'], 1: ['ceiling'] }, ownerStop: true }),
  regress: inst({ name: 'regress', c: 2, G: 2, tests: { t1: { base: 'f' }, t2: { base: 'f' }, t3: { base: 'p' } },
    items: { a: { targets: { kind: 'tests', ids: ['t1'] }, versions: 2 }, b: { targets: { kind: 'tests', ids: ['t2'] }, versions: 1 } },
    initial: ['a', 'b'], changes: { a0: { fix: ['t1'], brk: ['t3'] }, a1: { fix: ['t1'] }, b0: { fix: ['t2'] } } }),
  lostfix: inst({ name: 'lostfix', c: 2, tests: { t1: { base: 'f' }, t2: { base: 'f' }, t4: { base: 'f' } },
    items: { a: { targets: { kind: 'tests', ids: ['t1'] }, versions: 1 }, b: { targets: { kind: 'tests', ids: ['t2'] }, versions: 2 } },
    initial: ['a', 'b'], changes: { a0: { fix: ['t1', 't4'] }, b0: { fix: ['t2'], brk: ['t4'] }, b1: { fix: ['t2'] } } }),
  dup: inst({ name: 'dup', c: 2, tests: { t1: { base: 'f' }, t3: { base: 'p' } },
    items: { a: { targets: { kind: 'tests', ids: ['t1'] }, versions: 2 }, b: { targets: { kind: 'tests', ids: ['t1'] }, versions: 1 } },
    initial: ['a', 'b'], changes: { a0: { fix: ['t1'], brk: ['t3'] }, a1: { fix: ['t1'] }, b0: { fix: ['t1'] } } }),
  conflict: inst({ name: 'conflict', tests: { t1: { base: 'f' }, t2: { base: 'f' } },
    items: { a: { targets: { kind: 'tests', ids: ['t1'] }, versions: 1 }, b: { targets: { kind: 'tests', ids: ['t2'] }, versions: 2 }, c: { targets: { kind: 'none' }, versions: 1 } },
    initial: ['a', 'b', 'c'], changes: { a0: { fix: ['t1'] }, b0: { fix: ['t2'] }, b1: { fix: ['t2'] }, c0: {} },
    conflict: [['a0', 'b0']], overlap: { 'a0|c0': 'unknown', 'b1|c0': 'clash' } }),
  flaky: inst({ name: 'flaky', c: 2, eagerBase: true, tests: { t1: { base: 'f' }, t3: { base: 'p' }, t4: { base: 'x' } },
    items: { a: { targets: { kind: 'tests', ids: ['t1'] }, versions: 2 }, b: { targets: { kind: 'none' }, versions: 1 } },
    initial: ['a', 'b'], changes: { a0: { fix: ['t1'], flk: ['t3'] }, a1: { fix: ['t1'] }, b0: {} } }),
  register: inst({ name: 'register', tests: { n1: { base: 'f', newBy: 'r' }, t1: { base: 'p' } },
    items: { r: { targets: { kind: 'new', ids: ['n1'] }, versions: 1 }, f: { targets: { kind: 'tests', ids: ['n1'] }, preds: ['r'], versions: 1 } },
    initial: ['r', 'f'], changes: { r0: {}, f0: { fix: ['n1'] } } }),
  text: inst({ name: 'text', text: true, planAtStart: true, tests: { t1: { base: 'f' }, t2: { base: 'f' } },
    items: { w: { targets: { kind: 'none' }, versions: 1 }, p: { targets: { kind: 'tests', ids: ['t1'] }, versions: 1 }, q: { targets: { kind: 'tests', ids: ['t2'] }, versions: 1 } },
    initial: ['w'], planItems: ['p', 'q'], changes: { w0: {}, p0: { fix: ['t1'] }, q0: { fix: ['t2'] } }, maxBatch: 1 }),
  impossible: inst({ name: 'impossible', E: 6, tests: { t1: { base: 'f' }, t2: { base: 'f' } },
    items: { a: { targets: { kind: 'tests', ids: ['t1'] }, versions: 1 }, b: { targets: { kind: 'tests', ids: ['t2'] }, versions: 1 }, c: { targets: { kind: 'none' }, versions: 1 } },
    initial: ['c', 'a', 'b'], changes: { a0: {}, b0: { fix: ['t2'] }, c0: {} }, stops: { 0: ['end_turn'], 1: ['end_turn'] } }),
  foreign: inst({ name: 'foreign', foreign: true, tests: { t1: { base: 'f' }, t4: { base: 'p' } },
    items: { a: { targets: { kind: 'tests', ids: ['t1'] }, versions: 2 }, I: { targets: { kind: 'none' }, versions: 2 } },
    initial: ['a'], changes: { a0: { fix: ['t1'] }, a1: { fix: ['t1'] }, I0: { brk: ['t4'] }, I1: { brk: ['t4'] } }, conflict: [['a0', 'I0']], split: false, eagerBase: true, c: 2 }),
  small: inst({ name: 'small', split: false, tests: { t1: { base: 'f' }, t2: { base: 'p' } },
    items: { a: { targets: { kind: 'tests', ids: ['t1'] }, versions: 1 } }, initial: ['a'], changes: { a0: { fix: ['t1'] } } }),
  smalleager: inst({ name: 'smalleager', split: false, c: 2, eagerBase: true, tests: { t1: { base: 'f' }, t2: { base: 'p' } },
    items: { a: { targets: { kind: 'tests', ids: ['t1'] }, versions: 1 } }, initial: ['a'], changes: { a0: { fix: ['t1'] } } }),
  width: inst({ name: 'width', tests: { t1: { base: 'p' } },
    items: { a: { targets: { kind: 'none' }, versions: 1 }, b: { targets: { kind: 'none' }, versions: 1 }, c: { targets: { kind: 'none' }, versions: 1 } },
    initial: ['a', 'b', 'c'], changes: { a0: {}, b0: {}, c0: {} }, widths: [1, 0, 2], meter: true, longHolder: true,
    advice: ['order', 'batch'], stops: { 0: ['ceiling'] }, maxBatch: 1 }),
  // C1: one command that passes or fails on a tree (one observation id)
  cmd: inst({ name: 'cmd', level: 1, tests: { cmd: { base: 'f' } },
    items: { a: { targets: { kind: 'tests', ids: ['cmd'] }, versions: 1 }, b: { targets: { kind: 'none' }, versions: 1 } },
    initial: ['a', 'b'], changes: { a0: { fix: ['cmd'] }, b0: {} } }),
  // C0: no check at all; P3 answers unknown for every pair of changes (F0)
  nocheck: inst({ name: 'nocheck', level: 0, tests: {},
    items: { a: { targets: { kind: 'none' }, versions: 2 }, b: { targets: { kind: 'none' }, versions: 2 } },
    initial: ['a', 'b'], changes: { a0: {}, a1: {}, b0: {}, b1: {} },
    overlap: { 'a0|b0': 'unknown', 'a0|b1': 'unknown', 'a1|b0': 'unknown', 'a1|b1': 'unknown' } }),
};

// ---------------------------------------------------------------- named histories, one per X case (from the two reviews)
function replay(I, labels, F, trace) {
  const C0 = newCtx(initState(I), I); settle(C0);
  let S = C0.S; const log = { fired: new Set(C0.fired), runs: C0.runsStarted, states: [S], labels: [], spendAt: [] };
  for (const lab of labels) {
    const evs = inputs(S, I);
    const ev = evs.find((e) => e.lab === lab) || (evs.filter((e) => e.lab.startsWith(lab)).length === 1 ? evs.find((e) => e.lab.startsWith(lab)) : null);
    if (!ev) return { ok: false, why: `step ${lab} not enabled; enabled: ${evs.map((e) => e.lab).join(' ')}`, S, log };
    const C = step(S, I, ev);
    checkStep(S, C, ev, I, F);
    for (const r of C.fired) log.fired.add(r); log.runs += C.runsStarted;
    S = C.S; log.states.push(S); log.labels.push(ev.lab);
    if (trace) console.log(ev.lab.padEnd(28), S.job.st, 'tip', key(S.job.tip), 'q', S.queue.map((e) => e.ch).join(','), 'items', Object.entries(S.items).map(([x, it]) => `${x}:${it.st}/${it.own}`).join(' '), 'obl', JSON.stringify(S.obl), 'B', balance(S, I), 'runs', S.runs.map((r) => r.id + '/' + r.st).join(','));
  }
  return { ok: true, S, log };
}
const at = (log, pred) => log.states.findIndex(pred);
const CASES = [
  ['X01', 'text', ['plan:admit', 'commit:0', 'split:q'], (S, l) => S.job.plan === 'admitted' && S.items.p && S.sess[1].st === 'live' && S.sess[1].cur === 'q', 'free-text job reaches its plan, then splits'],
  ['X02', 'list', ['res:base', 'commit:0', 'commit:0', 'res:check:a0', 'res:check:a0+b0', 'commit:0', 'res:check:a0+b0+c0'],
    (S, l) => S.items.c.st === 'published' && !Object.values(S.items).some((it) => it.st === 'met') && S.job.st === 'closed', 'no-target item lands, is published unverified, never met by another'],
  ['X03', 'register', ['commit:0', 'commit:0', 'res:check:r0', 'res:check:f0+r0'],
    (S, l) => l.states.some((s) => s.items.r.st === 'published' && s.obl.n1 === 'failed') && S.obl.n1 === 'passed' && S.items.f.st === 'published', 'tests written to fail are registered, then met'],
  ['X04', 'regress', ['split:b', 'commit:0', 'commit:1', 'res:check:a0+b0', 'res:probe:M0', 'res:check:a0', 'res:check:b0'],
    (S, l) => S.items.b.st === 'published' && !l.fired.has('S32') && l.states.every((s) => !(s.items.b.st === 'ready' && s.items.b.own === 1 && s.sess[1].gen > 0 && false)), 'failure behind a failing head: the unit behind is kept and published'],
  ['X05', 'dup', ['split:b', 'commit:0', 'commit:1', 'res:check:a0+b0', 'res:check:a0', 'res:probe:M0', 'res:check:b0'],
    (S, l) => S.items.b.st === 'published' && S.items.a.st === 'met' && at(l, (s) => s.items.a.st === 'met') === at(l, (s) => s.items.b.st === 'published'), 'duplicate met only at the publication of the other'],
  ['X06', 'conflict', ['split:b', 'commit:0', 'commit:1', 'res:check:a0', 'res:probe:M0'],
    (S, l) => S.items.b.st !== 'landed' && S.job.tip.includes('a0') && l.states.every((s, k) => k === 0 || l.states[k - 1].items.b.st !== 'landed' || ['landed', 'published'].includes(s.items.b.st) || s.job.tip.includes('a0')), 'conflict with an unpublished tree: no verdict until it is published'],
  ['X07', 'lostfix', ['split:b', 'commit:0', 'commit:1', 'res:check:a0+b0', 'res:check:a0', 'res:probe:M0', 'res:probe:a0'],
    (S, l) => S.items.a.st === 'published' && S.items.b.st !== 'published' && S.obl.t4 === 'passed' && !S.job.tip.includes('b0'), 'verdict at the head against current obligations: no lost fix'],
  ['X08', 'flaky', ['split:b', 'commit:0', 'commit:1', 'res:base:M0:t4=p', 'res:check:a0+b0:t3=p,t4=f', 'res:check:a0:t3=f,t4=p', 'res:probe:M0:t4=p'],
    (S, l) => l.states.every((s, k) => k < 4 || s.obl.t4 === 'passed') && S.obl.t4 === 'passed' && !S.obs['a0+b0'], 'discarded trial run changes no obligation'],
  ['X09', 'regress', ['split:b', 'commit:0', 'commit:1', 'res:check:a0', 'res:probe:M0', 'res:check:a0+b0'],
    (S, l) => l.fired.has('R02') && !S.obs['a0+b0'] && S.items.b.st === 'landed', 'late result of a cancelled run ignored; keyed by its exact tree, it could not be misread'],
  ['X10', 'impossible', ['split:ab', 'commit:1', 'res:check:a0', 'commit:1'],
    (S, l) => S.items.a.own === 0 && S.items.a.steps <= chainBound(INST.impossible) && S.sess[1].st === 'none', 'failing check: the chain ends, the item is back with the holder'],
  ['X11', 'impossible', ['split:ab', 'commit:1', 'res:check:a0', 'commit:1', 'commit:0', 'res:check:b0', 'res:probe:M0', 'res:check:b0+c0', 'commit:0', 'res:check:a0+b0+c0', 'stop:0:end_turn'],
    (S, l) => S.job.st === 'closed' && S.items.a.st === 'closed' && S.items.b.st === 'published' && spend(S) <= (1 + INST.impossible.alpha) * S.acct.U + INST.impossible.E, 'undoable item: spend bounded, the job ends'],
  ['X12', 'width', ['meter:0', 'meter:0', 'meter:0', 'meter:0', 'meter:0', 'meter:0', 'stop:0:ceiling'],
    (S, l) => S.sess[0].st === 'live' && S.sess[0].cur === 'a' && S.acct.U >= 7, 'a long holder turn and a window line: not cut'],
  ['X13', 'list', ['split:c', 'commit:0', 'ownerstop', 'ack:0', 'ack:1', 'res:base'],
    (S, l) => { const k = at(l, (s) => s.job.st === 'stopping'); return S.job.st === 'stopped' && !S.job.delivered && spend(S) - spend(l.states[k]) <= 2 && key(S.job.tip) === key(l.states[k].job.tip); }, 'stop is a state; the owner\'s stop stops spending'],
  ['X14', 'list', ['split:c'],
    (S, l) => S.acct.U === l.states[0].acct.U && S.acct.charged === l.states[0].acct.charged + 1 && S.sess[1].st === 'live', 'start-up is charged, earns no credit'],
  ['X15', 'list', ['res:base', 'commit:0', 'commit:0', 'res:check:a0', 'res:check:a0+b0'],
    (S, l) => S.items.a.st === 'published' && S.items.b.st === 'published', 'second item built on the first: no deadlock'],
  ['X16', 'regress', ['commit:0', 'res:check:a0', 'res:probe:M0'],
    (S, l) => S.items.a.st === 'ready' && S.sess[0].cur === 'b' && !S.queue.length, 'regression in the first item found at the first item'],
  ['X17', 'smalleager', ['commit:0', 'res:check:a0', 'res:base:M0'],
    (S, l) => S.job.st === 'closed' && l.fired.has('R02') && S.job.delivered, 'job ends before the base run; the base run is cancelled'],
  ['X18', 'foreign', ['commit:0', 'foreign', 'res:check:a0', 'commit:0', 'res:owner:I0', 'res:check:I1+a0', 'res:base:M0'],
    (S, l) => S.job.st === 'closed' && S.job.delivered && S.job.tip.includes('I1') && S.obl.t4 === 'failed', 'foreign commit: integration landing judged on the meet, one delivery'],
  ['X19', 'list', ['split:c', 'stop:1:ceiling', 'ack:1'],
    (S, l) => l.states[2].sess[1].st === 'cancelling' && l.states[2].sess[0].cur !== 'c' && S.items.c.own === 0, 'a taken-back item stays with its session until the acknowledgment'],
  ['X20', 'flaky', ['res:base:M0:t4=p', 'commit:0', 'res:check:a0:t3=f,t4=f', 'res:probe:M0:t4=f', 'commit:0', 'commit:0', 'res:check:b0:t4=p', 'res:check:a1+b0:t4=f'],
    (S, l) => S.obl.t3 === 'passed' && S.obl.t4 === 'unknown' && S.items.a.st === 'published' && !S.job.tip.includes('a0'), 'intermittent regression removed at one failure; ids never struck'],
  ['X21', 'small', ['commit:0', 'res:check:a0'],
    (S, l) => S.job.st === 'closed' && l.runs === 1, 'a small job: one run, the one a single session makes'],
  ['X22', 'width', ['split:b', 'width:1', 'ack:1', 'width:0', 'width:2', 'commit:0', 'res:check:a0', 'commit:0', 'res:check:a0+b0', 'commit:0', 'res:check:a0+b0+c0'],
    (S, l) => S.job.st === 'closed' && S.job.delivered && l.states[2].sess[1].st === 'cancelling' && l.states.every((s) => balance(s, INST.width) >= 0 && spend(s) <= (1 + INST.width.alpha) * s.acct.U + INST.width.E), 'bound holds across width changes and a window wait'],
  ['X24', 'impossible', ['split:ab', 'commit:1', 'res:check:a0', 'commit:1', 'commit:0', 'res:check:b0', 'res:probe:M0', 'res:check:b0+c0', 'commit:0', 'res:check:a0+b0+c0'],
    (S, l) => S.job.st === 'running' && l.fired.has('E14') && l.states.filter((s, k) => k > 0 && ['ready', 'claimed'].includes(s.items.a.st) && l.states[k - 1].items.a.st === 'landed').length >= 2, 'two failures with the same failing test do not stop the job'],
];

// ---------------------------------------------------------------- run everything
const traceId = process.argv.includes('--trace') ? process.argv[process.argv.indexOf('--trace') + 1] : null;
if (traceId) {
  const c = CASES.find((x) => x[0] === traceId);
  const r = replay(INST[c[1]], c[2], {}, true);
  console.log(r.ok ? `outcome ${c[3](r.S, r.log)}` : r.why);
  process.exit(0);
}
const F = {};
const t0 = Date.now();
let totalStates = 0, totalTrans = 0, groupDiff = 0, adviceSteps = 0; const firedAll = new Set(); const per = [];
for (const I of Object.values(INST)) {
  const r = explore(I, F);
  totalStates += r.states; totalTrans += r.trans; groupDiff += r.groups; adviceSteps += r.advice;
  for (const x of r.fired) firedAll.add(x);
  per.push(`${I.name} ${r.states}`);
}
const secs = ((Date.now() - t0) / 1000).toFixed(1);
// the cases
const caseLines = [];
for (const [id, name, labels, pred, words] of CASES) {
  const Fx = {};
  const r = replay(INST[name], labels, Fx, false);
  let ok = r.ok && !Object.keys(Fx).length;
  let why = r.ok ? Object.values(Fx)[0] : r.why;
  if (ok) { try { ok = !!pred(r.S, r.log); } catch (e) { ok = false; why = e.message; } if (!ok && !why) why = 'outcome not as asserted'; }
  caseLines.push([ok, id, ok ? words : `${words}: ${why}`]);
}
// structural properties
say(!tableFaults.length, 'S1', tableFaults.length ? `table not total: ${tableFaults[0]}` : `table total: ${cells} cells (object, state, event), ${T.rows.length} rows, every cell ends in an 'always' row`);
const staticS8 = T.rows.filter((r) => r.obj === 'job' && r.to === 'stopping').every((r) => r.on === 'OwnerStop');
const staticObl = T.rows.filter((r) => r.obj === 'obligation').every((r) => r.to !== 'none');
const desc = {
  S2: 'lasting changes (publication, obligations, met items, redo, delivery) only by rows of the commit point',
  S3: `every head decision equals one-at-a-time testing of the same unit on the world; obligations equal the world on the tip; no id struck (group publications where a single test of the first landing differs: ${groupDiff})`,
  S4: `account after every event: B >= 0, spend <= (1+alpha)U+E, every chain within log2((alpha*cap+E)/r0)+1 steps, no start paid without its first claim`,
  S5: 'every path ends in closed or stopped: no cycle, no deadlock; closed and stopped absorb every event',
  S6: 'one item never held by two sessions; at most one queued landing per item',
  S7: 'sessions read only published trees and their own queued landings',
  S8: `only the owner's stop enters stopping (table: ${staticS8 ? 'yes' : 'NO'}); only the owner's stop, the cap and the close end the holder; no spend after a stop but one call per session`,
  S9: `AdviceReady changes no publication, obligation or account balance (${adviceSteps} advice transitions)`,
  S10: `no row marked unreachable fired; no obligation row returns to none (table: ${staticObl ? 'yes' : 'NO'}); rows fired: ${firedAll.size} of ${T.rows.length}; never fired and not marked unreachable: ${T.rows.filter((r) => !r.unreachable && !firedAll.has(r.id)).map((r) => r.id).join(' ') || 'none'}`,
  S11: 'the owner\'s line receives the result once, at the close; never after a stop',
  S12: 'a landing is published only over the tree it was built on or after its session re-read what was published since (P3: overlap yes or unknown); a resolution clash is rejected; with no check (C0) no run starts and nothing is met',
};
if (!staticS8) F.S8 = F.S8 || 'a row enters stopping on another event';
if (!staticObl) F.S10 = F.S10 || 'an obligation row returns to none';
for (const id of ['S2', 'S3', 'S4', 'S5', 'S6', 'S7', 'S8', 'S9', 'S10', 'S11', 'S12']) say(!F[id], id, F[id] ? `${desc[id].split(':')[0]}: ${F[id]}` : desc[id]);
if (F.S1) say(false, 'S1', `engine: ${F.S1}`);
for (const [ok, id, words] of caseLines) say(ok, id, words);
lines.push(`bounds: ${per.join(', ')} states; ${totalTrans} transitions; ${secs} s`);
lines.push(failedAny ? 'FAILED' : `ALL PASS ${caseLines.length} cases, ${totalStates} states`);
console.log(lines.join('\n'));
process.exit(failedAny ? 1 : 0);
