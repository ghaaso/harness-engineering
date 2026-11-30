// Second drawing: the first drawing's extractor (../extract.mjs) with the structure fields kept; made by patch.mjs.
// Plan view, proof of concept: transcripts -> data.json (and data.js for the static page).
// Run: node extract.mjs            (reads the transcripts of the six sessions named below; writes nothing elsewhere)
// "The plan" = the session's task list as recorded by every update_plan call (items / advance / done / start).
// A step's work = the tool calls made while that step was in progress (matched by time; calls sent in the same
// message as a plan change count for the step that change starts).
import fs from 'node:fs';
import path from 'node:path';
import { measureSession, measureGroup } from './structure.mjs';

const ROOT = 'C:/Users/User/.claude/projects/C--Users-User-Documents-projects-harness-engineering';
const OUT = path.dirname(new URL(import.meta.url).pathname).replace(/^\/([A-Za-z]:)/, '$1');
// One piece of work: the session tool, from the round 9 design to the move to Rust. Each entry: the transcript
// files of one session (a session that ran out of window continues in a second file).
const GROUP = [
  ['2161cf88'], ['a3167e3c'], ['c448ee79'], ['cf4dea8a'], ['5fad4d6f', 'e2d4eef2'], ['d6598278'],
];
const RENAME_MIN = 0.5;          // a reworded step is the same step when more than half of its words stay (not measured)
const LIVE_MS = 6 * 60 * 1000;   // a session whose transcript, or a helper of it, was written to in the last 6 minutes is running

const all = fs.readdirSync(ROOT);
const fileOf = id => all.find(x => x.startsWith(id) && x.endsWith('.jsonl'));
const readLines = f => fs.readFileSync(f, 'utf8').split('\n').filter(Boolean).map(l => { try { return JSON.parse(l) } catch { return null } }).filter(Boolean);
const T = s => Date.parse(s);
const words = s => new Set(s.toLowerCase().replace(/[^a-z0-9. ]/g, ' ').split(/\s+/).filter(w => w.length > 3).map(w => w.replace(/s$/, '')));
const overlap = (a, b) => { const A = words(a), B = words(b); let n = 0; for (const w of A) if (B.has(w)) n++; return n / Math.max(1, Math.min(A.size, B.size)) };
const tok = u => u ? (u.input_tokens || 0) + (u.cache_creation_input_tokens || 0) + (u.cache_read_input_tokens || 0) + (u.output_tokens || 0) : 0;
const shortPath = p => String(p || '').replace(/\\/g, '/').split('/').slice(-2).join('/');
const plain = s => String(s || '').replace(/<system-reminder>[\s\S]*?<\/system-reminder>/g, '').replace(/<pasted_content[^>]*>/g, '').replace(/\s+/g, ' ').trim();

