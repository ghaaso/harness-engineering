// The plan view's checks, C-081 to C-086 (unit pv-checks, 2026-11-30; owner: r58-0039). They test his words on the second
// drawing (research-tree/build/briefs/PLANVIEW-POC-2.md, the approved picture C:/planview-poc/v2/): the shape comes from the
// data and is never assumed; folding never lies (a folded box keeps every link that leaves it, and claims done only over done
// children); the plan as defined is drawn against what happened, order in the plan and order in time kept apart; a step up
// close shows its files, commands, helpers, time and tokens; one level at a time, entered like a tree, with a path back.
// Levels: 2 (the page checks run at level 2's gate). Today's tool has no plan view, so every check fails on it.
//
// What the build gives the checks (CHECKS.md section 2.4, the plan view's part):
//   window.__tool.plan(path) opens the view at path (an array of keys from the group view down: [] the group, [session],
//   [session, part], [session, part, step]; or 'all' for the whole view, when the build has one) and returns its state;
//   plan() without a path returns the state on show. A state:
//     level   'group' | 'session' | 'part' | 'step' | 'all';  path  the keys from the top (the breadcrumb)
//     form    'tree' | 'dag' | 'graph': the form drawn at this level
//     data    { nodes: [{ key, parent | parents, status, outside }], links: [{ from, to, kind }] }: the level unfolded, as the
//             reader gives it; parent is containment (what a fold hides), links are the level's edges (started, plan, time,
//             feeds, needs ...); outside marks a node of another level shown as a stub
//     boxes   [{ key, status, folded, hides: [keys], stub, enter }]: what is drawn; enter = the box can be gone into
//     links   [{ from, to, kind }]: what is drawn; a link to a folded box's edge names the box
//     session the session id (session level and below); live (the session still runs)
//     steps   [{ key, names: [every text the step had], status }] and extras (the number of calls outside every step): session level
//     detail  { step, names, files: [{ path, how }], commands: [text], helpers: [{ key }], ms, tokens }: step level
//   Statuses: done, doneOnly (ticked without a start), dropped (dropped unfinished), open (left in progress), notReached,
//   and for a live session now and next.
//
// The truth of a session's plan is read here from its transcript (planOfTranscript), never from the build's reader: the plan
// is the task list of the app's plan tool (mcp__ccd_turn__update_plan: items, or advance), and a step's work is the tool calls
// made while it was in progress (PLANVIEW-POC.md).
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { replay } from './drive.mjs';

export const PV_IDS = ['C-081', 'C-082', 'C-083', 'C-084', 'C-085', 'C-086'];
const DONE = new Set(['done', 'doneOnly']);
const SEP = '\u0000';
const lk = (l) => `${l.from} -> ${l.to} (${l.kind ?? 'link'})`;
const parentsOf = (n) => (Array.isArray(n.parents) ? n.parents : n.parent != null ? [n.parent] : []);

/** The form of one level, measured from its links: a tree, a DAG (a node with two parents) or a graph (a cycle). */
export function shapeOf(g) {
  const keys = (g.nodes || []).map((n) => n.key), preds = new Map(), succ = new Map(keys.map((k) => [k, new Set()]));
  for (const l of g.links || []) {
    if (!preds.has(l.to)) preds.set(l.to, new Set());
    preds.get(l.to).add(l.from);
    for (const k of [l.from, l.to]) if (!succ.has(k)) succ.set(k, new Set());
    succ.get(l.from).add(l.to);
  }
  const multiParent = [...preds.values()].filter((s) => s.size > 1).length;
  // cycles: strongly connected parts of more than one node, or a node linked to itself (Tarjan)
  let n = 0, cycles = 0;
  const index = new Map(), low = new Map(), on = new Set(), stack = [];
  const visit = (v) => {
    index.set(v, n); low.set(v, n); n++; stack.push(v); on.add(v);
    for (const w of succ.get(v)) {
      if (!index.has(w)) { visit(w); low.set(v, Math.min(low.get(v), low.get(w))); } else if (on.has(w)) low.set(v, Math.min(low.get(v), index.get(w)));
    }
    if (low.get(v) !== index.get(v)) return;
    let size = 0, w;
    do { w = stack.pop(); on.delete(w); size++; } while (w !== v);
    if (size > 1 || succ.get(v).has(v)) cycles++;
  };
  for (const v of succ.keys()) if (!index.has(v)) visit(v);
  return { form: cycles ? 'graph' : multiParent ? 'dag' : 'tree', nodes: keys.length, multiParent, cycles };
}

