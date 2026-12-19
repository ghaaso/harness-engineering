// Count 15 (kit start round, 1 December 2026): what the front and the largest piece are made of. Held transcripts only. Reuses count 14 turn classes, time sweep and job set.
// Population: count 7's writing jobs (a job with at least one written file over its main thread and helpers); W as count 7's
// W (main window by activeTS plus every helper thread whole). A turn = one message id with its calls (calls given to the last
// message at or before the call's time). Time inside a thread is swept as in count 13: an instant with a call in flight is
// tool time (split equally among the calls in flight, each to its own turn), any other instant is model time, given to the turn
// whose message is the last at or before the next event. Intervals over 30 minutes are skipped; instants where only a question
// to the person is in flight are skipped.
import { loadThreads, buildJobs, writes, SIZE, jobActive, threadActive, firstWriteT, norm, ctxOf, out, GAP, frontOf, events, active } from './lib.mjs';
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

// ================= count 15 =================
const GITSTATE = /(^|[;&|\n(]\s*)git(\s+-C\s+\S+|\s+-c\s+\S+)*\s+(add|commit|checkout|switch|merge|rebase|push|pull|stash(?!\s+list)|reset|cherry-pick|restore|apply|am|fetch|clone|mv|rm|init|worktree\s+(add|remove)|branch\s+-[dDmM]|tag\s+\S|update-ref|clean)\b/i;
const WAITRE = /\bsleep\b|Start-Sleep|\buntil\b|\bwhile\b|timeout\s+\/t|Wait-Process/i;
const DOCKERRE = /\bdocker\b/i;
const rows = [];
for (const j of J) {
  const threads = [j.main, ...j.helpers]; const fileSet = new Set(threads.flatMap(th => writes(th, j.t0, j.t1))); if (!fileSet.size) continue;
  const Wm = jobActive(j); const W = Wm + j.helpers.reduce((a, h) => a + threadActive(h), 0); if (W <= 0) continue;
  const fws = threads.map(th => firstWriteT(th, j.t0, j.t1)).filter(x => x !== null); const fwJob = Math.min(...fws);
  const fwMain = firstWriteT(j.main, j.t0, j.t1);
  const ths = [{ th: j.main, ...profile(j.main, j.t0, j.t1), main: true }, ...j.helpers.map(h => ({ th: h, ...profile(h, -Infinity, Infinity), main: false }))];
  rows.push({ j, W, band: bandOf(W), fwJob, fwMain, files: fileSet, ths, F: frontOf(j, fwJob) });
}
console.error('jobs', rows.length);
const sumT = (ts) => sum(ts.map(t => t.model + t.tool));

// ---- item 1: the front
for (const r of rows) {
  const { j } = r; const fr = profile(j.main, j.t0, r.fwJob); const front = Object.fromEntries(CLS.map(c => [c, { model: 0, tool: 0, turns: 0 }])); let out = 0;
  for (const t of fr.turns) { const a = front[t.cls]; a.model += t.model; a.tool += t.tool; a.turns++; out += t.out; }
  const helperStarts = j.main.uses.filter(u => u[3] === 'helper' && u[0] >= j.t0 && u[0] < j.t1).map(u => u[0]); const h1 = helperStarts.length ? Math.min(...helperStarts) : null;
  const total = sum(CLS.map(c => front[c].model + front[c].tool)); let after = 0;
  if (h1 !== null && h1 < r.fwJob) { const f2 = profile(j.main, h1, r.fwJob); after = sumT(f2.turns); }
  r.front = { by: front, total, turns: fr.turns.length, out, h1, hasHelperBeforeWrite: h1 !== null && h1 < r.fwJob, after, fwHelper: j.helpers.length > 0 ? (r.fwMain === null || r.fwJob < r.fwMain) : null };
}

// ---- item 2: split other
const ORDER = ['git state', 'shell writes a file', 'session tools (mcp__ session/start/send)', 'task, plan, monitor, skill tools', 'browser tools (mcp__)', 'other mcp__ tools', 'asks the person', 'shell in background', 'shell other (no write, no code)', 'other tool'];
function otherCat(c) {
  const [, , name, kind, , x] = c.u; const cmd = x?.cmd || '';
  if (kind === 'shell') { if (GITSTATE.test(cmd)) return 'git state'; if (x?.shw) return 'shell writes a file'; if (x?.bg) return 'shell in background'; return 'shell other (no write, no code)'; }
  if (kind === 'person') return 'asks the person';
  if (/^mcp__/.test(name)) { if (/chrome|browser|playwright|puppeteer|computer/i.test(name)) return 'browser tools (mcp__)'; if (/session|task|peer|message|list_|get_|read_|search_/i.test(name)) return 'session tools (mcp__ session/start/send)'; return 'other mcp__ tools'; }
  if (/^(Task|Todo|ExitPlan|EnterPlan|Skill|Monitor|BashOutput|KillShell|ScheduleWakeup|Cron|Notebook)/.test(name)) return 'task, plan, monitor, skill tools';
  return 'other tool';
}
const otherNames = new Map(), otherShellFirst = new Map();
for (const r of rows) {
  const O = Object.fromEntries(ORDER.map(k => [k, 0])); let mixedLook = 0, total = 0;
  for (const th of r.ths) for (const t of th.turns) if (t.cls === 'other') {
    const cs = t.calls.filter(c => c.cls === 'other'); const cats = cs.map(otherCat); const cat = ORDER.find(k => cats.includes(k)) || 'other tool'; const sec = t.model + t.tool; O[cat] += sec; total += sec;
    if (t.calls.some(c => c.cls === 'look')) mixedLook += sec;
    for (const c of cs) { const k = c.u[2] + ' [' + otherCat(c) + ']'; otherNames.set(k, (otherNames.get(k) || 0) + sec / cs.length);
      if (otherCat(c) === 'shell other (no write, no code)' || otherCat(c) === 'shell in background') { const w = (c.u[5]?.cmd || '').trim().split(/\s+/).slice(0, 2).join(' ').slice(0, 40); otherShellFirst.set(w, (otherShellFirst.get(w) || 0) + sec / cs.length); } }
  }
  r.other = { O, mixedLook, total };
}

// ---- item 3: long commands
const KINDS = ['wait or sleep loop', 'docker', 'test', 'build', 'script or model run', 'shell other', 'helper waited on', 'web', 'other tool'];
const longKind = (c) => { const [, , name, kind, , x] = c.u; const cmd = x?.cmd || ''; if (c.cls === 'hand') return 'helper waited on'; if (kind === 'web') return 'web'; if (kind === 'shell' || kind === 'test' || kind === 'build') { if (WAITRE.test(cmd) && (!x?.runs || /^\s*(sleep|until|while|for)\b|Start-Sleep/.test(cmd))) return 'wait or sleep loop'; if (DOCKERRE.test(cmd)) return 'docker'; if (kind === 'test') return 'test'; if (kind === 'build') return 'build'; if (x?.runs) return 'script or model run'; return 'shell other'; } return 'other tool'; };
const evSorted = (th) => [...th.msgs.map(m => m[0]), ...th.uses.map(u => u[0]), ...th.res.map(x => x[0])].sort((a, b) => a - b);
const anyIn = (arr, a, b) => { let lo = 0, hi = arr.length; while (lo < hi) { const m = (lo + hi) >> 1; if (arr[m] <= a) lo = m + 1; else hi = m; } return lo < arr.length && arr[lo] < b; };
const kindPatterns = {}, kindSamples = {};
for (const r of rows) {
  const evs = r.ths.map(t => evSorted(t.th)); const L = { byKind: {}, fg: 0, bg: 0, fgAlone: 0, fgAloneJob: 0, fgNotAlone: 0, total: 0 }; for (const k of KINDS) L.byKind[k] = { tool: 0, fg: 0, bg: 0, fgAloneThread: 0, fgAloneJob: 0, n: 0 };
  r.ths.forEach((th, ti) => { for (const c of th.calls) if (c.dur > 60 && !c.person) {
    const k = longKind(c); const b = L.byKind[k]; const bg = !!c.u[5]?.bg; b.n++; b.tool += c.tool; L.total += c.tool;
    if (kindSamples[k] === undefined) kindSamples[k] = new Map(); const sk = (c.u[5]?.cmd || c.u[2]).replace(/\s+/g, ' ').slice(0, 70); if (kindSamples[k].size < 4000) kindSamples[k].set(sk, (kindSamples[k].get(sk) || 0) + c.tool);
    if (bg) { b.bg += c.tool; L.bg += c.tool; continue; } b.fg += c.tool; L.fg += c.tool;
    const others = th.calls.some(o => o !== c && o.s < c.e && (o.e > c.s || o.s >= c.s));
    if (!others) { b.fgAloneThread += c.tool; L.fgAlone += c.tool; const jobOther = evs.some((e, i) => i !== ti && anyIn(e, c.s, c.e)); if (!jobOther) { b.fgAloneJob += c.tool; L.fgAloneJob += c.tool; } } else L.fgNotAlone += c.tool;
  } });
  r.long = L;
}
for (const k of Object.keys(kindSamples)) kindPatterns[k] = [...kindSamples[k].entries()].sort((a, b) => b[1] - a[1]).slice(0, 8).map(([p, s]) => [p, Math.round(s)]);

// ---- item 4: the join
const joinRows = [];
for (const r of rows) {
  const { j } = r; const turnAts = new Map(r.ths.map(t => [t.th, new Map(t.turns.map(x => [x.t, x]))])); let lastRet = null;
  for (const h of j.helpers) { const p = h.parent; if (!p || !h.spawn) continue; const rr = p.res.find(x => x[1] === h.spawn[1]); if (!rr) continue;
    const asyncR = rr[3]?.async || h.spawn[5]?.bg; let ret = rr[0]; let kind = 'foreground'; const ev = evSorted(h); if (!ev.length) continue; const last = ev[ev.length - 1];
    if (asyncR) { const id = rr[3]?.agentId || rr[3]?.bgId; const n = p.notifs.find(x => x[0] >= last && (!id || String(x[1]) === String(id))); if (n) { kind = 'background (notice found)'; ret = n[0]; } else { kind = 'background (helper last event, no notice matched)'; ret = last; } }
    const lim = p === j.main ? j.t1 : Infinity; const nm = p.msgs.filter(m => m[0] > ret && m[0] < lim).reduce((a, m) => Math.min(a, m[0]), Infinity); const tt = turnAts.get(p)?.get(nm);
    joinRows.push({ band: r.band, kind, lead: p === j.main ? 'main' : 'helper', toNext: Number.isFinite(nm) ? (nm - ret) / 1e3 : null, model: tt ? tt.model : null, out: tt ? tt.out : null, cls: tt ? tt.cls : null });
    if (p === j.main && (lastRet === null || ret > lastRet)) lastRet = ret; }
  if (lastRet !== null) { const tl = profile(j.main, lastRet, j.t1); r.tail = { turns: tl.turns.length, sec: sumT(tl.turns), byCls: Object.fromEntries(CLS.map(c => [c, sumT(tl.turns.filter(t => t.cls === c))])) }; }
}

// ---- item 5: pieces
for (const r of rows) {
  const pieces = []; const fileInfo = new Map();
  r.ths.forEach((th, ti) => { const E = th.th.uses.filter(u => u[3] === 'edit' && u[0] >= (th.main ? r.j.t0 : -Infinity) && u[0] < (th.main ? r.j.t1 : Infinity)).sort((a, b) => a[0] - b[0]);
    const seen = new Set(); let prev = null; const humans = th.th.humans;
    for (const u of E) { const f = norm(u[4][0], th.th.cwd); if (!f) continue; const fi = fileInfo.get(f) || { edits: 0, threads: new Set() }; fi.edits++; fi.threads.add(ti); fileInfo.set(f, fi);
      const isNew = !seen.has(f); seen.add(f);
      if (prev !== null && isNew && seen.size >= 2 && !humans.some(x => x > prev && x < u[0])) { const ev = events(th.th, prev, u[0] + 1); pieces.push(active(ev, prev)); }
      prev = u[0]; } });
  const fi = [...fileInfo.values()]; r.piece = { pieces, files: fi.length, edits: sum(fi.map(x => x.edits)), once: fi.filter(x => x.edits === 1).length, again: fi.filter(x => x.edits > 1).length, multiThread: fi.filter(x => x.threads.size > 1).length };
}

// ---- aggregation
const groups = { all: rows }; for (const b of BANDS) groups[b[0]] = rows.filter(r => r.band === b[0]);
const share = (rs, f) => { const Ws = sum(rs.map(r => r.W)); return { pooled: rd(sum(rs.map(f)) / Ws), perJobMedian: rd(pct(rs.map(r => f(r) / r.W), .5)) }; };
const summary = { jobs: rows.length, longKindPatterns: kindPatterns, items: {} };
const I = summary.items; for (const k of ['front', 'other', 'long', 'join', 'tail', 'pieces', 'oneFile']) I[k] = {};
const clsSec = (r, c) => r.ths.reduce((a, th) => a + th.turns.filter(t => t.cls === c).reduce((b, t) => b + t.model + t.tool, 0), 0);
for (const [gn, rs] of Object.entries(groups)) {
  if (!rs.length) continue; const n = rs.length; const Wmin = rd(sum(rs.map(r => r.W)) / 60, 0); const WS = sum(rs.map(r => r.W)); const FT = Math.max(1, sum(rs.map(r => r.front.total)));
  // 1
  const f = { n, totalWMinutes: Wmin, frontShareOfW: share(rs, r => r.F), frontByProfileShareOfW: share(rs, r => r.front.total), frontSecondsPerJob: S(rs.map(r => r.F), 0), byClass: {} };
  for (const c of CLS) f.byClass[c] = { shareOfFront: rd(sum(rs.map(r => r.front.by[c].model + r.front.by[c].tool)) / FT), modelShareOfFront: rd(sum(rs.map(r => r.front.by[c].model)) / FT), toolShareOfFront: rd(sum(rs.map(r => r.front.by[c].tool)) / FT), shareOfW: share(rs, r => r.front.by[c].model + r.front.by[c].tool), perJobMedianShareOfFront: rd(pct(rs.filter(r => r.front.total > 0).map(r => (r.front.by[c].model + r.front.by[c].tool) / r.front.total), .5)) };
  f.modelShareOfFront = rd(sum(rs.map(r => sum(CLS.map(c => r.front.by[c].model)))) / FT);
  f.turnsInFront = S(rs.map(r => r.front.turns), 0); f.outputTokensInFront = S(rs.map(r => r.front.out), 0); f.outputTokensInFrontTotal = sum(rs.map(r => r.front.out));
  const hb = rs.filter(r => r.front.hasHelperBeforeWrite);
  f.leadStartedHelperBeforeWrite = { jobs: hb.length, shareOfJobs: rd(hb.length / n), shareOfFrontAfterFirstHelperStart_pooledOverThoseJobs: rd(sum(hb.map(r => r.front.after)) / Math.max(1, sum(hb.map(r => r.front.total)))), perJobMedian: rd(pct(hb.map(r => r.front.after / Math.max(1, r.front.total)), .5)), pooledOverAllJobs: rd(sum(rs.map(r => r.front.after)) / FT) };
  const wh = rs.filter(r => r.front.fwHelper !== null); f.jobsWithHelpers = { jobs: wh.length, firstWriteWasAHelpers: wh.filter(r => r.front.fwHelper).length, share: rd(wh.filter(r => r.front.fwHelper).length / Math.max(1, wh.length)) };
  I.front[gn] = f;
  // 2
  const o = { n, otherShareOfW: share(rs, r => r.other.total), mixedWithLookShareOfW: share(rs, r => r.other.mixedLook), cats: {} }; for (const k of ORDER) o.cats[k] = share(rs, r => r.other.O[k]); I.other[gn] = o;
  // 3
  const l = { n, longToolShareOfW: share(rs, r => r.long.total), foreground: share(rs, r => r.long.fg), background: share(rs, r => r.long.bg), fgOtherCallsMeanwhile: share(rs, r => r.long.fgNotAlone), fgThreadAlone: share(rs, r => r.long.fgAlone), fgWholeJobAlone: share(rs, r => r.long.fgAloneJob), byKind: {} };
  for (const k of KINDS) l.byKind[k] = { calls: sum(rs.map(r => r.long.byKind[k].n)), shareOfW: share(rs, r => r.long.byKind[k].tool), foregroundShareOfW: rd(sum(rs.map(r => r.long.byKind[k].fg)) / WS), backgroundShareOfW: rd(sum(rs.map(r => r.long.byKind[k].bg)) / WS), fgThreadAloneShareOfW: rd(sum(rs.map(r => r.long.byKind[k].fgAloneThread)) / WS), fgWholeJobAloneShareOfW: rd(sum(rs.map(r => r.long.byKind[k].fgAloneJob)) / WS) };
  I.long[gn] = l;
  // 4
  const jr = joinRows.filter(x => gn === 'all' || x.band === gn);
  const mk = (a) => ({ n: a.length, toNextTurnSeconds: S(a.filter(x => x.toNext !== null).map(x => x.toNext)), nextTurnModelSeconds: S(a.filter(x => x.model !== null).map(x => x.model)), nextTurnOutputTokens: S(a.filter(x => x.out !== null).map(x => x.out), 0), nextTurnClassShares: Object.fromEntries(CLS.map(c => [c, rd(a.filter(x => x.cls === c).length / Math.max(1, a.filter(x => x.cls).length))])) });
  I.join[gn] = { all: mk(jr), foreground: mk(jr.filter(x => x.kind === 'foreground')), background: mk(jr.filter(x => x.kind.startsWith('background'))), backgroundNoticeFound: mk(jr.filter(x => x.kind === 'background (notice found)')), leadIsMain: mk(jr.filter(x => x.lead === 'main')) };
  const tr = rs.filter(r => r.tail);
  I.tail[gn] = { jobsWithHelperResults: tr.length, ofJobs: n, tailTurnsPerJob: S(tr.map(r => r.tail.turns), 0), tailSecondsPerJob: S(tr.map(r => r.tail.sec), 0), tailShareOfW_pooledOverThoseJobs: rd(sum(tr.map(r => r.tail.sec)) / Math.max(1, sum(tr.map(r => r.W)))), tailShareOfW_perJobMedian: rd(pct(tr.map(r => r.tail.sec / r.W), .5)), tailShareOfW_pooledOverAllJobs: rd(sum(tr.map(r => r.tail.sec)) / WS), tailByClassShareOfTail: Object.fromEntries(CLS.map(c => [c, rd(sum(tr.map(r => r.tail.byCls[c])) / Math.max(1, sum(tr.map(r => r.tail.sec))))])) };
  // 5
  const pj = rs.filter(r => r.piece.pieces.length >= 1); const ratio = pj.map(r => Math.max(...r.piece.pieces) / Math.max(1e-9, sum(r.piece.pieces) / r.piece.pieces.length)); const hold = pj.map(r => Math.min(1, Math.max(...r.piece.pieces) / Math.max(1, r.W - r.F)));
  const allP = rs.flatMap(r => r.piece.pieces); const fsum = sum(rs.map(r => r.piece.files));
  I.pieces[gn] = { n, jobsWithAtLeastOneTimedPiece: pj.length, jobsWithAtLeastTwoTimedPieces: rs.filter(r => r.piece.pieces.length >= 2).length, pieceSeconds: S(allP, 1), largestOverMean: S(ratio, 2), largestShareOfWAfterF: S(hold, 3), largestShareOfWAfterF_pooled: rd(sum(pj.map(r => Math.max(...r.piece.pieces))) / Math.max(1, sum(pj.map(r => r.W - r.F)))), largestSecondsPerJob: S(pj.map(r => Math.max(...r.piece.pieces)), 0), filesPerJob: S(rs.map(r => r.piece.files), 0), editCallsPerFile: rd(sum(rs.map(r => r.piece.edits)) / Math.max(1, fsum), 2), editCallsPerFilePerJobMedian: rd(pct(rs.map(r => r.piece.edits / r.piece.files), .5), 2), filesWrittenOnce: rd(sum(rs.map(r => r.piece.once)) / Math.max(1, fsum)), filesEditedAgain: rd(sum(rs.map(r => r.piece.again)) / Math.max(1, fsum)), filesByMoreThanOneThread: rd(sum(rs.map(r => r.piece.multiThread)) / Math.max(1, fsum)), filesTotal: fsum };
  // 6
  const os = rs.filter(r => r.files.size === 1);
  if (os.length) { const Wo = sum(os.map(r => r.W)); I.oneFile[gn] = { jobs: os.length, shareOfJobs: rd(os.length / n), shareOfAllWHours: rd(Wo / WS), medianWMinutes: rd(pct(os.map(r => r.W), .5) / 60, 1), byClass: Object.fromEntries(CLS.map(c => [c, { pooledShareOfW: rd(sum(os.map(r => clsSec(r, c))) / Wo), perJobMedianShareOfW: rd(pct(os.map(r => clsSec(r, c) / r.W), .5)) }])), writeTurnsPerJob: S(os.map(r => sum(r.ths.map(th => th.turns.filter(t => t.cls === 'write').length))), 0), editCallsPerJob: S(os.map(r => r.piece.edits), 0), frontShareOfW: share(os, r => r.F) }; }
}
summary.otherTopCalls = [...otherNames.entries()].sort((a, b) => b[1] - a[1]).slice(0, 25).map(([k, v]) => [k, Math.round(v)]);
summary.otherShellFirstWords = [...otherShellFirst.entries()].sort((a, b) => b[1] - a[1]).slice(0, 25).map(([k, v]) => [k, Math.round(v)]);
summary.patterns = { gitState: GITSTATE.source, wait: WAITRE.source, docker: DOCKERRE.source, shellWrite: 'extract.mjs SHWRITE flag (x.shw)', longKindOrder: 'helper > web > wait/sleep (and not a code run, or the command starts with sleep/until/while/for/Start-Sleep) > docker > test > build > script or model run (x.runs) > shell other > other tool' };
out('count15-ceiling-parts', { summary });