// ---- one transcript (a session's own, or a helper's) -> its calls, results, tokens
function readTranscript(files) {
  const calls = [], results = new Map(), usage = new Map(), humans = []; let first, last, title = '', model = '';
  const seen = new Set();
  for (const f of files) for (const o of readLines(f)) {
    const t = o.timestamp ? T(o.timestamp) : null;
    if (t && o.type !== 'custom-title') { first = Math.min(first ?? t, t); last = Math.max(last ?? t, t) }
    if (o.customTitle) title = o.customTitle;
    if (o.type === 'assistant' && o.message) {
      if (o.message.usage && o.message.id) usage.set(o.message.id, { t, n: tok(o.message.usage), out: o.message.usage.output_tokens || 0 });
      if (o.message.model && !/synthetic/.test(o.message.model)) model = o.message.model;
      for (const c of o.message.content || []) if (c.type === 'tool_use' && !seen.has(c.id)) { seen.add(c.id); calls.push({ id: c.id, name: c.name, input: c.input || {}, t, msg: o.message.id }) }
    } else if (o.type === 'user' && o.message) {
      const cont = o.message.content;
      if (Array.isArray(cont)) for (const c of cont) if (c.type === 'tool_result') {
        const txt = typeof c.content === 'string' ? c.content : (c.content || []).map(x => x.text || '').join(' ');
        results.set(c.tool_use_id, { err: !!c.is_error, text: txt.slice(0, 220), r: o.toolUseResult });
      }
      if (!o.toolUseResult && !o.isMeta) {
        const txt = plain(typeof cont === 'string' ? cont : (cont || []).filter(c => c.type === 'text').map(c => c.text).join(' '));
        if (txt && !txt.startsWith('<') && !/^\[?(Request interrupted|Tool|Caveat)/.test(txt)) humans.push({ t, text: txt });
      }
    }
  }
  // a plan call takes the earliest time of the calls sent in its message, and is applied before them
  const byMsg = new Map(); for (const c of calls) byMsg.set(c.msg, Math.min(byMsg.get(c.msg) ?? Infinity, c.t));
  for (const c of calls) { c.plan = c.name.endsWith('update_plan'); if (c.plan) c.t = byMsg.get(c.msg) }
  calls.sort((a, b) => a.t - b.t || (b.plan - a.plan));
  return { calls, results, usage, humans, first, last, title, model };
}

function fileChange(c, res) {
  const r = res?.r || {}; const p = c.input.file_path || c.input.notebook_path || '';
  if (c.name === 'Write') return { path: p, how: r.type === 'update' ? 'rewritten' : 'created', add: String(c.input.content || '').split('\n').length, del: 0 };
  let add = 0, del = 0; for (const h of r.structuredPatch || []) for (const l of h.lines || []) { if (l[0] === '+') add++; else if (l[0] === '-') del++ }
  return { path: p, how: 'edited', add, del };
}
// a check is told from other commands by the wording of its description only
const isCheck = s => /\b(run|ran|runs|take|took|re-?run|shoot)\b.*\b(tests?|checks?|screenshots?|shots?|frames?)\b|\b(verify|lint|smoke|clippy)\b/i.test(s);
function workOf(calls, results) { // files changed, commands, reads from a list of calls
  const files = new Map(), commands = []; let reads = 0;
  for (const c of calls) {
    const res = results.get(c.id);
    if (c.name === 'Write' || c.name === 'Edit') {
      if (res?.err) continue; const ch = fileChange(c, res); const k = ch.path.toLowerCase(); const e = files.get(k) || { path: ch.path, short: shortPath(ch.path), how: ch.how, times: 0, add: 0, del: 0 };
      e.times++; e.add += ch.add; e.del += ch.del; if (ch.how === 'created' && e.times > 1) e.how = e.how === 'created' ? 'created' : e.how; if (ch.how === 'edited' && e.how !== 'created') e.how = 'edited'; files.set(k, e);
    } else if (c.name === 'Bash' || c.name === 'PowerShell') {
      const d = c.input.description || String(c.input.command || '').slice(0, 70);
      commands.push({ t: c.t, text: d, check: isCheck(d), failed: !!res?.err });
    } else if (c.name === 'Read' || c.name === 'Grep' || c.name === 'Glob') reads++;
  }
  return { files: [...files.values()], commands, reads };
}

function readHelpers(id) { // helper transcripts of a session, keyed by the tool call that started them
  const dir = path.join(ROOT, id, 'subagents'); const m = new Map(); if (!fs.existsSync(dir)) return m;
  for (const f of fs.readdirSync(dir)) if (f.endsWith('.meta.json')) {
    let meta; try { meta = JSON.parse(fs.readFileSync(path.join(dir, f), 'utf8')) } catch { continue }
    const tf = path.join(dir, f.replace('.meta.json', '.jsonl')); if (!fs.existsSync(tf) || !meta.toolUseId) continue;
    const tr = readTranscript([tf]); const w = workOf(tr.calls, tr.results); let n = 0; for (const u of tr.usage.values()) n += u.n;
    m.set(meta.toolUseId, { finished: !!meta.finished, t0: tr.first, t1: tr.last, tokens: n, files: w.files, commands: w.commands, reads: w.reads, calls: tr.calls.length });
  }
  return m;
}

function buildSession(ids, now) {
  const files = ids.map(i => path.join(ROOT, fileOf(i))); const id = fileOf(ids[0]).replace('.jsonl', '');
  const tr = readTranscript(files); const helpersByCall = new Map();
  for (const i of ids) for (const [k, v] of readHelpers(fileOf(i).replace('.jsonl', ''))) helpersByCall.set(k, v);
  const hdirs = ids.map(i => path.join(ROOT, fileOf(i).replace(".jsonl", ""), "subagents")).filter(d => fs.existsSync(d));
  const mt = [...files, ...hdirs.flatMap(d => fs.readdirSync(d).map(x => path.join(d, x)))].map(f => fs.statSync(f).mtimeMs);
  const live = now - Math.max(...mt) < LIVE_MS;

  // ---- the plan, change by change
  const steps = []; let cur = []; const versions = []; let planCalls = 0, lastPlanT = null;
  const newStep = (text, t, ver, at) => { const s = { text, names: [text], ver, addedAt: t, starts: [], spans: [], doneAt: null, droppedAt: null, status: 'pending', flags: {} }; steps.splice(at, 0, s); return s };
  const start = (s, t) => { if (s.status === 'in_progress') return; if (s.status === 'completed') s.flags.reopened = true; s.status = 'in_progress'; s.starts.push(t); s.spans.push([t, null]); s.doneAt = null };
  const closeSpan = (s, t) => { const sp = s.spans[s.spans.length - 1]; if (sp && sp[1] === null) sp[1] = t };
  const done = (s, t) => { if (s.status === 'completed') return; if (s.status !== 'in_progress' && !s.starts.length) s.flags.noStart = true; closeSpan(s, t); s.status = 'completed'; s.doneAt = t };
  const pend = (s, t) => { if (s.status === 'in_progress') { closeSpan(s, t); s.flags.putBack = true } s.status = 'pending' };
  const attributed = new Map(), extras = [], events = [];
  const stepAt = () => { const open = cur.filter(s => s.status === 'in_progress'); return open.length ? open.reduce((a, b) => (b.starts.at(-1) >= a.starts.at(-1) ? b : a)) : null };

  for (const c of tr.calls) {
    if (c.plan) {
      const res = tr.results.get(c.id); if (res?.err) continue; planCalls++; lastPlanT = c.t; const i = c.input;
      if (Array.isArray(i.items)) {
        const ver = versions.length; const used = new Set(); const next = []; let added = 0, renamed = 0;
        const human = tr.humans.filter(h => h.t <= c.t).at(-1); const prevPlanT = versions.at(-1)?.t ?? 0;
        // 1 exact text, 2 reworded
        const match = i.items.map(it => { const s = cur.find(s => !used.has(s) && s.text === it.content && !(s.status === 'completed' && it.status !== 'completed')) || steps.find(s => !used.has(s) && s.text === it.content && s.status !== 'completed' && s.droppedAt !== null); if (s) used.add(s); return s || null });
        i.items.forEach((it, k) => { if (match[k]) return; let best = null, bv = 0; for (const s of cur) if (!used.has(s) && s.status !== 'completed') { const v = overlap(s.text, it.content); if (v > bv) { bv = v; best = s } } if (best && bv > RENAME_MIN) { used.add(best); best.text = it.content; best.names.push(it.content); best.flags.renamed = true; match[k] = best; renamed++ } });
        i.items.forEach((it, k) => {
          let s = match[k];
          if (!s) { let at; if (k > 0) at = steps.indexOf(next[k - 1]) + 1; else { const later = match.find(Boolean); at = later ? steps.indexOf(later) : steps.length } s = newStep(it.content, c.t, ver, at); added++; if (ver > 0) s.flags.addedLater = true }
          if (s.droppedAt !== null) { s.droppedAt = null; s.flags.broughtBack = true }
          next.push(s);
          if (it.status === 'in_progress') start(s, c.t); else if (it.status === 'completed') done(s, c.t); else pend(s, c.t);
        });
        let dropped = 0; for (const s of cur) if (!next.includes(s) && s.status !== 'completed') { closeSpan(s, c.t); s.droppedAt = c.t; s.wasOpen = s.status === 'in_progress'; s.status = 'dropped'; dropped++ }
        versions.push({ items: next.slice(), t: c.t, scope: i.scope || '', added, renamed, dropped, size: next.length, said: human && human.t > prevPlanT ? human.text.slice(0, 90) : '' });
        cur = next;
      } else {
        if (i.advance) { const a = cur.find(s => s.status === 'in_progress'); if (a) done(a, c.t); const n = cur.find(s => s.status === 'pending'); if (n) start(n, c.t) }
        for (const k of i.done || []) if (cur[k - 1]) done(cur[k - 1], c.t);
        if (i.start && cur[i.start - 1]) start(cur[i.start - 1], c.t);
      }
      continue;
    }
    if (/wrap_up|ToolSearch|get_usage|mark_chapter/.test(c.name)) continue;
    const s = stepAt(); if (s) { if (!attributed.has(s)) attributed.set(s, []); attributed.get(s).push(c) } else extras.push(c);
    c.afterPlan = true;
  }
  const end = tr.last;

  // ---- helpers, sessions started, questions, pages
  const helperOf = c => { const res = tr.results.get(c.id); const h = helpersByCall.get(c.id); const refused = !!res?.err || (!h && !res?.r?.agentId);
    return { agentId: res?.r?.agentId || '', desc: c.input.description || '', type: c.input.subagent_type || 'general-purpose', model: c.input.model || '', t: c.t, refused, why: refused ? (res?.text || '').replace(/\s+/g, ' ').slice(0, 110) : '', finished: h ? h.finished : false, t1: h ? h.t1 : null, tokens: h ? h.tokens : 0, files: h ? h.files : [], commands: h ? h.commands : [], reads: h ? h.reads : 0, calls: h ? h.calls : 0 } };
  const eventOf = c => c.name === 'Agent' ? { t: c.t, kind: 'helper' } : c.name.endsWith('start_session') ? { t: c.t, kind: 'session', text: c.input.title || '', refused: !!tr.results.get(c.id)?.err } : c.name === 'AskUserQuestion' ? { t: c.t, kind: 'ask', text: (c.input.questions?.[0]?.question || '').slice(0, 100) } : c.name === 'Artifact' || c.name === 'SendUserFile' ? { t: c.t, kind: 'show', text: shortPath(c.input.file_path || c.input.path || (c.input.files || [])[0] || '') } : null;

  // ---- weaker signal: a helper's name carries the number of a step the session never marked
  const nums = s => { const out = new Set(); const m = s.matchAll(/(\d+)\.(\d+)(?:\s*(?:-|to)\s*(\d+)\.(\d+))?/g); for (const x of m) { if (x[3]) for (let k = +x[2]; k <= +x[4]; k++) out.add(x[1] + '.' + k); else out.add(x[1] + '.' + x[2]) } const w = s.match(/\bsteps? (\d+)(?![.\d])/i); if (w) out.add(w[1] + '.*'); return out };
  const allHelpers = tr.calls.filter(c => c.name === 'Agent').map(helperOf);

  const usage = [...tr.usage.values()];
  const outSteps = steps.map((s, idx) => {
    const calls = attributed.get(s) || []; const w = workOf(calls, tr.results);
    const helpers = calls.filter(c => c.name === 'Agent').map(helperOf); const evs = calls.map(eventOf).filter(Boolean);
    const spans = s.spans.map(([a, b]) => [a, b ?? end]); let own = 0; for (const u of usage) if (spans.some(([a, b]) => u.t >= a && u.t <= b)) own += u.n;
    let state = s.status === 'completed' ? (s.flags.noStart ? 'doneOnly' : 'done') : s.status === 'dropped' ? 'dropped' : s.status === 'in_progress' ? (live ? 'now' : 'open') : (live ? 'next' : 'notReached');
    const myNums = nums(s.text); const named = (state === 'notReached' || state === 'next' || state === 'dropped' || state === 'open') && myNums.size ? allHelpers.filter(h => !h.refused && [...nums('step ' + h.desc.replace(/.*step/i, ''))].some(n => myNums.has(n) || myNums.has(n.split('.')[0] + '.*'))).map(h => h.desc) : [];
    return { n: idx + 1, text: s.text, names: s.names, ver: s.ver, state, flags: s.flags, wasOpen: !!s.wasOpen, addedAt: s.addedAt, spans, firstAt: s.starts[0] ?? s.doneAt ?? null, doneAt: s.doneAt, droppedAt: s.droppedAt,
      ms: spans.reduce((a, [x, y]) => a + (y - x), 0), tokens: { own, helpers: helpers.reduce((a, h) => a + h.tokens, 0) }, calls: calls.length, files: w.files, commands: w.commands, reads: w.reads, helpers, events: evs, namedWork: named, sentTo: calls.filter(c => c.name === 'SendMessage').map(c => String(c.input.to || '')) };
  });
  // done before an earlier step of the same plan was started
  outSteps.forEach((s, i) => { if (s.firstAt === null) return; if (outSteps.slice(0, i).some(p => p.firstAt !== null && p.firstAt > s.firstAt && p.addedAt <= s.firstAt)) s.flags.outOfOrder = true });

  const after = tr.calls.filter(c => !c.plan && lastPlanT !== null && c.t > lastPlanT && c.afterPlan);
  const wEx = workOf(extras, tr.results);
  const hum = tr.humans[0]?.text || '';
  return { id, short: id.slice(0, 8), title: tr.title, model: tr.model, start: tr.first, end, live, firstSaid: hum.slice(0, 400), firstSaidFull: hum, orphanHelpers: [...helpersByCall.keys()].filter(k => !tr.calls.some(c => c.id === k)).length, startedAll: tr.calls.filter(c => c.name.endsWith('start_session')).map(c => ({ title: c.input.title || '', t: c.t, refused: !!tr.results.get(c.id)?.err })), sent: tr.calls.filter(c => /send_message$|SendMessage$/.test(c.name)).map(c => ({ t: c.t, name: c.name, to: String(c.input.session_id || c.input.sessionId || c.input.to || c.input.target || JSON.stringify(c.input).slice(0, 80)) })), written: tr.calls.filter(c => c.name === 'Write').map(c => path.basename(String(c.input.file_path || ''))),
    started: tr.calls.filter(c => c.name.endsWith('start_session')).map(c => c.input.title || ''),
    plan: { calls: planCalls, versions: versions.map(v => ({ ...v, items: v.items.map(x => steps.indexOf(x) + 1) })), lastChange: lastPlanT, steps: outSteps },
    afterPlan: { helpers: after.filter(c => c.name === 'Agent' && !tr.results.get(c.id)?.err).length, sessions: after.filter(c => c.name.endsWith('start_session')).length, writes: after.filter(c => c.name === 'Write' || c.name === 'Edit').length, calls: after.length, last: after.at(-1)?.t ?? null },
    extras: { calls: extras.length, first: extras[0]?.t ?? null, last: extras.at(-1)?.t ?? null, files: wEx.files, commands: wEx.commands, events: extras.map(eventOf).filter(Boolean) },
    helpers: allHelpers.map(h => ({ desc: h.desc, t: h.t, t1: h.t1, refused: h.refused, finished: h.finished })),
    tokens: usage.reduce((a, u) => a + u.n, 0), said: tr.humans.map(h => ({ t: h.t, text: h.text.slice(0, 90) })).slice(0, 60) };
}

const now = Date.now();
const sessions = GROUP.map(ids => buildSession(ids, now));
// who started whom: a start_session call with the child's title; else the child's first message names the parent
// or a brief the parent wrote
sessions.forEach((s, i) => { s.parent = null; for (const p of sessions.slice(0, i).reverse()) {
  if (p.started.includes(s.title)) { s.parent = p.short; s.link = 'started it'; break }
  if (s.firstSaid.includes(p.short)) { s.parent = p.short; s.link = 'handed over to it'; break }
  const b = p.written.find(w => w.endsWith('.md') && s.firstSaid.includes(w)); if (b) { s.parent = p.short; s.link = 'wrote its brief'; break } } });
const groupStructure = measureGroup(sessions); for (const s of sessions) s.struct = measureSession(s);
for (const s of sessions) { delete s.written; delete s.started; delete s.firstSaidFull; s.firstSaid = s.firstSaid.slice(0, 160) }

const data = { structure: groupStructure, made: now, group: 'Session tool: round 9 design to the move to Rust', sessions };
fs.writeFileSync(path.join(OUT, 'data.json'), JSON.stringify(data, null, 1));
fs.writeFileSync(path.join(OUT, 'data.js'), 'window.DATA=' + JSON.stringify(data) + ';');
const hm = t => t ? new Date(t).toLocaleString('en-GB', { day: '2-digit', month: 'short', hour: '2-digit', minute: '2-digit' }) : '-';
for (const s of sessions) {
  console.log(`\n${s.short} "${s.title}" ${hm(s.start)} -> ${hm(s.end)} live=${s.live} parent=${s.parent} (${s.link || ''}) planCalls=${s.plan.calls} versions=${s.plan.versions.length} lastChange=${hm(s.plan.lastChange)} after=${JSON.stringify(s.afterPlan)} extras=${s.extras.calls} tokens=${(s.tokens / 1e6).toFixed(1)}M`);
  for (const v of s.plan.versions) console.log(`   v ${hm(v.t)} ${v.scope} size ${v.size} +${v.added} ~${v.renamed} -${v.dropped} said="${v.said.slice(0, 50)}"`);
  for (const p of s.plan.steps) console.log(`   ${String(p.n).padStart(2)} ${p.state.padEnd(10)} v${p.ver} ${Object.keys(p.flags).join(',').padEnd(18)} ${hm(p.firstAt).slice(-5)}-${hm(p.doneAt || p.droppedAt).slice(-5)} calls ${p.calls} h ${p.helpers.length}(${p.helpers.filter(h => h.refused).length} ref) files ${p.files.length}+${p.helpers.reduce((a, h) => a + h.files.length, 0)} cmd ${p.commands.length} tok ${(p.tokens.own / 1e6).toFixed(1)}+${(p.tokens.helpers / 1e6).toFixed(1)}M named ${p.namedWork.length} | ${p.text.slice(0, 48)}`);
}

// ---- the structure measured, printed for the hand-back
const G = data.structure; console.log('\n==== STRUCTURE');
console.log('group: nodes', G.nodes, 'links', G.links.map(l => l.from + '>' + l.to + ' ' + l.kind).join(' | '), '\n two parents:', G.twoParents, 'roots:', G.roots, 'refused starts:', G.refusedStarts);
console.log(' leaving:', G.leaving.map(l => l.from + ' -> "' + l.title + '"').join(' | ')); console.log(' messages:', JSON.stringify(G.messages).slice(0, 600));
for (const s of sessions) { const x = s.struct; console.log(s.short, 'lists', x.lists, 'parts', x.parts.map(p => p.n + ':[' + p.steps + ']').join(' '), '\n  carried', JSON.stringify(x.carried), '\n  seq', x.seq.map(e => e.n + (e.tick ? 't' : '')).join('>'), 'returns', x.returns, 'twoPreds', x.twoPreds, 'never', x.neverTouched, 'parallel', JSON.stringify(x.parallel), '\n  partSeq', x.partSeq.join('>'), 'partReturns', x.partReturns, 'sharedFiles', x.sharedFiles.length, JSON.stringify(x.sharedFiles).slice(0, 300), '\n  lateHelpers', JSON.stringify(x.lateHelpers).slice(0, 400), 'resumed', JSON.stringify(x.resumed), 'twoAuthors', x.twoAuthors.join(''), 'helpersOfHelpers', x.helpersOfHelpers) }