// Where each node of the level is on the screen: itself when drawn and not folded away, else the drawn folded box that hides
// it (by its hides list or as a data ancestor), else null (neither drawn nor folded).
function placeOf(view) {
  const nodes = (view.data && view.data.nodes) || [], boxes = view.boxes || [], byKey = new Map(nodes.map((x) => [x.key, x]));
  const hidden = new Set(boxes.filter((b) => b.folded).flatMap((b) => b.hides || []));
  const visible = new Map(boxes.filter((b) => !hidden.has(b.key)).map((b) => [b.key, b]));
  const memo = new Map();
  const place = (k, depth = 0) => {
    if (memo.has(k)) return memo.get(k);
    let r = null;
    if (visible.has(k)) r = k;
    else {
      const box = [...visible.values()].find((b) => b.folded && (b.hides || []).includes(k));
      if (box) r = box.key;
      else if (depth < 64) for (const p of parentsOf(byKey.get(k) || {})) { const q = place(p, depth + 1); if (q && visible.get(q) && visible.get(q).folded) { r = q; break; } }
    }
    memo.set(k, r);
    return r;
  };
  return { place, visible, byKey };
}
const edgeKey = (a, b, kind) => [a, b, kind ?? ''].join(SEP);

/** C-081: the form drawn is the form measured; every node drawn or folded; every link between drawn nodes drawn; no link invented. */
export function shapeLies(view) {
  if (!view || !view.data) return [];
  const lies = [], m = shapeOf(view.data), { place } = placeOf(view);
  if (view.form !== m.form) lies.push(`form drawn ${view.form}, measured ${m.form} (${m.nodes} nodes, ${m.multiParent} with more than one parent, ${m.cycles} cycles)`);
  for (const x of view.data.nodes || []) if (!place(x.key)) lies.push(`${x.key} neither drawn nor folded`);
  const drawn = new Set((view.links || []).map((l) => edgeKey(place(l.from) ?? l.from, place(l.to) ?? l.to, l.kind)));
  const owed = new Set();
  for (const l of view.data.links || []) {
    const a = place(l.from), b = place(l.to);
    if (a && b) owed.add(edgeKey(a, b, l.kind));
    if (a === l.from && b === l.to && !drawn.has(edgeKey(a, b, l.kind))) lies.push(`${lk(l)} not drawn`);
  }
  for (const l of view.links || []) if (!owed.has(edgeKey(place(l.from) ?? l.from, place(l.to) ?? l.to, l.kind))) lies.push(`${lk(l)} drawn, not in the data`);
  return lies;
}

/** C-082: a folded box keeps every link that leaves it (or enters it), drawn to its edge. */
export function foldLies(view) {
  if (!view || !view.data) return [];
  const lies = [], { place } = placeOf(view);
  const drawn = new Set((view.links || []).map((l) => edgeKey(place(l.from) ?? l.from, place(l.to) ?? l.to, l.kind)));
  for (const l of view.data.links || []) {
    const a = place(l.from), b = place(l.to);
    if (!a || !b || a === b || (a === l.from && b === l.to)) continue;                  // not placed (C-081), inside one box, or not folded
    if (!drawn.has(edgeKey(a, b, l.kind))) lies.push(`${lk(l)} hidden: ${a !== l.from ? a : b} is folded and the link is not drawn to its edge`);
  }
  return lies;
}

/** C-083: a box says done only when every node under it is done. */
export function summaryLies(view) {
  if (!view || !view.data) return [];
  const lies = [], kids = new Map();
  for (const x of view.data.nodes || []) for (const p of parentsOf(x)) { if (!kids.has(p)) kids.set(p, []); kids.get(p).push(x); }
  for (const b of view.boxes || []) {
    const said = b.status ?? (b.summary && b.summary.status);
    if (!DONE.has(said)) continue;
    const seen = new Set(), todo = [...(kids.get(b.key) || [])];
    while (todo.length) {
      const x = todo.shift();
      if (seen.has(x.key)) continue;
      seen.add(x.key);
      if (x.status != null && !DONE.has(x.status)) lies.push(`${b.key} says ${said} over ${x.key} (${x.status})`);
      todo.push(...(kids.get(x.key) || []));
    }
  }
  return lies;
}

