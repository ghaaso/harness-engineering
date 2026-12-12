#!/usr/bin/env node
// own-pace.mjs: how a plain Claude Code session works, read from the transcripts on this PC.
// Method: METHOD.md beside this file. Plain Node, nothing installed, nothing sent anywhere.
//   node own-pace.mjs scan <outdir> <k> <K>   read shard k of K (balanced by size), write <outdir>/shard-k.jsonl
//   node own-pace.mjs merge <outdir>          join the shards (private detail stays in <outdir>)
// The output folder must be outside every repository: it holds folder names and request excerpts.
import fs from 'fs'; import path from 'path'; import readline from 'readline';

const ROOT = 'C:/Users/User/.claude/projects';
const STALL_MS = 15 * 60 * 1000;   // METHOD 3: the PC's sleep timer
const A_START = 150;               // METHOD 7: the packet's a
// longest a call of each kind can run by itself (a shell command's own limit is 600 s); helpers have none
const CAP = { cmd: 630e3, write: 120e3, read: 300e3, other: 600e3, owner: Infinity, helper: Infinity };

// ---------- kinds of tool (METHOD 4) ----------
const EDIT = new Set(['Edit', 'Write', 'MultiEdit', 'NotebookEdit']);
const READ = new Set(['Read', 'Grep', 'Glob', 'LS', 'ToolSearch', 'WebFetch', 'WebSearch', 'NotebookRead']);
const CMD = new Set(['Bash', 'PowerShell', 'BashOutput', 'KillShell', 'KillBash', 'Monitor', 'TaskOutput', 'TaskStop']);
const HELPER = new Set(['Agent', 'Task']);
const OWNER = new Set(['AskUserQuestion', 'ExitPlanMode']);
function toolCat(n) {
  if (EDIT.has(n)) return 'write'; if (READ.has(n)) return 'read'; if (CMD.has(n)) return 'cmd';
  if (HELPER.has(n)) return 'helper'; if (OWNER.has(n)) return 'owner';
  if (/^mcp__.*(read|search|find|get_page_text|query|list|get_)/i.test(n)) return 'read';
  return 'other';
}
const TEST_RE = /\b(npm|pnpm|yarn|bun)\s+(run\s+)?test\b|\bnode\s+(--test\b|[^|;&\n]*\.test\.(m?js|cjs|ts))|\bjest\b|\bvitest\b|\bmocha\b|\bpytest\b|\b-m\s+unittest\b|\bcargo\s+(test|nextest)\b|\bgo\s+test\b|\bdotnet\s+test\b|\bflutter\s+test\b|\bgradlew?(\.bat)?\s+\S*[tT]est|\bplaywright\s+test\b|\bphpunit\b|\bdeno\s+test\b|\bnpx\s+tsx?\s+[^|;&\n]*\.test\./i;
const CODE_EXT = new Set('js mjs cjs ts tsx jsx mts cts py rs go java kt kts cs dart php rb swift c cc cpp h hpp m mm sql vue svelte css scss less sh ps1 psm1 html htm lua r scala ex exs erl hs ml fs clj gd'.split(' '));
const TEST_PATH = /(^|\/)(tests?|__tests__|spec|specs|e2e|testing)\//i;
const TEST_NAME = /(\.|_|-)(test|spec)s?\.[a-z0-9]+$|(^|\/)test_[^/]+\.py$|(^|\/)tests?\.[a-z0-9]+$/i;
const SHELL_WRITE = new RegExp('(>{1,2}|\\btee\\s+(-a\\s+)?)\\s*["\']?[^\\s"\'|;&<>]+\\.(' + [...CODE_EXT].join('|') + ')\\b|\\bsed\\s+-i|\\bperl\\s+-p?i|Set-Content|Add-Content|Out-File|WriteAllText|writeFileSync', 'i');
const extOf = (f) => (f.match(/\.([A-Za-z0-9]+)$/) || [, ''])[1].toLowerCase();
const normPath = (f) => String(f || '').replace(/\\/g, '/').toLowerCase();
const isCode = (f) => CODE_EXT.has(extOf(f));
const isTestFile = (f) => TEST_PATH.test(normPath(f)) || TEST_NAME.test(normPath(f));

