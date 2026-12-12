// Count 14 (kit start round, 1 December 2026): where a whole job's time goes, by class of model turn. Held transcripts only.
// Population: count 7's writing jobs (a job with at least one written file over its main thread and helpers); W as count 7's
// W (main window by activeTS plus every helper thread whole). A turn = one message id with its calls (calls given to the last
// message at or before the call's time). Time inside a thread is swept as in count 13: an instant with a call in flight is
// tool time (split equally among the calls in flight, each to its own turn), any other instant is model time, given to the turn
// whose message is the last at or before the next event. Intervals over 30 minutes are skipped; instants where only a question
// to the person is in flight are skipped.
import { loadThreads, buildJobs, writes, SIZE, jobActive, threadActive, firstWriteT, norm, ctxOf, out, GAP } from './lib.mjs';
const T = loadThreads(); const J = buildJobs(T);
const pct = (a, x) => { if (!a.length) return null; const b = [...a].sort((u, v) => u - v); return b[Math.min(b.length - 1, Math.floor(x * b.length))]; };
const rd = (x, d = 3) => x === null || x === undefined || Number.isNaN(x) ? null : +x.toFixed(d);
const sum = (a) => { let s = 0; for (const x of a) s += x; return s; };
const S = (a, d = 1) => ({ n: a.length, med: rd(pct(a, .5), d), p25: rd(pct(a, .25), d), p75: rd(pct(a, .75), d), p90: rd(pct(a, .9), d), mean: a.length ? rd(sum(a) / a.length, d) : null });