/** C-086: below the group view a path leads back; only the nodes of the opened box are shown (others only as stubs). */
export function levelLies(view) {
  if (!view) return [];
  const lies = [], p = view.path || [], opened = p.length ? p[p.length - 1] : null;
  if (view.level !== 'group' && view.level !== 'all' && !p.length) lies.push('no path back: the path is empty below the group view');
  if (!view.data) return lies;
  const keys = new Set((view.data.nodes || []).map((x) => x.key));
  for (const b of view.boxes || []) if (!b.stub && !keys.has(b.key)) lies.push(`${b.key} is shown but is not a child of ${opened ?? 'the group'}`);
  if (opened != null && view.level !== 'all') {
    for (const x of view.data.nodes || []) {
      if (x.outside) continue;
      for (const q of parentsOf(x)) if (!keys.has(q) && q !== opened) lies.push(`${x.key} belongs to ${q}, not to the opened ${opened}`);
    }
  }
  return lies;
}

// ---- the truth of one session's plan, from its transcript
const FILE_TOOLS = { Edit: 'edit', MultiEdit: 'edit', NotebookEdit: 'edit', Write: 'write' };
const CMD_TOOLS = new Set(['Bash', 'PowerShell']);
const HELPER_TOOLS = new Set(['Agent', 'Task']);
const slash = (p) => String(p).split('\\').join('/');

/**
 * The plan as defined and what happened, from a transcript's text (JSON lines). Steps in written order (a new step goes after
 * the step written before it, past the steps dropped there); within one plan call, ticks are taken before starts.
 */
