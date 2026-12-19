// 2026-12-19, the folder layout: the round in flight is read from rounds/ (state files, briefs/, units/, WIDTHS.md,
// plan.json); it was research-tree/build/. Where a comment below names the old folder for those, read rounds/; a brief or
// result it cites is found with: node tools/moved.mjs <old path>.
// Design gate (version 1, 2026-12-01). PreToolUse. The design skills table of the owner (fp1-0003, his word of
// 2026-11-24, docs/program/monitor/NEXT-ROUND-8.md section 5) and his order of 2026-12-01 "Record and enforce the skills
// table" (fp1-0002; fp1-0004 for Impeccable). The table is data: design-skills.json beside this file, with its source.
//   picture  a picture, prototype or page drawn for his look, before a build: ux-designer, ui-ux-pro-max (as a look-up:
//            a read of its data table ux-guidelines.csv or charts.csv), web-design-guidelines, impeccable.
//   build    a built UI shown to him after a build: ux-audit, then design-review, in that order.
//
// Refused (exit 2, one plain line):
//  1. A show of a picture or page to the owner by a design task before its case's skills are loaded. Shows: Artifact
//     publish (no action, or action publish); SendUserFile naming an image, .html, .htm, .svg or .pdf;
//     mcp__Claude_Browser__preview_start; mcp__Claude_Browser__navigate to a local page (file://, localhost, 127.x,
//     [::1], 0.0.0.0, a drive path); mcp__Claude_Browser__browser_batch holding such a navigate (added: seen in use,
//     sessions 47fc0cb4 and 948d4481); mcp__visualize__show_widget; mcp__ccd_view__show_pane of the preview pane (added:
//     it brings a started preview before him, session 47fc0cb4).
//     A design task: the caller's first prompt (its "Task:" part when the app put a "Background" part first, with
//     system reminders removed; for a helper also its description) starts with the kind "design:" or says "kind
//     design", or names a skill of the table or the record fp1-0003, or uses words of UI or UX work (below); or the
//     session's state file (the .md in research-tree/build/ naming "Session <first 8 characters of its id>", newest
//     first, as fanout-gate.mjs finds it) has a line "Design case: picture" or "Design case: build". A helper of a
//     session whose own first prompt makes it a design task is one too (fewer false passes than the helper's prompt
//     alone). The case: the state file's "Design case" line, else one in the caller's first prompt, else picture.
//     Words of UI or UX work, chosen by fewest false passes: "UI" or "UX" as capital words, "user interface", "user
//     experience", "wireframe", "mockup", "visual design", "interaction design", "page design", "screen design",
//     "design skill". Trade-off: they hold a UI or UX task whose prompt has no kind, skill or record (a false pass
//     without them); the cost is a false refusal of a session that names UI or UX in passing and then shows a page,
//     which must load the table's skills (Impeccable by the owner's own call) before it can show. Bare "page",
//     "picture", "prototype" and "design" are left out: they are common in research prompts of this repository and
//     would hold most of its sessions.
//     Loaded, in the transcript of the caller's session or of any of its helpers (<session>/subagents/, all depths),
//     at or after the session's start (a line of another session id, copied by a resume, does not count):
//       - a Skill tool call of the skill whose result is not an error (toolUseResult.success not false), or a Read tool
//         call of C:/Users/User/.claude/skills/<name>/SKILL.md (the home folder of this PC) that did not fail;
//       - ui-ux-pro-max: only a Read of data/ux-guidelines.csv or data/charts.csv in its folder (its Skill call loads the
//         style catalogue the table forbids, so it does not count);
//       - impeccable: only the owner's own typed /impeccable in the session's own transcript. How the app records it
//         (session 81fb06d2, 15:20:15Z): a "user" line with origin {"kind":"human"}, not isMeta, not a sidechain, whose
//         content is a string of command tags "<command-message>impeccable</command-message>\n<command-name>/impeccable
//         </command-name>", followed (same promptId) by the app's isMeta line "Base directory for this skill:
//         ...\skills\impeccable" with no sourceToolUseID. Nothing the model writes has that form: its text and tool
//         input are "assistant" lines, tool results (a Read of a file holding the tags, the refused Skill call's
//         "Ask the user to run /impeccable") are "tool_result" blocks without origin, a helper's report reaches the
//         session as origin "task-notification", a peer message as origin "peer" and isMeta. One form remains that a
//         model can word: a session's first prompt written by another session (start_session) can carry origin human
//         once the owner sends it (session 5715c00e), so the session's first prompt never counts, and a start whose
//         prompt begins with "/impeccable" or holds the tag <command-name>/impeccable is refused (rule 3). When it is
//         missing the refusal asks for his call; nothing the model writes satisfies it.
//     build: a design-review load must come after an ux-audit load.
//  2. A helper or session start (Agent, Task, mcp__ccd_session__start_session) for design work whose prompt, or a
//     brief file it names (a .md under a briefs folder or with "brief" in its name), does not name the table (fp1-0003)
//     and its case (a line "Design case: picture" or "Design case: build"). Design work: its description or title
//     starts with "design:", or its prompt or named brief starts with that kind, says "kind design", names a skill of
//     the table or fp1-0003, or uses the words above. A brief that only talks about the table (this gate's own brief)
//     is held too and passes with a case line.
//  3. Any start whose prompt begins with "/impeccable" or holds the tag <command-name>/impeccable (the one way a model
//     could word the owner's call into a session's transcript).
//
// Cannot see: whether a loaded skill was followed or the picture checked against it (a load is a call or a Read, a
// Read with offset or limit counts); skills read through Bash, PowerShell or Grep (not counted: a refusal, never a
// pass); shows made another way (a page opened in his browser by a shell command, start, Start-Process or explorer; a
// picture path in plain text he opens himself; wrap_up text; any show tool not listed above); a design task with no
// kind, skill name, record or listed word in its first prompt and no "Design case" line in its state file; whether a
// "Design case" line is true (a picture session that writes "build" is held only to ux-audit then design-review); a
// transcript line written into the file by a script (the file is read as it stands); a model-worded prompt the owner
// sends with a click later than a session's first prompt (it would need the app's skill line too); loads in a child
// session (start_session), which has its own transcript and its own check.
// Binds sessions already running: settings entries and this file are read afresh at every call (creep-gate.mjs, measured).
// Fails open: an error, an unreadable input or an unreadable design-skills.json lets the call through and is logged.
// Log: .claude/logs/design-gate.jsonl, one line per call (t, session, agent_id, tool, decision, why).
// Replay: node .claude/hooks/design-gate.mjs --replay <session id or transcript path>   (what a show would meet now)
import { readFileSync, readdirSync, statSync, existsSync, appendFileSync, mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve, join, basename, isAbsolute } from 'node:path';
import { homedir } from 'node:os';