// ---- shell command classes
const LOOKCMD = 'ls|dir|cat|head|tail|grep|egrep|fgrep|rg|find|wc|pwd|echo|printf|type|stat|file|du|df|which|where|sort|uniq|cut|tr|diff|cmp|jq|awk|basename|dirname|realpath|readlink|test|true|date|whoami|hostname|nl|column|tree|more|less|xxd|od|strings|sha256sum|md5sum|get-content|gc|get-childitem|gci|select-string|sls|get-item|get-location|test-path|resolve-path|measure-object|get-process|get-date|write-output|write-host|format-table|ft|select-object|select|where-object|sort-object|foreach-object|out-string|convertfrom-json|split-path|join-path|get-filehash|get-itemproperty|cd|set-location|pushd|popd|set|export|sleep|start-sleep|git-status';
const GITLOOK = /^git(\s+-C\s+\S+|\s+-c\s+\S+)*\s+(status|log|diff|show|branch|ls-files|rev-parse|remote|blame|ls-tree|cat-file|grep|shortlog|describe|tag|stash\s+list|config\s+--get|rev-list|for-each-ref|reflog|worktree\s+list|name-rev|merge-base|diff-tree|check-ignore|count-objects|ls-remote|show-ref)\b/i;
const LOOKRE = new RegExp('^(' + LOOKCMD + ')$', 'i');
const REDIR = /(^|[^0-9&>])>>?\s*(?!&|\/dev\/null|\$null|nul\b)\S/; // a redirect that writes a file
const PATTERN_TEXT = 'split on && ; || | newline; drop a leading cd/set/export/env-assignment; every segment must start with one of [' + LOOKCMD.replace(/\|/g, ' ') + '] or git (status|log|diff|show|branch|ls-files|rev-parse|remote|blame|ls-tree|cat-file|grep ...); sed only as sed -n; find without -delete/-exec/-fprint; no redirect to a file, no tee, no -i; node/python/cargo/npm/bash run code => run';
function shellLooks(cmd) {
  if (!cmd) return false;
  if (REDIR.test(cmd.replace(/\b\d>&\d/g, '').replace(/2>\s*(\/dev\/null|\$null)/g, ''))) return false;
  if (/\btee\b|\bsed\s+(-[a-z]*i|--in-place)|\bfind\b[^|;&]*-(delete|exec|fprint)|\bsort\b[^|;&]*\s-o\b/.test(cmd)) return false;
  const segs = cmd.split(/&&|\|\||;|\||\r?\n/).map(s => s.trim()).filter(Boolean); if (!segs.length) return false; let any = false;
  for (let s of segs) {
    s = s.replace(/^(\(|\{|!)\s*/, '').replace(/^(\$?[A-Za-z_][A-Za-z0-9_]*=("[^"]*"|'[^']*'|\S*)\s+)+/, '').replace(/^\$[A-Za-z_]\w*\s*=.*/, 'echo');
    if (!s) continue; const w = (s.split(/\s+/)[0] || '').replace(/^["']|["']$/g, '');
    if (/^(for|while|do|done|if|then|fi|else|elif|in|\}|\)|\[\[?|\]\]?|read)$/i.test(w)) { if (/^(for|while|if|read)$/i.test(w) || /^\[/.test(w)) { any = true; continue; } continue; }
    if (w === 'sed') { if (/^sed\s+(-[a-zA-Z]*n[a-zA-Z]*|--quiet)\b/.test(s)) { any = true; continue; } return false; }
    if (/^git/i.test(w)) { if (GITLOOK.test(s)) { any = true; continue; } return false; }
    if (LOOKRE.test(w)) { any = true; continue; }
    return false;
  }
  return any;
}
const HANDNAME = /start_session$|send_message$|^SendMessage$|hand_off_to_session$|^Workflow$/;
function callClass(u) { // u = a use row; returns one of look|write|run|hand|other
  const [, , name, kind, , x] = u;
  if (kind === 'edit') return 'write';
  if (kind === 'helper' || HANDNAME.test(name)) return 'hand';
  if (kind === 'read' || kind === 'search' || kind === 'web') return 'look';
  if (kind === 'test' || kind === 'build') return 'run';
  if (kind === 'shell') { const c = x?.cmd || ''; if (shellLooks(c) && !x?.bg) return 'look'; if (x?.runs) return 'run'; return 'other'; }
  return 'other';
}
const BANDS = [['<7', 0, 7], ['7-20', 7, 20], ['20-40', 20, 40], ['40-98', 40, 98], ['98-240', 98, 240], ['>240', 240, 1e9]];
const bandOf = (Wsec) => BANDS.find(b => Wsec / 60 >= b[1] && Wsec / 60 < b[2])[0];
const CLS = ['look', 'write', 'run', 'hand', 'talk', 'other'];
const ownerOf = (msgs, t) => { let lo = 0, hi = msgs.length - 1, r = -1; while (lo <= hi) { const mid = (lo + hi) >> 1; if (msgs[mid][0] <= t) { r = mid; lo = mid + 1; } else hi = mid - 1; } return r; };

// ---- one thread (a window of it) -> turns
function profile(th, w0, w1) {
  if (!Number.isFinite(w0) || !Number.isFinite(w1)) { const ev = [...th.msgs.map(m => m[0]), ...th.uses.map(u => u[0]), ...th.res.map(r => r[0])]; if (!ev.length) return { turns: [], calls: [], gap: 0, idle: 0 }; if (!Number.isFinite(w0)) w0 = Math.min(...ev); if (!Number.isFinite(w1)) w1 = Math.max(...ev) + 1; }
  const evT = new Set([...th.msgs.map(m => m[0]), ...th.uses.map(u => u[0]), ...th.res.map(r => r[0])]); const nT = new Set(th.notifs.filter(n => !evT.has(n[0])).map(n => n[0])); let idle = 0;
  const msgs = th.msgs.filter(m => m[0] >= w0 && m[0] < w1).sort((a, b) => a[0] - b[0]); if (!msgs.length) return { turns: [], calls: [], gap: 0, idle: 0 };
  const rmap = new Map(th.res.map(r => [r[1], r[0]]));
  const uses = th.uses.filter(u => u[0] >= w0 && u[0] < w1).sort((a, b) => a[0] - b[0]);
  const calls = uses.map(u => { const e = rmap.get(u[1]); const o = ownerOf(msgs, u[0]); return { u, s: u[0], e: Math.min(w1, e !== undefined && e > u[0] ? e : u[0]), turn: o < 0 ? 0 : o, cls: callClass(u), person: u[3] === 'person', tool: 0, dur: ((e !== undefined && e > u[0] ? e : u[0]) - u[0]) / 1e3 }; });
  const turns = msgs.map((m, i) => ({ t: m[0], id: m[1], out: m[6], ctx: ctxOf(m), model: 0, tool: 0, calls: [], i }));
  for (const c of calls) turns[c.turn].calls.push(c);
  const pts = new Set([w0]); for (const t of nT) if (t > w0 && t < w1) pts.add(t); for (const m of msgs) pts.add(m[0]); for (const c of calls) { pts.add(c.s); pts.add(c.e); } const P = [...pts].filter(t => t >= w0 && t <= w1).sort((a, b) => a - b);
  // sweep with an active set of calls (sorted by start)
  let gap = 0; const byS = calls.filter(c => c.e > c.s).sort((a, b) => a.s - b.s); let ptr = 0; let live = [];
  for (let k = 0; k + 1 < P.length; k++) {
    const a = P[k], b = P[k + 1], d = b - a;
    while (ptr < byS.length && byS[ptr].s <= a) { live.push(byS[ptr]); ptr++; } live = live.filter(c => c.e >= b);
    if (d > GAP) { gap += d; continue; }
    if (nT.has(b)) { idle += d; continue; }
    if (live.length) { if (live.some(c => c.person)) continue; for (const c of live) { c.tool += d / live.length / 1e3; turns[c.turn].tool += d / live.length / 1e3; } }
    else { const o = ownerOf(msgs, b); turns[o < 0 ? 0 : o].model += d / 1e3; }
  }
  for (const t of turns) { const cs = t.calls; t.cls = !cs.length ? 'talk' : cs.some(c => c.cls === 'write') ? 'write' : cs.some(c => c.cls === 'hand') ? 'hand' : cs.some(c => c.cls === 'run') ? 'run' : cs.every(c => c.cls === 'look') ? 'look' : 'other'; }
  return { turns, calls, gap: gap / 1e3, idle: idle / 1e3 };
}

// ---- the population
const rows = []; const Wtot = [];
for (const j of J) {
  const threads = [j.main, ...j.helpers]; const files = new Set(threads.flatMap(th => writes(th, j.t0, j.t1))); if (!files.size) continue;
  const Wm = jobActive(j); const W = Wm + j.helpers.reduce((a, h) => a + threadActive(h), 0); if (W <= 0) continue;
  const fws = threads.map(th => firstWriteT(th, j.t0, j.t1)).filter(x => x !== null); const fwJob = Math.min(...fws);
  const ths = [{ th: j.main, ...profile(j.main, j.t0, j.t1), main: true }, ...j.helpers.map(h => ({ th: h, ...profile(h, -Infinity, Infinity), main: false }))];
  rows.push({ j, W, band: bandOf(W), fwJob, ths });
}
console.error('jobs', rows.length);

// ---- per-job figures
const writeNames = (t) => { const n = new Set(t.calls.filter(c => c.cls === 'write').map(c => c.u[2])); return n; };
for (const r of rows) {
  const A = Object.fromEntries(CLS.map(c => [c, { model: 0, tool: 0, turns: 0 }])); let acc = 0, longTool = 0, longToolByKind = {};
  const runs = []; const wt = { n: 0, out: 0, model: 0, writeOnly: 0, editOnly: 0, both: 0, other: 0 }; const restOut = { out: 0, model: 0 }; const floor = [];
  let frontLook = 0, frontLookThread = 0, betweenLook = 0, lookAfterLast = 0; const oneTime = { files: 0, oneTimeFiles: 0, lookSec: 0, oneTimeSec: 0, readCalls: 0 };
  for (const th of r.ths) {
    const ts = th.turns; for (const t of ts) { const a = A[t.cls]; a.model += t.model; a.tool += t.tool; a.turns++; acc += t.model + t.tool; }
    for (const c of th.calls) if (c.dur > 60 && !c.person) { longTool += c.tool; const k = c.cls === 'hand' ? 'hand' : c.u[3]; longToolByKind[k] = (longToolByKind[k] || 0) + c.tool; }
    // runs
    for (let i = 0; i < ts.length;) { if (ts[i].cls !== 'look') { i++; continue; } let k = i; while (k < ts.length && ts[k].cls === 'look') k++; const seg = ts.slice(i, k); const mt = seg.map(t => t.model); const mx = Math.max(...mt); runs.push({ len: seg.length, sec: sum(seg.map(t => t.model + t.tool)), model: sum(mt), ceil: seg.length >= 2 ? sum(mt) - mx : 0 }); i = k; }
    // write turns, floor
    for (const t of ts) {
      if (t.cls === 'write') { wt.n++; wt.out += t.out; wt.model += t.model; const nm = writeNames(t); const w = nm.has('Write'), e = nm.has('Edit') || nm.has('MultiEdit'); if (w && e) wt.both++; else if (w) wt.writeOnly++; else if (e) wt.editOnly++; else wt.other++; }
      else { restOut.out += t.out; restOut.model += t.model; }
      if (t.out < 100 && t.model > 0) floor.push([t.model, t.ctx]);
    }
    // front and between writes
    const wi = ts.map((t, i) => t.cls === 'write' ? i : -1).filter(i => i >= 0);
    if (wi.length) {
      const f = wi[0], l = wi[wi.length - 1];
      for (let i = 0; i < ts.length; i++) { const t = ts[i]; if (t.cls !== 'look') continue; const sec = t.model + t.tool; if (i < f) frontLookThread += sec; else if (i < l) betweenLook += sec; else lookAfterLast += sec; if (t.t < r.fwJob) frontLook += sec; }
    } else for (const t of ts) if (t.cls === 'look' && t.t < r.fwJob) frontLook += t.model + t.tool;
  }
  // looked at but not used (reads, whole job, all threads)
  const all = []; const writtenSet = new Set(); const callTime = (c, th) => { const t = th.turns[c.turn]; return c.tool + (t.calls.length ? t.model / t.calls.length : 0); };
  for (const th of r.ths) for (const c of th.calls) { const cwd = th.th.cwd; const pths = (c.u[4] || []).map(p => norm(p, cwd)).filter(Boolean); const cmd = (c.u[5]?.cmd || '').toLowerCase().replace(/\\/g, '/'); all.push({ c, th, s: c.s, pths, cmd, sec: callTime(c, th) }); if (c.cls === 'write') for (const p of pths) writtenSet.add(p); }
  all.sort((a, b) => a.s - b.s); const lastNamed = new Map(); const lastCmdTok = new Map();
  for (const a of all) { for (const p of a.pths) lastNamed.set(p, Math.max(lastNamed.get(p) || 0, a.s + (a.c.cls === 'look' && a.c.u[3] === 'read' ? 0 : 0))); if (a.cmd) for (const m of a.cmd.matchAll(/[\w.\-@]+\.[a-z0-9]{1,5}\b/g)) lastCmdTok.set(m[0], Math.max(lastCmdTok.get(m[0]) || 0, a.s)); }
  const nth = new Map(); for (const a of all) for (const p of a.pths) nth.set(p, (nth.get(p) || 0) + 1);
  const seen = new Set();
  for (const a of all) if (a.c.u[3] === 'read' && a.pths.length) { const p = a.pths[0]; oneTime.readCalls++; if (seen.has(p)) continue; seen.add(p); oneTime.files++; oneTime.lookSec += a.sec;
    const base = p.split('/').pop(); const again = (nth.get(p) || 0) > 1 || (lastCmdTok.get(base) || 0) > a.s;
    if (!again && !writtenSet.has(p)) { oneTime.oneTimeFiles++; oneTime.oneTimeSec += a.sec; } }
  Object.assign(r, { A, acc, longTool, longToolByKind, runs, wt, restOut, floor, frontLook, frontLookThread, betweenLook, lookAfterLast, oneTime, turns: sum(r.ths.map(t => t.turns.length)), gap: sum(r.ths.map(t => t.gap)), idle: sum(r.ths.map(t => t.idle)) });
}

// ---- helper wait: a foreground helper's last event to the lead's result and the lead's next turn
const waits = [];
for (const r of rows) {
  const byTh = new Map(r.j.helpers.map(h => [h, true]));
  for (const h of r.j.helpers) { if (!h.spawn || !h.parent) continue; const p = h.parent; const rr = p.res.find(x => x[1] === h.spawn[1]); if (!rr) continue; const ev = [...h.msgs.map(m => m[0]), ...h.uses.map(u => u[0]), ...h.res.map(x => x[0])]; if (!ev.length) continue; const last = Math.max(...ev);
    const nm = p.msgs.filter(m => m[0] > rr[0]).reduce((a, m) => Math.min(a, m[0]), Infinity); const asyncR = rr[3]?.async || h.spawn[5]?.bg;
    waits.push({ band: r.band, async: !!asyncR, lastToResult: (rr[0] - last) / 1e3, resultToNextTurn: Number.isFinite(nm) ? (nm - rr[0]) / 1e3 : null }); }
}
// background helpers: the lead is told by a notice; take the first notice of the parent after the helper's last event
let bgRead = 0; const bgW = [];
for (const r of rows) for (const h of r.j.helpers) { if (!h.spawn || !h.parent) continue; const rr = h.parent.res.find(x => x[1] === h.spawn[1]); const asyncR = rr && (rr[3]?.async || h.spawn[5]?.bg); if (!asyncR) continue;
  const ev = [...h.msgs.map(m => m[0]), ...h.uses.map(u => u[0]), ...h.res.map(x => x[0])]; if (!ev.length) continue; const last = Math.max(...ev); const id = rr[3]?.agentId || rr[3]?.bgId;
  const n = h.parent.notifs.find(x => x[0] >= last && (!id || String(x[1]) === String(id))); if (n) { bgRead++; const nm = h.parent.msgs.filter(m => m[0] > n[0]).reduce((a, m) => Math.min(a, m[0]), Infinity); bgW.push({ lastToNotice: (n[0] - last) / 1e3, noticeToNextTurn: Number.isFinite(nm) ? (nm - n[0]) / 1e3 : null }); } }

// ---- groups
const groups = { all: rows }; for (const b of BANDS) groups[b[0]] = rows.filter(r => r.band === b[0]);
const summary = { jobs: rows.length, shellLookPattern: PATTERN_TEXT, groups: {} };
for (const [gname, rs] of Object.entries(groups)) {
  if (!rs.length) continue; const Wsum = sum(rs.map(r => r.W)); const g = { n: rs.length, totalWMinutes: rd(Wsum / 60, 0), medianWMinutes: rd(pct(rs.map(r => r.W), .5) / 60, 1), accountedShareOfW: rd(sum(rs.map(r => r.acc)) / Wsum), skippedGapHours: rd(sum(rs.map(r => r.gap)) / 3600, 0), idleBeforeNoticeShareOfW: rd(sum(rs.map(r => r.idle)) / Wsum) };
  // 1-2
  g.byClass = {}; for (const c of CLS) { const m = sum(rs.map(r => r.A[c].model)), t = sum(rs.map(r => r.A[c].tool));
    g.byClass[c] = { pooledShareOfW: rd((m + t) / Wsum), modelShare: rd(m / Wsum), toolShare: rd(t / Wsum), perJobMedianShareOfW: rd(pct(rs.map(r => (r.A[c].model + r.A[c].tool) / r.W), .5)), turnsPerJob: S(rs.map(r => r.A[c].turns), 0), turnsTotal: sum(rs.map(r => r.A[c].turns)), secondsPerTurn: rd((m + t) / Math.max(1, sum(rs.map(r => r.A[c].turns))), 1) }; }
  g.turnsPerJob = S(rs.map(r => r.turns), 0);
  // 3
  const runs = rs.flatMap(r => r.runs); const multi = runs.filter(x => x.len >= 2);
  g.lookingRuns = { runs: runs.length, runsOf2OrMore: multi.length, lengthTurns: S(runs.map(x => x.len), 0), lengthTurnsOf2plus: S(multi.map(x => x.len), 0), seconds: S(runs.map(x => x.sec)), secondsOf2plus: S(multi.map(x => x.sec)), shareOfWInRunsOf2plus: rd(sum(multi.map(x => x.sec)) / Wsum), shareOfWInRunsOf1: rd(sum(runs.filter(x => x.len === 1).map(x => x.sec)) / Wsum),
    ceilingModelShareOfW: rd(sum(runs.map(x => x.ceil)) / Wsum), ceilingPerJobMedian: rd(pct(rs.map(r => sum(r.runs.map(x => x.ceil)) / r.W), .5)), ceilingPerJobP90: rd(pct(rs.map(r => sum(r.runs.map(x => x.ceil)) / r.W), .9)) };
  // 4
  const wo = sum(rs.map(r => r.wt.out)), wm = sum(rs.map(r => r.wt.model)), ro = sum(rs.map(r => r.restOut.out)), rm = sum(rs.map(r => r.restOut.model)), wn = sum(rs.map(r => r.wt.n));
  g.outputSpeed = { writeTurns: wn, writeTokPerModelSec: rd(wo / wm, 1), otherTokPerModelSec: rd(ro / rm, 1), writeTurnModelShareOfW: rd(wm / Wsum), writeTurnModelShareOfW_perJobMedian: rd(pct(rs.map(r => r.wt.model / r.W), .5)), outTokensPerWriteTurn: rd(wo / Math.max(1, wn), 0),
    writeTurnsWholeFile_Write: rd(sum(rs.map(r => r.wt.writeOnly)) / Math.max(1, wn)), writeTurnsPatch_Edit: rd(sum(rs.map(r => r.wt.editOnly)) / Math.max(1, wn)), writeTurnsBoth: rd(sum(rs.map(r => r.wt.both)) / Math.max(1, wn)), writeTurnsOtherEdit: rd(sum(rs.map(r => r.wt.other)) / Math.max(1, wn)) };
  // 5
  const fl = rs.flatMap(r => r.floor); const fb = (lo, hi) => fl.filter(x => x[1] >= lo && x[1] < hi).map(x => x[0]);
  const bandsF = { '<50K': [0, 5e4], '50-100K': [5e4, 1e5], '100-200K': [1e5, 2e5], '>200K': [2e5, 1e12] };
  g.perTurnFloor = { turnsUnder100Out: fl.length, all: S(fl.map(x => x[0])), byContext: Object.fromEntries(Object.entries(bandsF).map(([k, [lo, hi]]) => [k, S(fb(lo, hi))])), shareOfWInUnder100Turns: rd(sum(fl.map(x => x[0])) / Wsum) };
  // 6
  const lk = {}; for (const r of rs) for (const [k, v] of Object.entries(r.longToolByKind)) lk[k] = (lk[k] || 0) + v;
  g.waiting = { callsOver60sToolShareOfW: rd(sum(rs.map(r => r.longTool)) / Wsum), excludingHelperCallsShareOfW: rd((sum(rs.map(r => r.longTool)) - (lk.hand || 0)) / Wsum), byKindShareOfW: Object.fromEntries(Object.entries(lk).map(([k, v]) => [k, rd(v / Wsum)])), allToolShareOfW: rd(sum(rs.map(r => CLS.reduce((a, c) => a + r.A[c].tool, 0))) / Wsum) };
  // 7
  g.frontAndBetween = { frontLookJobFirstWriteShareOfW: rd(sum(rs.map(r => r.frontLook)) / Wsum), frontLookEachThreadFirstWriteShareOfW: rd(sum(rs.map(r => r.frontLookThread)) / Wsum), betweenWritesLookShareOfW: rd(sum(rs.map(r => r.betweenLook)) / Wsum), lookAfterLastWriteShareOfW: rd(sum(rs.map(r => r.lookAfterLast)) / Wsum),
    perJobMedian: { front: rd(pct(rs.map(r => r.frontLook / r.W), .5)), frontThread: rd(pct(rs.map(r => r.frontLookThread / r.W), .5)), between: rd(pct(rs.map(r => r.betweenLook / r.W), .5)) } };
  // 8
  const o = { files: sum(rs.map(r => r.oneTime.files)), one: sum(rs.map(r => r.oneTime.oneTimeFiles)), ls: sum(rs.map(r => r.oneTime.lookSec)), os: sum(rs.map(r => r.oneTime.oneTimeSec)), calls: sum(rs.map(r => r.oneTime.readCalls)) };
  g.lookedNotUsed = { readCalls: o.calls, distinctFilesRead: o.files, oneTimeFiles: o.one, oneTimeShareOfFiles: rd(o.one / Math.max(1, o.files)), seconds_ofFirstReads: rd(o.ls, 0), oneTimeSeconds: rd(o.os, 0), oneTimeShareOfFirstReadTime: rd(o.os / Math.max(1, o.ls)), oneTimeShareOfW: rd(o.os / Wsum), perJobMedianShareOfFiles: rd(pct(rs.filter(r => r.oneTime.files).map(r => r.oneTime.oneTimeFiles / r.oneTime.files), .5)) };
  summary.groups[gname] = g;
}
const wl = waits.filter(x => !x.async);
summary.helperWait = { foreground: { n: wl.length, lastEventToResultSeconds: S(wl.map(x => x.lastToResult)), resultToLeadNextTurnSeconds: S(wl.filter(x => x.resultToNextTurn !== null).map(x => x.resultToNextTurn)) }, backgroundHelpers: { total: waits.filter(x => x.async).length, noticeFound: bgRead, lastEventToNoticeSeconds: S(bgW.map(x => x.lastToNotice)), noticeToLeadNextTurnSeconds: S(bgW.filter(x => x.noticeToNextTurn !== null).map(x => x.noticeToNextTurn)) } };
out('count14-job-profile', { summary });