export function planOfTranscript(text, { live = false } = {}) {
  const calls = [];
  let last = 0;
  for (const line of String(text).split('\n')) {
    if (!line.trim()) continue;
    let o;
    try { o = JSON.parse(line); } catch { continue; }
    const t = Date.parse(o.timestamp);
    if (Number.isFinite(t)) last = Math.max(last, t);
    const content = o.type === 'assistant' && o.message && Array.isArray(o.message.content) ? o.message.content : [];
    for (const c of content) if (c && c.type === 'tool_use') calls.push({ t, name: String(c.name || ''), input: c.input || {} });
  }
  const steps = [], versions = [], events = [], seenText = new Map();
  let current = [], extras = 0;
  const stepOf = (text) => {
    const n = (seenText.get(text) || 0) + 1;
    seenText.set(text, n);
    return { key: n > 1 ? `${text}#${n}` : text, text, state: 'pending', started: false, dropped: false, spans: [], files: [], commands: [], helpers: [], calls: 0 };
  };
  const close = (s, t) => { const sp = s.spans[s.spans.length - 1]; if (sp && sp[1] === null) sp[1] = t; };
  const start = (s, t) => { if (s.state === 'in_progress') return; s.state = 'in_progress'; s.started = true; s.spans.push([t, null]); events.push(s.key); };
  const tick = (s, t) => { if (s.state === 'completed') return; if (!s.started) events.push(s.key); close(s, t); s.state = 'completed'; };
  for (const c of calls) {
    if (/update_plan$/.test(c.name)) {
      if (Array.isArray(c.input.items)) {
        // a list item is the step of the same text, unless that step is done and the item is not: then the plan names a new
        // step of the same text (as the approved drawing's extractor reads it); a dropped step that comes back is the same step
        const items = c.input.items, list = items.map((it) => String(it.content ?? it.text ?? '')), used = new Set();
        const next = list.map((k, i) => {
          const s = steps.find((x) => !used.has(x) && x.text === k && !(x.state === 'completed' && items[i].status !== 'completed'));
          if (s) used.add(s);
          return s || null;
        });
        next.forEach((s, i) => {
          if (s) return;
          const n = stepOf(list[i]);
          let at = 0;
          if (i) { at = steps.indexOf(next[i - 1]) + 1; while (at < steps.length && !next.includes(steps[at])) at++; }
          steps.splice(at, 0, n);
          next[i] = n;
        });
        const ticks = [], starts = [];
        next.forEach((s, i) => {
          const st = items[i].status;
          s.dropped = false;
          if (st === 'completed') ticks.push(s);
          else if (st === 'in_progress') starts.push(s);
          else if (s.state === 'in_progress') { close(s, c.t); s.state = 'pending'; }
        });
        for (const s of ticks) tick(s, c.t);
        for (const s of starts) start(s, c.t);
        for (const s of current) if (!next.includes(s) && s.state !== 'completed') { close(s, c.t); s.state = 'pending'; s.dropped = true; }
        current = next;
        versions.push(next.map((s) => s.key));
      } else {
        // advance: the step in progress is done and the first pending one starts; done: [n...] and start: n count from 1 in the list
        if (c.input.advance) {
          const a = current.find((s) => s.state === 'in_progress');
          if (a) tick(a, c.t);
          const b = current.find((s) => s.state === 'pending');
          if (b) start(b, c.t);
        }
        for (const n of Array.isArray(c.input.done) ? c.input.done : []) if (current[n - 1]) tick(current[n - 1], c.t);
        if (current[c.input.start - 1]) start(current[c.input.start - 1], c.t);
      }
      continue;
    }
    const open = current.filter((s) => s.state === 'in_progress');
    const s = open.length ? open.reduce((x, y) => (y.spans[y.spans.length - 1][0] >= x.spans[x.spans.length - 1][0] ? y : x)) : null;
    if (!s) { extras++; continue; }
    s.calls++;
    const how = FILE_TOOLS[c.name], fp = c.input.file_path ?? c.input.notebook_path;
    if (how && fp != null && !s.files.some((f) => f.path === slash(fp) && f.how === how)) s.files.push({ path: slash(fp), how });
    if (CMD_TOOLS.has(c.name) && c.input.command != null && !s.commands.includes(String(c.input.command))) s.commands.push(String(c.input.command));
    if (HELPER_TOOLS.has(c.name)) s.helpers.push(String(c.input.description ?? c.input.subagent_type ?? ''));
  }
  const seq = [];
  for (const k of events) if (!seq.length || seq[seq.length - 1] !== k) seq.push(k);
  const seen = new Set(), timeEdges = [];
  seq.forEach((k, i) => { if (i) timeEdges.push({ a: seq[i - 1], b: k, back: seen.has(k) }); seen.add(k); });
  const pairsOf = (list) => list.slice(1).map((k, i) => [list[i], k]);
  const planPairList = [], had = new Set();
  for (const v of versions) for (const p of pairsOf(v)) if (!had.has(p.join(SEP))) { had.add(p.join(SEP)); planPairList.push(p); }
  const lastPairList = versions.length ? pairsOf(versions[versions.length - 1]) : [];
  const statusOf = (s) => (s.state === 'completed' ? (s.started ? 'done' : 'doneOnly') : s.dropped ? 'dropped'
    : s.state === 'in_progress' ? (live ? 'now' : 'open') : live ? 'next' : 'notReached');
  return {
    steps: steps.map((s) => {
      const spans = s.spans.map(([a, b]) => [a, b ?? last]);
      return { key: s.key, text: s.text, status: statusOf(s), spans, ms: spans.reduce((n, [a, b]) => n + (b - a), 0), files: s.files, commands: s.commands, helpers: s.helpers, calls: s.calls };
    }),
    versions, timeEdges, extras,
    planPairList, lastPairList,
    planPairs: planPairList.map((p) => p.join('>')), lastPairs: lastPairList.map((p) => p.join('>')),
  };
}