// ---------- definitions (METHOD 5) ----------
const KW = new Set('if for while switch catch return function else do try with elif match when new await typeof sizeof foreach using lock fixed yield throw delete in of case constructor_call super this print assert'.split(' '));
const MODS = '(?:(?:public|private|protected|internal|static|async|override|virtual|final|abstract|get|set|readonly|export|default|unsafe|extern|sealed|partial|synchronized|inline|suspend|open|operator|external|factory|const|late|required|covariant)\\s+)*';
const DEF_RES = [
  /^\s*(?:export\s+)?(?:default\s+)?(?:async\s+)?function\s*\*?\s*([A-Za-z_$][\w$]*)/,
  /^\s*(?:export\s+)?(?:default\s+)?(?:declare\s+)?(?:abstract\s+)?(?:(?:public|private|internal|protected|sealed|static|partial|final|data|open|inner|enum|annotation|value)\s+)*(?:class|interface|enum|struct|trait|record|object|module|mixin|extension|namespace|protocol|union)\s+([A-Za-z_$][\w$]*)/,
  /^\s*(?:export\s+)?(?:declare\s+)?type\s+([A-Za-z_$][\w$]*)\s*(?:<[^>]*>)?\s*=/,
  /^\s*(?:export\s+)?(?:const|let|var)\s+([A-Za-z_$][\w$]*)\s*(?::[^=]+)?=\s*(?:async\s+)?(?:function\b|\([^)]*\)?\s*(?::[^=]+)?=>|[A-Za-z_$][\w$]*\s*=>|\(|\{|\[|class\b|[A-Za-z_$][\w$.]*\()/,
  /^\s*(?:async\s+)?def\s+([A-Za-z_]\w*)/,
  /^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?(?:async\s+)?(?:unsafe\s+)?(?:extern\s+"[^"]*"\s+)?fn\s+([A-Za-z_]\w*)/,
  /^\s*impl(?:<[^>]*>)?\s+(?:[\w:<>, ]+\s+for\s+)?([A-Za-z_][\w:]*)/,
  /^\s*macro_rules!\s*([A-Za-z_]\w*)/,
  /^func\s+(?:\([^)]*\)\s*)?([A-Za-z_]\w*)/,
  /^\s*(?:(?:public|private|protected|internal|override|suspend|inline|open|abstract|operator|infix|tailrec)\s+)*fun\s+(?:<[^>]*>\s*)?(?:[\w.]+\.)?([A-Za-z_]\w*)/,
  /^\s*create\s+(?:or\s+replace\s+)?(?:table|function|view|procedure|trigger|index|type|policy)\s+(?:if\s+not\s+exists\s+)?([\w."]+)/i,
  /^\s*(?:local\s+)?function\s+([\w.:]+)/,
  new RegExp('^\\s*' + MODS + '(?:[\\w<>\\[\\],.?]+\\s+)?\\*?([A-Za-z_$][\\w$]*)\\s*(?:<[^>]*>)?\\s*\\([^;]*\\)\\s*(?::\\s*[^{;=]+)?\\s*(?:async\\s*)?(?:\\{|=>)\\s*$'),
  /^\s*([A-Za-z_$][\w$]*)\s*:\s*(?:async\s+)?(?:function\b|\([^)]*\)\s*=>)/,
];
const ALLMAN = new RegExp('^\\s*' + MODS + '[\\w<>\\[\\],.?]+\\s+([A-Za-z_]\\w*)\\s*\\([^;]*\\)\\s*$');
const CSS_RULE = /^\s*([^{}@;\/][^{};]*?)\s*\{\s*$/;

function defs(text, ext) {
  const lines = text.split('\n'); const out = []; const stack = []; const owner = new Int32Array(lines.length).fill(-1);
  const css = /^(css|scss|less)$/.test(ext); let lastNB = -1;
  const indent = (L) => { const m = L.match(/^[ \t]*/)[0]; return m.replace(/\t/g, '    ').length; };
  for (let i = 0; i < lines.length; i++) {
    const L = lines[i]; if (!L.trim()) continue; const ind = indent(L); let closedHere = false;
    const top0 = stack[stack.length - 1];
    if (top0 && top0.allman && top0.start === lastNB && L.trim() === '{' && ind === top0.ind) { lastNB = i; continue; }
    while (stack.length) {
      const top = stack[stack.length - 1];
      if (ind > top.ind) break;
      if (ind === top.ind && /^\s*([}\])]|end\b|<\/)/.test(L)) { top.end = i; stack.pop(); closedHere = true; break; }
      top.end = lastNB; stack.pop();
    }
    if (!closedHere) {
      let name = null; let allman = false;
      if (css) { const m = L.match(CSS_RULE); if (m) name = m[1].replace(/\s+/g, ' '); }
      else {
        for (const re of DEF_RES) { const m = L.match(re); if (m && m[1] && !KW.has(m[1])) { name = m[1]; break; } }
        if (!name) { const m = L.match(ALLMAN); if (m && !KW.has(m[1])) { let j = i + 1; while (j < lines.length && !lines[j].trim()) j++; if (j < lines.length && lines[j].trim() === '{') { name = m[1]; allman = true; } } }
      }
      if (name) { const q = (stack.length ? stack[stack.length - 1].q + '.' : '') + name; const d = { q, start: i, end: i, ind, first: L.trim(), allman }; out.push(d); stack.push(d); }
    }
    lastNB = i;
  }
  while (stack.length) { const d = stack.pop(); d.end = lastNB; }
  // innermost owner of each line; defs come in start order, inner after outer
  out.forEach((d, k) => { for (let i = d.start; i <= d.end && i < lines.length; i++) owner[i] = k; });
  const seen = new Map(); const byKey = new Map();
  out.forEach((d, k) => { const n = (seen.get(d.q) || 0) + 1; seen.set(d.q, n); d.key = n > 1 ? d.q + '#' + n : d.q; d.body = []; byKey.set(d.key, d); });
  const top = [];
  lines.forEach((L, i) => { const k = owner[i]; if (k >= 0) out[k].body.push(L.trim()); else if (L.trim()) top.push(L.trim()); });
  return { byKey, top: top.join('\n') };
}

// places changed between two texts of one file: Map key -> parts (METHOD 5)
function placesBetween(before, after, ext) {
  const res = new Map();
  const A = defs(before || '', ext), B = defs(after || '', ext);
  for (const [k, d] of B.byKey) {
    const o = A.byKey.get(k);
    if (!o) res.set(k, 2);
    else if (o.body.join('\n') !== d.body.join('\n')) res.set(k, 1 + (o.first !== d.first ? 1 : 0));
  }
  for (const k of A.byKey.keys()) if (!B.byKey.has(k)) res.set(k, 2);
  if (A.top !== B.top) res.set('(top level)', 1);
  return res;
}
// when the text before is missing: names in the edit's own old and new text, else file and hunk
function placesFromStrings(oldS, newS, ext) {
  const res = new Map(); const A = defs(oldS || '', ext), B = defs(newS || '', ext);
  for (const [k, d] of B.byKey) { const o = A.byKey.get(k); res.set(k, o ? 1 + (o.first !== d.first ? 1 : 0) : 2); }
  for (const k of A.byKey.keys()) if (!B.byKey.has(k)) res.set(k, 2);
  if (!res.size) res.set('(hunk) ' + String(oldS || newS || '').split('\n').find((l) => l.trim()) ?.trim().slice(0, 80), 1);
  return res;
}
function applyEdit(text, oldS, newS, all) {
  if (typeof text !== 'string' || typeof oldS !== 'string') return null;
  if (oldS === '') return newS;
  if (!text.includes(oldS)) return null;
  return all ? text.split(oldS).join(newS) : text.replace(oldS, () => newS);
}
function editPlaces(name, input, r) {
  const file = (r && r.filePath) || input.file_path || input.notebook_path || '';
  const ext = extOf(file); let places = null;
  try {
    if (name === 'NotebookEdit') places = new Map([['(cell)', 1]]);
    else if (name === 'Write') {
      const before = r && typeof r.originalFile === 'string' ? r.originalFile : '';
      const after = typeof input.content === 'string' ? input.content : (r && r.content) || '';
      places = placesBetween(before, after, ext);
    } else if (name === 'Edit' || name === 'MultiEdit') {
      const before = r && typeof r.originalFile === 'string' ? r.originalFile : null;
      const edits = name === 'Edit' ? [{ old_string: input.old_string, new_string: input.new_string, replace_all: input.replace_all }] : (input.edits || []);
      let after = before;
      for (const e of edits) { after = applyEdit(after, e.old_string, e.new_string, e.replace_all); if (after == null) break; }
      if (before != null && after != null) places = placesBetween(before, after, ext);
      else { places = new Map(); for (const e of edits) for (const [k, v] of placesFromStrings(e.old_string, e.new_string, ext)) places.set(k, Math.max(v, places.get(k) || 0)); }
    }
  } catch (e) { places = new Map([['(unreadable)', 1]]); }
  return { file: normPath(file), places: places || new Map() };
}

// the program a shell command runs: its first word after cd, env settings and wrappers (a generic tool name)
function cmdHead(cmd) {
  let c = String(cmd).replace(/^\s*(cd\s+("[^"]*"|'[^']*'|\S+)\s*(&&|;)\s*)+/, '');
  c = c.replace(/^\s*((export\s+)?[A-Za-z_][A-Za-z0-9_]*=("[^"]*"|'[^']*'|\S*)\s+)+/, '').replace(/^\s*(timeout\s+\S+|time|nohup|sudo|exec|&)\s+/, '');
  const w = (c.match(/^\s*("[^"]*"|'[^']*'|\S+)/) || [, ''])[1].replace(/["']/g, '');
  const b = w.split(/[\\/]/).pop().toLowerCase().replace(/\.(exe|cmd|bat|sh|ps1)$/, '');
  return /^[a-z][a-z0-9._+-]{0,20}$/.test(b) ? b : '(other)';
}
// ---------- reading one transcript ----------
function textOf(c) { if (typeof c === 'string') return c; if (Array.isArray(c)) return c.filter((x) => x && x.type === 'text').map((x) => x.text || '').join('\n'); return ''; }
function promptOrigin(o, text) {
  const k = (o.origin && o.origin.kind) || o.turnOrigin || null;
  if (k) return k === 'task-notification' ? 'task_notification' : k;
  const t = text.trimStart();
  if (t.startsWith('<task-notification>')) return 'task_notification';
  if (t.startsWith('<side-sessions-event>') || t.startsWith('<ci-monitor-event>')) return 'host_synthetic';
  return 'human';
}
async function readTranscript(file) {
  const ev = []; const tools = new Map(); const edits = []; const toks = []; const shell = []; const tests = [];
  const seenMsg = new Set();
  const rl = readline.createInterface({ input: fs.createReadStream(file, { encoding: 'utf8' }), crlfDelay: Infinity });
  for await (const line of rl) {
    if (!line) continue;
    // app records carry their type as the first key; user and assistant records are kept whole
    if (line.startsWith('{"type":"')) { const v = line.slice(9, 20); if (!v.startsWith('user"') && !v.startsWith('assistant"')) continue; }
    let o; try { o = JSON.parse(line); } catch { continue; }
    if (o.type !== 'user' && o.type !== 'assistant') continue;
    const t = Date.parse(o.timestamp); if (!t) continue;
    const msg = o.message || {};
    if (o.type === 'assistant') {
      const content = Array.isArray(msg.content) ? msg.content : [];
      const model = String(msg.model || ''); const synthetic = /synthetic/.test(model) || o.isApiErrorMessage;
      if (msg.id && msg.usage && !seenMsg.has(msg.id) && !synthetic) {
        seenMsg.add(msg.id); const u = msg.usage;
        toks.push({ t, id: msg.id, n: (u.input_tokens || 0) + (u.cache_creation_input_tokens || 0) + (u.cache_read_input_tokens || 0) + (u.output_tokens || 0), out: u.output_tokens || 0, model: model.replace(/^claude-/, '') });
      }
      const stop = msg.stop_reason === 'end_turn' || msg.stop_reason === 'stop_sequence';
      if (!content.length) ev.push({ t, k: 'a', c: 'other', stop });
      content.forEach((b, j) => {
        const last = j === content.length - 1; let c = 'other';
        if (b.type === 'thinking' || b.type === 'redacted_thinking') c = 'think';
        else if (b.type === 'text') c = 'text';
        else if (b.type === 'tool_use') {
          const tc = toolCat(b.name); c = tc === 'write' ? 'write' : tc === 'read' ? 'read' : tc === 'cmd' ? 'cmdgen' : tc === 'helper' ? 'helpergen' : 'other';
          const inp = b.input || {}; const rec = { name: b.name, cat: tc, t0: t, t1: null, owner: tc === 'owner', err: false };
          if (tc === 'write') rec.input = inp;
          if (tc === 'cmd') { const cmd = String(inp.command || ''); rec.test = TEST_RE.test(cmd); rec.head = b.name === 'Bash' || b.name === 'PowerShell' ? cmdHead(cmd) : b.name; if (SHELL_WRITE.test(cmd)) shell.push({ t }); }
          tools.set(b.id, rec);
        }
        ev.push({ t, k: 'a', c, stop: stop && last, synthetic, toolId: b.type === 'tool_use' ? b.id : undefined });
      });
    } else {
      const c = msg.content;
      const results = Array.isArray(c) ? c.filter((x) => x && x.type === 'tool_result') : [];
      if (results.length) {
        for (const b of results) {
          const rec = tools.get(b.tool_use_id); if (!rec || rec.t1) continue;
          rec.t1 = t; rec.err = !!b.is_error;
          const pd = o.permissionDecision; if (pd && typeof pd === 'object' && String(pd.source || '').startsWith('user')) rec.owner = true;
          if (rec.cat === 'write' && !rec.err) { const e = editPlaces(rec.name, rec.input || {}, o.toolUseResult && typeof o.toolUseResult === 'object' ? o.toolUseResult : null); edits.push({ t, ...e }); }
          if (rec.cat === 'cmd' && rec.test) { const r = o.toolUseResult || {}; tests.push({ t, ok: !rec.err, bgId: r.backgroundTaskId ? b.tool_use_id : null }); }
          delete rec.input;
        }
        ev.push({ t, k: 'r' });
        continue;
      }
      if (o.isCompactSummary || o.toolUseResult) continue;
      const hasField = !!((o.origin && o.origin.kind) || o.turnOrigin);
      if (o.isMeta && !(hasField && promptOrigin(o, '') !== 'human')) continue;
      const raw = textOf(c); const text = raw.replace(/<system-reminder>[\s\S]*?<\/system-reminder>/g, '').trim(); if (!raw.trim()) continue;
      const tt = text;
      if (tt.startsWith('[Request interrupted')) { ev.push({ t, k: 'x' }); continue; }
      if (!hasField && (!tt || tt.startsWith('<local-command') || tt.startsWith('Caveat:'))) continue;
      const origin = promptOrigin(o, text);
      const e = { t, k: 'p', origin, uuid: o.uuid || (o.promptId ? 'p' + o.promptId : null) };
      e.text = text.slice(0, 400);
      if (origin === 'task_notification') {
        const m = text.match(/<tool-use-id>\s*([\w-]+)\s*<\/tool-use-id>/); if (m) e.toolId = m[1];
        const x = text.match(/exit code (\d+)/i); if (x) e.exit = +x[1];
      }
      ev.push(e);
    }
  }
  ev.sort((a, b) => a.t - b.t);
  for (const e of ev) if (e.k === 'p' && e.toolId) { const r = tools.get(e.toolId); if (r && r.cat === 'cmd' && r.test) { const ts = tests.find((x) => x.bgId === e.toolId); if (ts) { ts.t = e.t; ts.ok = e.exit === undefined ? ts.ok : e.exit === 0; } } }
  return { ev, tools, edits, toks, shell, tests };
}

// ---------- the sweep (METHOD 3, 4) ----------
const ZERO = () => ({ write: 0, read: 0, cmd: 0, test: 0, bg: 0, think: 0, text: 0, cmdgen: 0, helpergen: 0, helper: 0, other: 0 });
function sweep(tr, isHelper) {
  const { ev, tools } = tr; const stretches = []; let cur = null; let open = false; const active = new Set(); let prev = null;
  const helperTime = new Map(); // tool id -> ms, inside the stretch that owns it
  const start = (e, origin) => { cur = { heads: {}, bgHeads: {}, t0: e.t, t1: e.t, uuid: e.uuid || null, origin, text: e.text || '', sh: ZERO(), owner: 0, otherWait: 0, stall: 0, unexplained: 0, unrecorded: 0, helperTime: new Map(), perms: 0, asks: 0 }; stretches.push(cur); };
  if (isHelper && ev.length) start(ev[0], 'helper');
  for (let i = 0; i < ev.length; i++) {
    const e = ev[i];
    if (prev && cur) {
      const dt = e.t - prev.t;
      if (dt > 0) {
        if (!open) {
          if (e.k === 'p' && e.origin === 'human') { /* the owner's own time: between stretches */ }
          else if (e.k === 'p' && e.origin === 'task_notification') {
            const r = e.toolId && tools.get(e.toolId);
            if (r && r.cat === 'helper') cur.helperTime.set(e.toolId, (cur.helperTime.get(e.toolId) || 0) + dt); else { cur.sh.bg += dt; const h = (r && r.head) || '(unknown)'; cur.bgHeads[h] = (cur.bgHeads[h] || 0) + dt; }
          } else if (e.k === 'p') cur.otherWait += dt;
          else cur.unexplained += dt;
        } else {
          let act = [...active].map((id) => [id, tools.get(id)]);
          // a call longer than its tool can run was waiting on something not recorded (an approval asked in an
          // older transcript without a permission record, or the PC asleep): the excess is left out (METHOD 3)
          let work = dt;
          if (act.length && !act.some(([, r]) => r.owner)) {
            const within = act.filter(([, r]) => r.t0 + CAP[r.cat] > prev.t);
            const room = within.length ? Math.max(...within.map(([, r]) => r.t0 + CAP[r.cat] - prev.t)) : 0;
            work = Math.min(dt, room); cur.unrecorded += dt - work; act = within;
          }
          if (!act.length && e.k === 'p' && e.origin === 'human' && dt > 60e3) cur.owner += dt; // a call cut off, then his next message
          else if (act.some(([, r]) => r.owner)) cur.owner += dt;
          else if (act.length && work > 0) {
            const share = work / act.length;
            for (const [id, r] of act) {
              if (r.cat === 'helper') cur.helperTime.set(id, (cur.helperTime.get(id) || 0) + share);
              else if (r.cat === 'cmd') { cur.sh[r.test ? 'test' : 'cmd'] += share; cur.heads[r.head] = (cur.heads[r.head] || 0) + share; }
              else cur.sh[r.cat === 'owner' ? 'other' : r.cat] += share;
            }
          } else if (dt > STALL_MS) cur.stall += dt;
          else if (e.k === 'a') cur.sh[e.c] += dt;
          else cur.sh.other += dt;
        }
      }
    }
    // the event itself
    if (e.k === 'p') {
      if (e.origin === 'human' && !isHelper) { if (cur) cur.t1 = prev ? prev.t : e.t; start(e, 'human'); }
      else if (!cur) start(e, e.origin);
      open = true;
    } else if (e.k === 'a') {
      if (!cur) start(e, 'none');
      open = !e.stop;
    } else if (e.k === 'r') open = true;
    else if (e.k === 'x') open = false;
    // tools: a call opens when its block is logged, closes at its result
    if (e.k === 'a' || e.k === 'r') {
      for (const id of [...active]) { const r = tools.get(id); if (r.t1 <= e.t) active.delete(id); }
      if (e.k === 'a' && e.toolId) { const r = tools.get(e.toolId); if (r && r.t1 && r.t1 > e.t) active.add(e.toolId); }
    }
    if (cur) cur.t1 = e.t;
    prev = e;
  }
  // permissions he granted and questions he answered, per stretch
  for (const [, r] of tools) { const s = stretchAt(stretches, r.t0); if (!s) continue; if (r.cat === 'owner') s.asks++; else if (r.owner) s.perms++; }
  return stretches;
}
function stretchAt(stretches, t) { let s = null; for (const x of stretches) { if (x.t0 <= t) s = x; else break; } return s; }

// a helper's shares with its own helpers resolved, as proportions of its working time
function resolveHelper(h, byTool, depth = 0) {
  if (h.resolved) return h.resolved;
  const s = h.stretches[0]; const sh = { ...(s ? s.sh : ZERO()) };
  if (s) for (const [id, ms] of s.helperTime) { const c = byTool.get(id); if (c && depth < 6) { const p = resolveHelper(c, byTool, depth + 1); for (const k in p) sh[k] += ms * p[k]; } else sh.helper += ms; }
  const tot = Object.values(sh).reduce((a, b) => a + b, 0) || 1; const p = {}; for (const k in sh) p[k] = sh[k] / tot;
  h.resolved = p; return p;
}

async function readSession(mainFile) {
  const dir = mainFile.replace(/\.jsonl$/, ''); const subDir = path.join(dir, 'subagents');
  const main = await readTranscript(mainFile); const stretches = sweep(main, false);
  const helpers = [];
  if (fs.existsSync(subDir)) for (const f of fs.readdirSync(subDir).filter((x) => x.endsWith('.jsonl'))) {
    let meta = {}; try { meta = JSON.parse(fs.readFileSync(path.join(subDir, f.replace(/\.jsonl$/, '.meta.json')), 'utf8')); } catch {}
    const tr = await readTranscript(path.join(subDir, f)); helpers.push({ meta, tr, stretches: sweep(tr, true) });
  }
  const byTool = new Map(); for (const h of helpers) if (h.meta.toolUseId) byTool.set(h.meta.toolUseId, h);
  // per stretch: shares with helpers folded in, places, tokens, tests
  const out = [];
  const all = [{ tr: main, main: true }, ...helpers.map((h) => ({ tr: h.tr, main: false }))];
  for (const s of stretches) {
    const sh = { ...s.sh }; let helperUnknown = 0;
    for (const [id, ms] of s.helperTime) { const h = byTool.get(id); if (h) { const p = resolveHelper(h, byTool); for (const k in p) sh[k] += ms * p[k]; } else helperUnknown += ms; }
    sh.helper += helperUnknown;
    out.push({ s, sh, places: new Map(), nonCode: new Set(), files: new Set(), toks: 0, out: 0, models: {}, helperModels: {}, answers: 0, shell: 0, tests: [], lastEdit: 0, firstEdit: 0, helpers: 0 });
  }
  const find = (t) => { let k = -1; for (let i = 0; i < stretches.length; i++) { if (stretches[i].t0 <= t) k = i; else break; } return k >= 0 ? out[k] : (out[0] || null); };
  for (const h of helpers) { const x = find(h.tr.ev.length ? h.tr.ev[0].t : 0); if (x) x.helpers++; }
  for (const { tr, main: isMain } of all) {
    for (const e of tr.edits) {
      const x = find(e.t); if (!x) continue;
      if (!isCode(e.file)) { x.nonCode.add(e.file); continue; }
      x.files.add(e.file); if (!x.firstEdit) x.firstEdit = e.t; x.lastEdit = Math.max(x.lastEdit, e.t);
      const test = isTestFile(e.file);
      for (const [k, v] of e.places) { const key = (test ? 'T|' : 'C|') + e.file + '|' + k; x.places.set(key, Math.max(v, x.places.get(key) || 0)); }
    }
    for (const k of tr.toks) { const x = find(k.t); if (!x) continue; x.toks += k.n; x.out += k.out; const m = isMain ? x.models : x.helperModels; m[k.model] = (m[k.model] || 0) + 1; if (isMain) x.answers++; }
    for (const w of tr.shell) { const x = find(w.t); if (x) x.shell++; }
    for (const ts of tr.tests) { const x = find(ts.t); if (x) x.tests.push(ts); }
  }
  return out.map((x) => {
    const s = x.s; const work = Object.values(x.sh).reduce((a, b) => a + b, 0) / 1000;
    let parts = 0, partsTest = 0, defsN = 0; for (const [k, v] of x.places) { if (k.startsWith('T|')) partsTest += v; else { parts += v; defsN++; } }
    const after = x.tests.filter((t) => t.t >= x.lastEdit && x.lastEdit).sort((a, b) => a.t - b.t);
    const model = Object.entries(x.models).sort((a, b) => b[1] - a[1])[0];
    const r = (v) => Math.round(v / 100) / 10;
    return {
      uuid: s.uuid, origin: s.origin, start: new Date(s.t0).toISOString(), wallMin: +((s.t1 - s.t0) / 60000).toFixed(1),
      T: Math.round(work), sh: Object.fromEntries(Object.entries(x.sh).map(([k, v]) => [k, r(v)])),
      heads: Object.fromEntries(Object.entries(s.heads).map(([k, v]) => [k, r(v)])), bgHeads: Object.fromEntries(Object.entries(s.bgHeads).map(([k, v]) => [k, r(v)])), ownerWait: r(s.owner), otherWait: r(s.otherWait), stall: r(s.stall), unexplained: r(s.unexplained), unrecorded: r(s.unrecorded), perms: s.perms, asks: s.asks,
      parts, partsTest, defs: defsN, codeFiles: x.files.size, nonCodeFiles: x.nonCode.size, shellWrites: x.shell,
      testsRun: x.tests.length, testedAtEnd: after.length > 0, passed: after.length ? after[after.length - 1].ok : null,
      firstEditS: x.firstEdit ? Math.round((x.firstEdit - s.t0) / 1000) : null,
      model: model ? model[0] : '', models: x.models, helperModels: x.helperModels, tokens: x.toks, outTokens: x.out, answers: x.answers, helpers: x.helpers,
      text: s.text,
    };
  });
}

// ---------- scan ----------
function listSessions() {
  const out = [];
  for (const d of fs.readdirSync(ROOT, { withFileTypes: true })) {
    if (!d.isDirectory()) continue; const P = path.join(ROOT, d.name);
    for (const f of fs.readdirSync(P).filter((x) => x.endsWith('.jsonl'))) {
      const main = path.join(P, f); let size = fs.statSync(main).size; const sub = path.join(P, f.replace(/\.jsonl$/, ''), 'subagents');
      if (fs.existsSync(sub)) for (const g of fs.readdirSync(sub)) if (g.endsWith('.jsonl')) size += fs.statSync(path.join(sub, g)).size;
      out.push({ folder: d.name, session: f.replace(/\.jsonl$/, ''), main, size });
    }
  }
  out.sort((a, b) => b.size - a.size || a.main.localeCompare(b.main));
  return out;
}
async function scan(outdir, k, K) {
  const all = listSessions(); const load = new Array(K).fill(0); const mine = [];
  for (const s of all) { let j = 0; for (let i = 1; i < K; i++) if (load[i] < load[j]) j = i; load[j] += s.size; if (j === k) mine.push(s); }
  const outFile = path.join(outdir, `shard-${k}.jsonl`); fs.writeFileSync(outFile, '');
  let n = 0; const t0 = Date.now();
  for (const s of mine) {
    try { const rows = await readSession(s.main); for (const r of rows) fs.appendFileSync(outFile, JSON.stringify({ folder: s.folder, session: s.session, ...r }) + '\n'); }
    catch (e) { fs.appendFileSync(path.join(outdir, `errors-${k}.txt`), s.main + ' ' + (e && e.stack || e) + '\n'); }
    n++; if (n % 10 === 0) fs.writeFileSync(path.join(outdir, `progress-${k}.txt`), `${n}/${mine.length} ${Math.round((Date.now() - t0) / 1000)}s\n`);
  }
  fs.writeFileSync(path.join(outdir, `progress-${k}.txt`), `done ${n}/${mine.length} ${Math.round((Date.now() - t0) / 1000)}s\n`);
}

// ---------- merge ----------
// a project is a folder with its worktrees; research runs on well-known code are kept apart (METHOD 1)
function groupOf(folder) {
  let g = folder.replace(/--claude-worktrees-.*$/, '');
  if (/research-runs-kit-|ctt-runs|research-runs-2026-11-harness-leads/i.test(g)) return '(runs on well-known code)';
  if (/scratchpad|hook-probe|tier-hook-test|probes/i.test(g)) return '(probes and scratch)';
  g = g.replace(/^C--Users-User-/, '').replace(/^(OneDrive-Documents-|Documents-projects-|Documents-|Downloads-|C--)/, '').replace(/^.*-PROJECTS-\d+-/i, ''); // one project kept under two parent folders
  g = g.replace(/^harness-engineering-library$/, 'harness-engineering');
  if (/^AppData-Local-Claude-Data-.*scratch-workspaces/.test(g)) return '(app scratch workspaces)';
  return g;
}
function merge(outdir) {
  const rows = []; const seen = new Map();
  for (const f of fs.readdirSync(outdir).filter((x) => /^shard-\d+\.jsonl$/.test(x)))
    for (const line of fs.readFileSync(path.join(outdir, f), 'utf8').split('\n')) {
      if (!line) continue; const r = JSON.parse(line); r.group = groupOf(r.folder);
      const key = r.uuid ? r.uuid : r.session + '@' + r.start;
      const old = seen.get(key); if (old) { if (r.T > old.T) { rows[rows.indexOf(old)] = r; seen.set(key, r); } continue; }
      seen.set(key, r); rows.push(r);
    }
  // owner's typed messages per session
  const typed = {}; for (const r of rows) if (r.origin === 'human') typed[r.session] = (typed[r.session] || 0) + 1;
  for (const r of rows) { r.sessionTyped = typed[r.session] || 0; r.handedOver = r.origin !== 'human' && !typed[r.session]; }
  // letters by working time, the excluded rows last
  const tot = {}; for (const r of rows) tot[r.group] = (tot[r.group] || 0) + r.T;
  const groups = Object.keys(tot).sort((a, b) => (a.startsWith('(') - b.startsWith('(')) || tot[b] - tot[a]);
  const L = 'ABCDEFGHIJKLMNOPQSTUVWXYZ'.split(''); const letter = {}; let i = 0;
  for (const g of groups) letter[g] = g.startsWith('(runs on well-known') ? 'R' : (i < L.length ? L[i] : L[Math.floor(i / L.length) - 1] + L[i % L.length]), i += g.startsWith('(runs on well-known') ? 0 : 1;
  for (const r of rows) r.letter = letter[r.group];
  fs.writeFileSync(path.join(outdir, 'stretches.json'), JSON.stringify(rows));
  fs.writeFileSync(path.join(outdir, 'KEY.md'), '# Letters to folder groups (private: never copy into a repository)\n\n' + groups.map((g) => `- ${letter[g]}: ${g} (${Math.round(tot[g] / 3600)} working hours)`).join('\n') + '\n');
  console.log('stretches', rows.length, 'groups', groups.length);
}

// ---------- report: tables by letter only (METHOD 9, 10); private excerpts stay in <outdir> ----------
// basis T: working time as METHOD 3; basis A: the same without background waits (active time)
function report(outdir, basis = 'T') {
  const rows = JSON.parse(fs.readFileSync(path.join(outdir, 'stretches.json'), 'utf8'));
  if (basis === 'A') for (const r of rows) { r.T = Math.max(0, r.T - Math.round(r.sh.bg)); r.sh.bg = 0; }
  const pace = (r) => (r.parts ? (r.T - A_START) / r.parts : null);
  const pace0 = (r) => (r.parts ? r.T / r.parts : null);
  const med = (a) => { a = a.filter((x) => x != null && isFinite(x)).sort((x, y) => x - y); if (!a.length) return null; const m = a.length >> 1; return a.length % 2 ? a[m] : (a[m - 1] + a[m]) / 2; };
  const q = (a, p) => { a = a.filter((x) => x != null && isFinite(x)).sort((x, y) => x - y); return a.length ? a[Math.min(a.length - 1, Math.floor(p * a.length))] : null; };
  const fold = (sh) => ({ write: sh.write, read: sh.read, cmd: sh.cmd + sh.test + sh.bg, test: sh.test, rest: sh.think + sh.text + sh.cmdgen + sh.helpergen + sh.helper + sh.other, think: sh.think });
  const shares = (set) => { const s = { write: 0, read: 0, cmd: 0, test: 0, rest: 0, think: 0 }; let tot = 0; for (const r of set) { const f = fold(r.sh); for (const k in s) s[k] += f[k]; tot += f.write + f.read + f.cmd + f.rest; } const o = {}; for (const k in s) o[k] = tot ? +(100 * s[k] / tot).toFixed(1) : null; return o; };
  const f1 = (x) => (x == null ? null : +x.toFixed(2));
  const own = rows.filter((r) => r.letter !== 'R'); const runs = rows.filter((r) => r.letter === 'R');
  const over = (set, m) => set.filter((r) => r.T >= m * 60);
  const summary = (set) => ({
    stretches: set.length, hours: +(set.reduce((a, r) => a + r.T, 0) / 3600).toFixed(1),
    over30: over(set, 30).length, over60: over(set, 60).length, over120: over(set, 120).length,
    withCode: set.filter((r) => r.parts > 0).length, parts: set.reduce((a, r) => a + r.parts, 0),
    paceMedianOver30_50parts: f1(med(over(set, 30).filter((r) => r.parts >= 50).map(pace))),
    shares: shares(set), sharesOver30: shares(over(set, 30)), sharesOver60: shares(over(set, 60)),
  });
  const out = { made: new Date().toISOString(), basis, all: summary(own), runsOnWellKnownCode: summary(runs) };
  // pace among long stretches
  for (const m of [30, 60, 120]) {
    const s = over(own, m).filter((r) => r.parts >= 50);
    out['paceOver' + m] = { n: s.length, b_q25: f1(q(s.map(pace), 0.25)), b_median: f1(med(s.map(pace))), b_q75: f1(q(s.map(pace), 0.75)), b0_median: f1(med(s.map(pace0))), parts_median: med(s.map((r) => r.parts)), tested: s.filter((r) => r.testedAtEnd).length, passed: s.filter((r) => r.passed === true).length };
  }
  // by project and by model
  const by = (key) => { const g = {}; for (const r of own) { const k = key(r) || '(none)'; (g[k] = g[k] || []).push(r); } return Object.fromEntries(Object.entries(g).sort((a, b) => b[1].reduce((x, r) => x + r.T, 0) - a[1].reduce((x, r) => x + r.T, 0)).map(([k, v]) => [k, summary(v)])); };
  out.byProject = by((r) => r.letter); out.byModel = by((r) => r.model);
  // the pass line's pace
  const big = own.filter((r) => r.parts >= 300);
  out.passLine = { partsAtLeast300: big.length, b3: big.filter((r) => pace(r) >= 3).length, b5: big.filter((r) => pace(r) >= 5).length, b7: big.filter((r) => pace(r) >= 7).length,
    list: big.sort((a, b) => pace(b) - pace(a)).map((r) => ({ letter: r.letter, min: Math.round(r.T / 60), parts: r.parts, defs: r.defs, b: f1(pace(r)), model: r.model, tested: r.testedAtEnd, passed: r.passed, shares: shares([r]), typedInSession: r.sessionTyped, handedOver: r.handedOver })) };
  const headsOf = (set, key) => { const h = {}; let tot = 0; for (const r of set) for (const [k, v] of Object.entries(r[key] || {})) { h[k] = (h[k] || 0) + v; tot += v; } return Object.entries(h).sort((a, b) => b[1] - a[1]).slice(0, 12).map(([k, v]) => [k, +(v / 3600).toFixed(1), +(100 * v / (tot || 1)).toFixed(1)]); };
  out.commandsOver30 = { foreground: headsOf(over(own, 30), 'heads'), background: headsOf(over(own, 30), 'bgHeads') };
  // the longest stretches
  const longest = own.slice().sort((a, b) => b.T - a.T).slice(0, 10);
  out.longest = longest.map((r, i) => ({ rank: i + 1, letter: r.letter, min: Math.round(r.T / 60), wallMin: Math.round(r.wallMin), parts: r.parts, partsTest: r.partsTest, defs: r.defs, codeFiles: r.codeFiles, nonCodeFiles: r.nonCodeFiles, shellWrites: r.shellWrites, b: f1(pace(r)), model: r.model, tokensM: +(r.tokens / 1e6).toFixed(1), helpers: r.helpers, tested: r.testedAtEnd, passed: r.passed, perms: r.perms, asks: r.asks, typedInSession: r.sessionTyped, handedOver: r.handedOver, origin: r.origin, shares: shares([r]), excludedMin: Math.round((r.ownerWait + r.otherWait + r.stall + r.unexplained + r.unrecorded) / 60) }));
  // whole sessions
  const ses = {}; for (const r of own) { const s = ses[r.session] = ses[r.session] || { letter: r.letter, T: 0, parts: 0, typed: r.sessionTyped, stretches: 0, sh: ZERO(), models: {} }; s.T += r.T; s.stretches++; for (const k in r.sh) s.sh[k] += r.sh[k]; s.models[r.model] = (s.models[r.model] || 0) + r.T; }
  // places of a session: the union is not kept by stretch, so the sum of stretch parts is an upper bound
  for (const r of own) ses[r.session].parts += r.parts;
  const S = Object.values(ses);
  out.sessions = { n: S.length, over60: S.filter((s) => s.T >= 3600).length, over120: S.filter((s) => s.T >= 7200).length, over240: S.filter((s) => s.T >= 14400).length,
    longest: S.sort((a, b) => b.T - a.T).slice(0, 10).map((s) => ({ letter: s.letter, hours: +(s.T / 3600).toFixed(1), typed: s.typed, stretches: s.stretches, partsSumUpper: s.parts, bUpper: s.parts ? f1((s.T - A_START) / s.parts) : null, shares: shares([s]) })) };
  // the excluded time
  const ex = (k) => +(own.reduce((a, r) => a + (r[k] || 0), 0) / 3600).toFixed(1);
  out.excludedHours = { ownerInsideTurns: ex('ownerWait'), otherSessionsOrApp: ex('otherWait'), stalls: ex('stall'), unexplained: ex('unexplained'), unrecordedWaitsInCalls: ex('unrecorded') };
  out.runsDetail = runs.filter((r) => r.T >= 300).sort((a, b) => b.T - a.T).slice(0, 12).map((r) => ({ min: Math.round(r.T / 60), parts: r.parts, defs: r.defs, b: f1(pace(r)), model: r.model, origin: r.origin, shares: shares([r]) }));
  fs.writeFileSync(path.join(outdir, `public-${basis}.json`), JSON.stringify(out, null, 1));
  // private: what each longest stretch and each pass-line stretch was asked, for describing its kind of work
  const priv = [...longest, ...big].map((r) => `## ${r.letter} ${Math.round(r.T / 60)} min, ${r.parts} parts, ${r.folder} ${r.session} ${r.start}\n${(r.text || '').slice(0, 300)}\n`).join('\n');
  fs.writeFileSync(path.join(outdir, `EXCERPTS-PRIVATE-${basis}.md`), priv);
  console.log(JSON.stringify(out.all), '\n', JSON.stringify(out.passLine.list.slice(0, 3)));
}

const [, , mode, outdir, k, K] = process.argv;
if (mode === 'report') { report(outdir, 'T'); report(outdir, 'A'); }
else if (mode === 'scan') await scan(outdir, +k, +K);
else if (mode === 'merge') merge(outdir);
else if (mode === 'one') { const rows = await readSession(outdir); for (const r of rows) console.log(JSON.stringify({ ...r, text: undefined })); }
else console.log('usage: scan <outdir> <k> <K> | merge <outdir> | one <transcript.jsonl>');