const here = dirname(fileURLToPath(import.meta.url));
const ROOT = process.env.DESIGN_GATE_ROOT ? resolve(process.env.DESIGN_GATE_ROOT) : resolve(here, '..', '..');
const LOGDIR = resolve(ROOT, '.claude', 'logs');
const read = (p) => { try { return readFileSync(p, 'utf8'); } catch { return ''; } };
function log(o) { try { mkdirSync(LOGDIR, { recursive: true }); appendFileSync(join(LOGDIR, 'design-gate.jsonl'), JSON.stringify({ t: Date.now(), ...o }) + '\n'); } catch {} }

// ---- the table ------------------------------------------------------------------------------------------------------
export function loadTable() {
  const t = JSON.parse(readFileSync(join(here, 'design-skills.json'), 'utf8'));
  if (!t || !t.cases || !t.skills || !t.cases.picture || !t.cases.build) throw new Error('design-skills.json has no cases or skills');
  return t;
}

// ---- words ----------------------------------------------------------------------------------------------------------
const esc = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
const UIUX_CAPS = /(?<![A-Za-z0-9_-])(UI|UX)(?![A-Za-z0-9_-])/;
const UIUX_WORDS = /\b(user[- ]interfaces?|user[- ]experiences?|wire-?frames?|mock-?ups?|visual design|interaction design|page design|screen design|design skills?)\b/i;
const CASE_RE = /^[\s>*_#-]*design case\s*:\s*[*_`]*\s*(picture|build)\b/im;
const stripReminders = (s) => String(s || '').replace(/<system-reminder>[\s\S]*?<\/system-reminder>/g, '').trim();
// The task part: the app puts "Background (from the session that started this one):" and then "Task:" before it.
function taskPart(s) {
  const t = stripReminders(s);
  if (/^Background \(from the session that started this one\)/.test(t)) { const m = t.match(/\n\s*Task:\s*\n/); if (m) return t.slice(m.index + m[0].length).trim(); }
  return t;
}
const kindOf = (s) => ((String(s || '').match(/^\s*([a-z][a-z-]*)\s*:/i) || [])[1] || '').toLowerCase();
// Why a text marks design work, or null. head: a description or title whose kind counts too.
export function designSignal(text, T, head = '') {
  const t = stripReminders(text), task = taskPart(text);
  if (kindOf(head) === 'design') return 'its kind is design';
  if (kindOf(task) === 'design') return 'its prompt starts with the kind design';
  if (/\bkind\s+design\b/i.test(t)) return 'its prompt says kind design';
  if (new RegExp('\\b' + esc(T.record) + '\\b').test(t)) return `it names ${T.record}`;
  for (const n of Object.keys(T.skills)) if (new RegExp('(?<![A-Za-z0-9_-])' + esc(n) + '(?![A-Za-z0-9_-])', 'i').test(t)) return `it names the skill ${n}`;
  const m = t.match(UIUX_CAPS) || t.match(UIUX_WORDS);
  if (m) return `it names UI or UX work ("${m[0]}")`;
  return null;
}
const caseIn = (text) => { const m = String(text || '').match(CASE_RE); return m ? m[1].toLowerCase() : null; };

// ---- paths ----------------------------------------------------------------------------------------------------------
const normP = (p) => String(p || '').replace(/\\/g, '/').replace(/^\/\/[?.]\//, '').replace(/\/+/g, '/').toLowerCase();
const HOME = normP(homedir()).replace(/\/$/, '');
const HOME_POSIX = /^[a-z]:\//.test(HOME) ? '/' + HOME[0] + HOME.slice(2) : HOME;
// The skill and the file under the user skills folder a path names, or null.
function skillFile(p) {
  const s = normP(p);
  for (const pre of [HOME + '/.claude/skills/', HOME_POSIX + '/.claude/skills/', '~/.claude/skills/']) {
    if (s.startsWith(pre)) { const rest = s.slice(pre.length); const i = rest.indexOf('/'); if (i > 0) return { skill: rest.slice(0, i), file: rest.slice(i + 1) }; }
  }
  return null;
}
const LOCAL_URL = /^(file:|(https?:\/\/)?(localhost|127\.\d+\.\d+\.\d+|\[::1\]|0\.0\.0\.0)(:\d+)?(\/|$)|[a-z]:[\\/]|\/[a-z]\/)/i;
const SHOW_EXT = /\.(png|jpe?g|gif|webp|bmp|svg|html?|pdf)$/i;

// ---- what is a show -------------------------------------------------------------------------------------------------
export function showOf(tool, ti) {
  ti = ti && typeof ti === 'object' ? ti : {};
  if (tool === 'Artifact') { const a = typeof ti.action === 'string' ? ti.action : 'publish'; return a === 'publish' ? 'an Artifact publish' : null; }
  if (tool === 'SendUserFile') {
    const fs = [].concat(ti.files || [], ti.file || [], ti.file_path || [], ti.paths || []).filter((x) => typeof x === 'string');
    const f = fs.find((x) => SHOW_EXT.test(x.split(/[?#]/)[0]));
    return f ? `sending him ${basename(f.replace(/\\/g, '/'))}` : null;
  }
  if (tool === 'mcp__Claude_Browser__preview_start') return 'a started preview';
  if (tool === 'mcp__visualize__show_widget') return 'a widget';
  if (tool === 'mcp__ccd_view__show_pane') return /preview|browser/i.test(String(ti.pane || '')) ? 'the preview pane' : null;
  if (/^mcp__Claude_Browser__/.test(tool)) {
    const urls = [];
    if (typeof ti.url === 'string') urls.push(ti.url);
    if (Array.isArray(ti.actions)) for (const a of ti.actions) if (a && a.input && typeof a.input.url === 'string' && /navigate|tab/i.test(String(a.name || ''))) urls.push(a.input.url);
    const u = urls.find((x) => LOCAL_URL.test(x.trim()));
    return u ? `the local page ${u.slice(0, 80)}` : null;
  }
  return null;
}
const START_TOOLS = new Set(['Agent', 'Task', 'mcp__ccd_session__start_session']);

// ---- the session's state file (fanout-gate.mjs's rule) ------------------------------------------------------------
export function stateFile(sess8) {
  if (!/^[0-9a-z-]{4,}$/i.test(sess8)) return null;
  const dir = resolve(ROOT, 'rounds');
  let names = []; try { names = readdirSync(dir).filter((n) => n.endsWith('.md')); } catch { return null; }
  const re = new RegExp(String.raw`\bsession\s+` + esc(sess8) + String.raw`\b`, 'i');
  const hits = names.map((n) => join(dir, n)).filter((p) => re.test(read(p)));
  if (!hits.length) return null;
  hits.sort((a, b) => statSync(b).mtimeMs - statSync(a).mtimeMs);
  return { path: hits[0], rel: hits[0].slice(ROOT.length + 1).replace(/\\/g, '/'), text: read(hits[0]) };
}

// ---- brief files a prompt names ------------------------------------------------------------------------------------
function briefTexts(prompt) {
  const out = [];
  for (const m of String(prompt || '').matchAll(/[A-Za-z0-9_.:\/\\-]+\.md\b/g)) {
    const p = m[0];
    if (!/(^|[\\/])briefs?[\\/]/i.test(p) && !/brief[^\\/]*\.md$/i.test(p)) continue;
    const cands = isAbsolute(p) || /^[A-Za-z]:/.test(p) ? [p] : [resolve(ROOT, p), resolve(ROOT, 'rounds', p)];
    for (const c of cands) { let ok = false; try { ok = statSync(c).isFile(); } catch {} if (ok) { out.push(read(c)); break; } }
  }
  return out;
}

// ---- transcripts ----------------------------------------------------------------------------------------------------
function walk(dir, pred, out = []) {
  let es = []; try { es = readdirSync(dir, { withFileTypes: true }); } catch { return out; }
  for (const e of es) { const p = join(dir, e.name); if (e.isDirectory()) walk(p, pred, out); else if (pred(e.name)) out.push(p); }
  return out;
}
export const sessDirOf = (tp) => { const s = String(tp).split(/[\\/]subagents[\\/]/); return s.length > 1 ? s[0] : String(tp).replace(/\.jsonl$/, ''); };
const textOf = (c) => (typeof c === 'string' ? c : Array.isArray(c) ? c.filter((b) => b && b.type === 'text').map((b) => String(b.text || '')).join('\n') : '');
const isConv = (o) => o && (o.type === 'user' || o.type === 'assistant') && o.message;
// The first prompt of a transcript: its first user line that is not isMeta and not a tool result.
function firstPrompt(file) {
  for (const l of read(file).split('\n')) {
    if (!l.startsWith('{') || !l.includes('"type":"user"')) continue;
    let o; try { o = JSON.parse(l); } catch { continue; }
    if (o.type !== 'user' || o.isMeta || !o.message) continue;
    const c = o.message.content;
    if (Array.isArray(c) && c.some((b) => b && b.type === 'tool_result')) continue;
    return { text: textOf(c), uuid: o.uuid || null };
  }
  return { text: '', uuid: null };
}
const CMD_ONLY = /^\s*(<command-(message|name|args)>[\s\S]*?<\/command-(message|name|args)>\s*)+$/;
// Every load of a table skill in the session: { skill, ts, how, where }. sid: the session id; T: the table.
export function loads(sessDir, sid, T) {
  const files = [[sessDir + '.jsonl', 'main'], ...walk(join(sessDir, 'subagents'), (n) => /^agent-.+\.jsonl$/.test(n)).map((f) => [f, basename(f).replace(/^agent-|\.jsonl$/g, '')])];
  const out = [];
  let start = null;
  const first = firstPrompt(sessDir + '.jsonl');
  for (const [file, who] of files) {
    const lines = read(file).split('\n');
    const pending = new Map(); // tool_use id -> { skill, ts, how }
    const objs = [];
    for (let i = 0; i < lines.length; i++) {
      const l = lines[i];
      if (!l.startsWith('{')) continue;
      const wantStart = who === 'main' && start == null && l.includes('"timestamp"');
      const cand = wantStart || l.includes('"Skill"') || /\.claude/i.test(l) || l.includes('command-name') || l.includes('Base directory for this skill') ||
        (l.includes('"tool_result"') && [...pending.keys()].some((id) => l.includes(id)));
      if (!cand) continue;
      let o; try { o = JSON.parse(l); } catch { continue; }
      if (!isConv(o)) continue;
      const ts = Date.parse(o.timestamp); if (!Number.isFinite(ts)) continue;
      if (who === 'main') {
        if (o.sessionId && sid && o.sessionId !== sid) continue; // copied from an earlier session
        if (start == null) start = ts;
      }
      if (start != null && ts < start) continue;
      objs.push({ o, ts });
      const c = Array.isArray(o.message.content) ? o.message.content : [];
      if (o.type === 'assistant') for (const b of c) {
        if (!b || b.type !== 'tool_use') continue;
        const ti = b.input || {};
        if (b.name === 'Skill') {
          const n = String(ti.skill || ti.command || '').replace(/^\//, '').split(':').pop().toLowerCase();
          if (T.skills[n] && (T.skills[n].loaded_by || []).includes('skill-call')) pending.set(b.id, { skill: n, ts, how: 'Skill call', where: who });
        } else if (b.name === 'Read') {
          const sf = skillFile(ti.file_path);
          if (sf && T.skills[sf.skill] && (T.skills[sf.skill].loaded_by || []).includes('read') && (T.skills[sf.skill].files || []).some((f) => f.toLowerCase() === sf.file)) {
            pending.set(b.id, { skill: sf.skill, ts, how: 'Read of ' + sf.file, where: who });
          }
        }
      }
      if (o.type === 'user') for (const b of c) {
        if (!b || b.type !== 'tool_result' || !pending.has(b.tool_use_id)) continue;
        const p = pending.get(b.tool_use_id); pending.delete(b.tool_use_id);
        const tur = o.toolUseResult;
        if (b.is_error === true || (tur && typeof tur === 'object' && tur.success === false)) continue;
        out.push({ ...p, ts: Math.max(p.ts, ts) });
      }
    }
    // The owner's typed command: main transcript only, never its first prompt, with the app's skill line after it.
    if (who !== 'main') continue;
    for (let k = 0; k < objs.length; k++) {
      const { o, ts } = objs[k];
      if (o.type !== 'user' || o.isMeta || o.isSidechain || o.toolUseResult !== undefined) continue;
      if (!o.origin || o.origin.kind !== 'human') continue;
      if (first.uuid && o.uuid === first.uuid) continue;
      const s = textOf(o.message.content);
      if (!CMD_ONLY.test(s)) continue;
      const cm = s.match(/<command-name>\s*\/?([^<\s]+)\s*<\/command-name>/);
      if (!cm) continue;
      const n = cm[1].toLowerCase();
      if (!T.skills[n] || !(T.skills[n].loaded_by || []).includes('owner-command')) continue;
      const app = objs.slice(k + 1, k + 8).find(({ o: q }) => q.type === 'user' && q.isMeta && !q.sourceToolUseID && (!o.promptId || q.promptId === o.promptId) &&
        (() => { const m = textOf(q.message.content).match(/^\s*Base directory for this skill:\s*(.+)/); return !!m && normP(m[1].trim()).replace(/\/$/, '').endsWith('/skills/' + n); })());
      if (app) out.push({ skill: n, ts, how: 'the owner typed /' + n, where: 'main' });
    }
  }
  return { loads: out.sort((a, b) => a.ts - b.ts), start };
}

// What a show by this session would meet: null (allowed) or the refusal line.
export function missingFor(kase, L, T) {
  const need = T.cases[kase].skills;
  const by = (n) => L.filter((x) => x.skill === n);
  const how = (n) => {
    const s = T.skills[n] || {};
    if ((s.loaded_by || []).includes('owner-command')) return `${n} (only the owner can call it: ask him to type ${s.command || '/' + n} in this session; nothing you write counts)`;
    const files = (s.files || []).map((f) => `C:/Users/User/.claude/skills/${n}/${f}`);
    return (s.loaded_by || []).includes('skill-call') ? `${n} (the Skill tool, or a Read of ${files[0]})` : `${n} (a Read of ${files.join(' or ')})`;
  };
  const missing = need.filter((n) => !by(n).length);
  if (missing.length) {
    const owner = missing.filter((n) => (T.skills[n].loaded_by || []).includes('owner-command'));
    const rest = missing.filter((n) => !owner.includes(n));
    return `this design task (case ${kase}) shows to the owner before the table's skills are loaded; load ${rest.map(how).join(', ')}${rest.length && owner.length ? '; and ' : ''}${owner.map(how).join(', ')}.`;
  }
  if (T.cases[kase].ordered) {
    for (let i = 1; i < need.length; i++) {
      const firstPrev = Math.min(...by(need[i - 1]).map((x) => x.ts));
      if (!by(need[i]).some((x) => x.ts > firstPrev)) return `case ${kase} runs ${need.join(', then ')}: ${need[i]} was loaded before ${need[i - 1]}; load ${need[i]} again now, after ${need[i - 1]}.`;
    }
  }
  return null;
}

// Is the caller a design task, and which case? Returns { why, kase }.
export function callerOf(j, T) {
  const tp = String(j.transcript_path || ''), sid = String(j.session_id || '');
  const sessDir = sessDirOf(tp);
  const st = sid ? stateFile(sid.slice(0, 8).toLowerCase()) : null;
  const stCase = st ? caseIn(st.text) : null;
  const main = firstPrompt(sessDir + '.jsonl').text;
  let own = main, head = '', whoIs = 'the session';
  if (j.agent_id) {
    const id = String(j.agent_id).replace(/^agent-/, '');
    const f = walk(join(sessDir, 'subagents'), (n) => n === `agent-${id}.jsonl`)[0];
    if (f) { own = firstPrompt(f).text; whoIs = 'this helper'; try { head = String(JSON.parse(read(f.replace(/\.jsonl$/, '.meta.json'))).description || ''); } catch {} }
  }
  let why = designSignal(own, T, head);
  if (why) why = `${whoIs}'s first prompt: ${why}`;
  if (!why && own !== main) { const w = designSignal(main, T); if (w) why = `the session's first prompt: ${w}`; }
  if (!why && stCase) why = `its state file ${st.rel} says Design case: ${stCase}`;
  const kase = stCase || caseIn(taskPart(own)) || caseIn(taskPart(main)) || T.default_case || 'picture';
  return { why, kase, sessDir, sid };
}

// A start: null, or the refusal line.
export function startCheck(tool, ti, T) {
  ti = ti && typeof ti === 'object' ? ti : {};
  const prompt = String(ti.prompt || ''), head = String(tool === 'mcp__ccd_session__start_session' ? ti.title || '' : ti.description || '');
  if (/^\s*\/impeccable\b/i.test(taskPart(prompt)) || /^\s*\/impeccable\b/i.test(prompt) || /<command-name>\s*\/?impeccable\b/i.test(prompt)) {
    return 'a start whose prompt begins with /impeccable or holds the tag <command-name>/impeccable is refused: only the owner calls Impeccable, by typing it himself (fp1-0004).';
  }
  const briefs = briefTexts(prompt);
  let why = designSignal(prompt, T, head);
  if (!why) for (const b of briefs) { why = designSignal(b, T); if (why) { why += ' (in its brief)'; break; } }
  if (!why) return null;
  const all = [prompt, ...briefs];
  const named = all.some((x) => new RegExp('\\b' + esc(T.record) + '\\b').test(x));
  const kase = all.map((x) => caseIn(x)).find(Boolean);
  if (named && kase) return null;
  const lack = [!named && `the table (${T.record})`, !kase && 'its case (a line "Design case: picture" or "Design case: build")'].filter(Boolean).join(' and ');
  return `this start is design work (${why}) but its prompt and brief do not name ${lack}; name both, so the helper loads the table's skills for its case.`;
}

// ---- replay ---------------------------------------------------------------------------------------------------------
if (process.argv[2] === '--replay') {
  let tp = process.argv[3] || '';
  if (!existsSync(tp)) {
    const base = join(homedir(), '.claude', 'projects');
    for (const d of (() => { try { return readdirSync(base); } catch { return []; } })()) {
      const f = (() => { try { return readdirSync(join(base, d)); } catch { return []; } })().find((n) => n.startsWith(tp) && n.endsWith('.jsonl'));
      if (f) { tp = join(base, d, f); break; }
    }
  }
  if (!existsSync(tp)) { console.error('no transcript for ' + process.argv[3]); process.exit(1); }
  const T = loadTable();
  const sid = basename(tp).replace(/\.jsonl$/, '');
  const c = callerOf({ transcript_path: tp, session_id: sid }, T);
  const L = loads(c.sessDir, sid, T);
  console.log(`design task: ${c.why || 'no'}; case ${c.kase}; session start ${L.start ? new Date(L.start).toISOString() : '?'}`);
  for (const x of L.loads) console.log(`  ${new Date(x.ts).toISOString().slice(11, 19)}  ${x.skill.padEnd(22)} ${x.how}  [${x.where}]`);
  // Every show the session made, judged with the loads before it.
  for (const l of read(tp).split('\n')) {
    if (!l.startsWith('{') || !l.includes('"tool_use"') || !l.includes('"assistant"')) continue;
    let o; try { o = JSON.parse(l); } catch { continue; }
    if (o.type !== 'assistant' || !o.message || !Array.isArray(o.message.content)) continue;
    const ts = Date.parse(o.timestamp);
    for (const b of o.message.content) {
      if (!b || b.type !== 'tool_use') continue;
      const s = showOf(b.name, b.input);
      if (!s) continue;
      const m = c.why ? missingFor(c.kase, L.loads.filter((x) => x.ts < ts), T) : null;
      console.log(`${new Date(ts).toISOString().slice(11, 19)}  ${m ? 'REFUSE' : 'allow '}  ${s}${m ? '\n          ' + m : ''}`);
    }
  }
  for (const k of Object.keys(T.cases)) { const m = missingFor(k, L.loads, T); console.log(`a show now, case ${k}: ${m ? 'REFUSE: ' + m : 'allow'}`); }
  process.exit(0);
}

// ---- the hook -------------------------------------------------------------------------------------------------------
let j;
try { j = JSON.parse(readFileSync(0, 'utf8')); } catch { log({ decision: 'allow', why: 'unreadable input' }); process.exit(0); }
const rec = {};
try {
  const tool = String((j && j.tool_name) || ''), ti = j && j.tool_input && typeof j.tool_input === 'object' ? j.tool_input : {};
  Object.assign(rec, { session: String((j && j.session_id) || '').slice(0, 8), agent_id: j && j.agent_id ? String(j.agent_id).slice(0, 17) : null, tool });
  if (!j || j.hook_event_name !== 'PreToolUse') { log({ ...rec, decision: 'allow', why: 'not PreToolUse' }); process.exit(0); }
  const T = loadTable();
  const deny = (why) => { log({ ...rec, decision: 'deny', why }); process.stderr.write(`design gate (${T.record}, fp1-0002): ${why}\n`); process.exit(2); };
  if (START_TOOLS.has(tool)) {
    const why = startCheck(tool, ti, T);
    if (why) deny(why);
    log({ ...rec, decision: 'allow', why: 'start' }); process.exit(0);
  }
  const show = showOf(tool, ti);
  if (!show) { log({ ...rec, decision: 'allow', why: 'not a show' }); process.exit(0); }
  const c = callerOf(j, T);
  Object.assign(rec, { show, design: c.why, kase: c.kase });
  if (!c.why) { log({ ...rec, decision: 'allow', why: 'not a design task' }); process.exit(0); }
  const L = loads(c.sessDir, c.sid, T);
  const why = missingFor(c.kase, L.loads, T);
  if (why) deny(`${show}: ${why}`);
  log({ ...rec, decision: 'allow', why: 'skills loaded', loaded: L.loads.map((x) => x.skill) });
  process.exit(0);
} catch (e) {
  log({ ...rec, decision: 'allow', why: 'error: ' + String((e && e.message) || e).slice(0, 160) });
  process.exit(0);
}