/** C-084: every step of the transcript drawn with what happened to it; written order and order in time both drawn, apart. */
export function planLies(view, truth) {
  // A drawn step is the transcript's step of its last name (the n-th drawn step of a text is the n-th step of that text);
  // its earlier names cover the steps a joined rename replaced.
  const lies = [], vsteps = view.steps || [], byText = new Map(), held = new Map(), holds = new Map();
  for (const s of truth.steps) { const t = s.text ?? s.key; if (!byText.has(t)) byText.set(t, []); byText.get(t).push(s); }
  const namesOf = (v) => (Array.isArray(v.names) && v.names.length ? v.names : [v.key]);
  const take = (s, v) => { held.set(s.key, v); if (!holds.has(v.key)) holds.set(v.key, []); holds.get(v.key).push(s.key); };
  for (const v of vsteps) {
    const names = namesOf(v), s = (byText.get(names[names.length - 1]) || []).find((x) => !held.has(x.key));
    if (!s) { lies.push(`${v.key}: drawn, not in the transcript`); continue; }
    take(s, v);
    if (s.status !== v.status) lies.push(`${v.key}: drawn ${v.status}, happened ${s.status}`);
  }
  for (const v of vsteps) for (const n of namesOf(v).slice(0, -1)) for (const s of byText.get(n) || []) if (!held.has(s.key)) take(s, v);
  for (const s of truth.steps) if (!held.has(s.key)) lies.push(`${s.key}: not drawn`);
  const viewKey = (k) => (held.has(k) ? held.get(k).key : k), truthKeys = (k) => holds.get(k) || [k];
  const drawn = new Set((view.links || []).map((l) => edgeKey(l.from, l.to, l.kind)));
  for (const e of truth.timeEdges) if (!drawn.has(edgeKey(viewKey(e.a), viewKey(e.b), 'time'))) lies.push(`${e.a} -> ${e.b} (time) not drawn`);
  for (const [a, b] of truth.lastPairList) if (!drawn.has(edgeKey(viewKey(a), viewKey(b), 'plan'))) lies.push(`${a} -> ${b} (plan) not drawn`);
  const written = new Set(truth.planPairList.map((p) => p.join(SEP)));
  for (const l of view.links || []) {
    if (l.kind !== 'plan') continue;
    if (!truthKeys(l.from).some((a) => truthKeys(l.to).some((b) => written.has(a + SEP + b)))) lies.push(`${lk(l)} is not in any written list`);
  }
  const ex = Number(view.extras) || 0;
  if (ex !== truth.extras) lies.push(`${truth.extras} calls outside every step, ${ex} drawn as extras`);
  return lies;
}

/** C-085: a step up close shows every file it changed and how, every command, every helper, its time (within 1 s) and tokens. */
export function stepLies(view, truth) {
  const d = (view && view.detail) || {}, key = d.step ?? (view.path || []).at(-1);
  const names = Array.isArray(d.names) && d.names.length ? d.names : [key], last = names[names.length - 1];
  const s = truth.steps.find((x) => x.key === last) || truth.steps.find((x) => x.text === last);
  if (!s) return [`${key}: no such step in the transcript`];
  const lies = [], files = d.files || [], cmds = (d.commands || []).map((x) => (typeof x === 'string' ? x : x.text)), helpers = (d.helpers || []).map((x) => (typeof x === 'string' ? x : x.key ?? x.description));
  for (const f of s.files) if (!files.some((g) => slash(typeof g === 'string' ? g : g.path) === f.path && (typeof g === 'string' || g.how === f.how))) lies.push(`${key}: file ${f.path} (${f.how}) not shown`);
  for (const c of s.commands) if (!cmds.includes(c)) lies.push(`${key}: command "${c}" not shown`);
  for (const h of s.helpers) if (!helpers.includes(h)) lies.push(`${key}: helper "${h}" not shown`);
  if (!Number.isFinite(d.ms)) lies.push(`${key}: no time shown`);
  else if (Math.abs(d.ms - s.ms) > 1000) lies.push(`${key}: time ${Math.round(d.ms / 1000)} s shown, ${Math.round(s.ms / 1000)} s in the transcript`);
  if (!Number.isFinite(d.tokens) || d.tokens < 0) lies.push(`${key}: no tokens shown`);
  return lies;
}

// ---- the judgement of one check over a walk of the view's states
const sessionOf = (v) => v.session ?? (v.level !== 'group' && v.level !== 'all' ? (v.path || [])[0] : null);
const truthOf = (t, v) => (typeof t === 'string' ? planOfTranscript(t, { live: !!v.live }) : t);
const verdict = (states, lies, what) => ({ value: `${lies.length} ${what} over ${states.length} views` + (lies.length ? ' (' + lies.slice(0, 3).join('; ') + ')' : ''), pass: lies.length === 0 });
const where = (v, x) => `${v.level} ${(v.path || []).join('/') || '/'}: ${x}`;
const over = (states, fn) => states.flatMap((v) => fn(v).map((x) => where(v, x)));

/**
 * One check over the states read from the page. states = null when the page has no plan view (today's tool);
 * truths maps a session id to its transcript's text (or to planOfTranscript's result).
 */
export function judge(id, states, truths) {
  if (!states) return { value: 'no plan view (window.__tool.plan is absent)', pass: false };
  const fail = (why) => ({ value: why, pass: false });
  if (id === 'C-081') {
    if (!states.some((v) => v.data)) return fail('no level with data reached');
    return verdict(states, over(states, shapeLies), 'shape lies');
  }
  if (id === 'C-082') {
    if (!states.some((v) => (v.boxes || []).some((b) => b.folded))) return fail('no folded box in the walk');
    return verdict(states, over(states, foldLies), 'links hidden by a fold');
  }
  if (id === 'C-083') {
    if (!states.some((v) => v.data && (v.data.nodes || []).some((x) => parentsOf(x).length))) return fail('no box with children in the walk');
    return verdict(states, over(states, summaryLies), 'summaries over unfinished children');
  }
  if (id === 'C-084' || id === 'C-085') {
    const mine = states.filter((v) => (id === 'C-084' ? Array.isArray(v.steps) : v.level === 'step' || v.detail));
    if (!mine.length) return fail(id === 'C-084' ? 'no session plan reached' : 'no step level reached');
    const lies = [];
    for (const v of mine) {
      const s = sessionOf(v), t = truths && s != null ? truths[s] : undefined;
      if (t == null) return fail(`no transcript for ${s}`);
      lies.push(...(id === 'C-084' ? planLies(v, truthOf(t, v)) : stepLies(v, truthOf(t, v))).map((x) => where(v, x)));
    }
    return verdict(mine, lies, id === 'C-084' ? 'differences from the transcript' : 'items missing from the step');
  }
  if (id === 'C-086') {
    if (new Set(states.map((v) => v.level)).size < 2) return fail('one level only: nothing was gone into');
    return verdict(states, over(states, levelLies), 'level faults');
  }
  return fail('not a plan view check: ' + id);
}

// ---- the page walk (level 2's gate): the group view, then into the first box that can be entered, down to a step; the whole view
async function walk(c) {
  const d = await replay(c);
  if (!(await d.js('!!(window.__tool && typeof window.__tool.plan === "function")'))) return null;
  const get = async (p) => JSON.parse(await d.js('Promise.resolve(window.__tool.plan(' + JSON.stringify(p) + ')).then(function(s){return JSON.stringify(s||null)})'));
  const states = [];
  let cur = await get([]);
  while (cur && states.length < 6) {
    states.push(cur);
    const next = (cur.boxes || []).find((b) => b.enter && !b.stub);
    if (!next) break;
    cur = await get([...(cur.path || []), next.key]);
  }
  const all = await get('all');
  if (all && all.level) states.push(all);
  return states;
}
function transcriptOf(c, id) {
  const roots = [c.fixtureDir && path.join(c.fixtureDir, 'home', '.claude', 'projects'), path.join(os.homedir(), '.claude', 'projects')].filter(Boolean);
  for (const r of roots) {
    if (!fs.existsSync(r)) continue;
    for (const dir of fs.readdirSync(r)) { const f = path.join(r, dir, id + '.jsonl'); if (fs.existsSync(f)) return f; }
  }
  return null;
}
const walks = new WeakMap();
const runOf = (id) => async function (c) {
  if (!walks.has(c)) walks.set(c, walk(c));
  const states = await walks.get(c), truths = {};
  for (const v of states || []) {
    const s = sessionOf(v);
    if (s != null && !(s in truths)) { const f = transcriptOf(c, s); if (f) truths[s] = fs.readFileSync(f, 'utf8'); }
  }
  return judge(id, states, truths);
};

const FLOORS = {
  'C-081': ['The shape comes from the data', 'at every level: the form drawn = the form measured; 0 nodes neither drawn nor folded; 0 links missing or invented'],
  'C-082': ['Folding never hides a link', '0 links leaving a folded box without a line to its edge; at least one fold in the walk'],
  'C-083': ['A summary never claims done over unfinished work', '0 boxes saying done over a child that is not done'],
  'C-084': ['The plan as defined against what happened', "every step of the transcript's plan drawn with its status; written order and order in time both drawn, apart; extras = calls outside every step"],
  'C-085': ['A step up close', 'every file changed (and how), command and helper of the step shown; time within 1 s; tokens shown'],
  'C-086': ['One level at a time, with a path back', 'below the group view a path back; only the opened box\'s nodes shown (others as stubs)'],
};
export const checks = PV_IDS.map((id) => ({ id, levels: [2], floor: FLOORS[id][1], title: FLOORS[id][0], run: runOf(id) }));
