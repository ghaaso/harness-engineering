// Fixtures for the floor checks (CHECKS.md 2.5), written by RCHK3. Plain Node, nothing installed. Reads, never changes, the
// session files; writes only into the fixture folder (outside the repository) and, for a real main fixture, checks/config.json.
//   node make-fixture.mjs [--out <dir>] [--now <ms>] [--home <dir>] [--repo <dir>] [--no-config]
//        main: a frozen copy, at one moment, of the session folders tool/server.mjs watches under <home>/.claude/projects
//        (every *.jsonl and the helper transcripts), <repo>/.claude/logs/*.jsonl, .claude/settings.json and library/INDEX.md.
//        Default out %USERPROFILE%\session-tool-checks\fixture-<date>; its path goes to checks/config.json when the source is
//        the real home folder. --home and --repo name another source (the tests use a made-up one).
//   node make-fixture.mjs --empty <fixture dir> --out <dir>     the same files, "now" two days after their last line
//   node make-fixture.mjs --sample <dir> [--now <ms>]           made up: two sessions, two hooks, a helper, a wait for him,
//                                                               a failure and a refusal (no real file is read)
//   node make-fixture.mjs --hostile <dir> [--now <ms>]          the sample plus the JSON-lines cases of FAILURE-MODES.md FM-11;
//                                                               fixture.json names the bad line (badLine) for FM-21.where
//   node make-fixture.mjs --after <dir> [--now <ms>]            main's copy as the files stood at now (default: 00:05 local of
//                                                               the last midnight passed); C-034's after fixture, in the oracle
//   node make-fixture.mjs --measure <dir>                       C-033's frozen tree (makeMeasure), in the oracle
//   main also copies the desktop app's records of its sessions (copyAppRecords; fp-F1a), unless --after; fixture.json names
//   their profiles (appProfiles) and count (appRecords). --repo also names the checkout whose session folders are copied.
// The folder is laid out so today's server runs on it unchanged: home/.claude/projects/<folders> (USERPROFILE=home),
// repo/.claude/logs (HOOK_LOGS), repo/.claude/settings.json, repo/library/INDEX.md; fixture.json holds now, the folders and
// every file with its size and sha256.
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';
import { HERE, ROOT, TOOL, sha } from './lib.mjs';

export const dash = (p) => p.replace(/[:\\/]/g, '-');                       // as tool/server.mjs names a project folder
export const watched = (repo) => [dash(repo), dash(path.join(repo, 'library')), 'C--research-runs-2026-11-harness-leads'];
const inside = (base, p) => { const r = path.relative(path.resolve(base), path.resolve(p)); return r === '' || (!r.startsWith('..') && !path.isAbsolute(r)); };

function listFiles(dir) { const o = []; const go = (p) => { for (const e of fs.readdirSync(p, { withFileTypes: true })) { const f = path.join(p, e.name); if (e.isDirectory()) go(f); else o.push(f); } }; if (fs.existsSync(dir)) go(dir); return o; }
export function writeManifest(out, extra) {
  const files = listFiles(out).filter((f) => path.basename(f) !== 'fixture.json').map((f) => { const b = fs.readFileSync(f); return { path: path.relative(out, f).split(path.sep).join('/'), size: b.length, sha256: sha(b) }; });
  const rec = { made: new Date().toISOString(), ...extra, files };
  fs.writeFileSync(path.join(out, 'fixture.json'), JSON.stringify(rec, null, 1)); return rec;
}
export function freshOut(out) {
  if (inside(ROOT, out)) throw new Error('the fixture holds whole transcripts: it goes outside the repository, not ' + out);
  if (fs.existsSync(out) && fs.readdirSync(out).length) throw new Error(out + ' is not empty: a fixture is never written over');
  fs.mkdirSync(out, { recursive: true });
}

// A JSON-lines file as it stood at the moment `now` (they are only appended to): its lines dated after now are left out, and
// its time of last writing is its last line's. False when every dated line is later: the file did not exist yet.
function copyUpTo(src, dst, now) {
  const out = []; let dated = 0, last = 0;
  for (const l of fs.readFileSync(src, 'latin1').split('\n')) {
    let t = NaN; try { const o = JSON.parse(l); t = o && (o.timestamp ? Date.parse(o.timestamp) : Number(o.t)); } catch { /* not a whole line: kept */ }
    if (Number.isFinite(t)) { dated++; if (t > now) continue; last = Math.max(last, t); }
    out.push(l);
  }
  if (dated && !last) return false;
  fs.mkdirSync(path.dirname(dst), { recursive: true }); fs.writeFileSync(dst, out.join('\n'), 'latin1');
  if (last) fs.utimesSync(dst, new Date(last), new Date(last));
  return true;
}

// ---- main: the copy (upTo: the files as they stood at "now", a moment already past: the after fixture, C-034)
export function makeMain({ out, now, home = os.homedir(), repo = ROOT, kind = 'main', upTo = false, watch = ROOT }) {
  freshOut(out); now = Number(now) || Date.now();
  const put = (src, dst) => { if (upTo && src.endsWith('.jsonl')) return copyUpTo(src, dst, now); fs.mkdirSync(path.dirname(dst), { recursive: true }); fs.copyFileSync(src, dst); return true; };
  const store = path.join(home, '.claude', 'projects'), folders = [];
  for (const name of watched(watch)) {                                   // the folders today's server watches: named for its own repository (watch: the checkout whose sessions are copied)
    const src = path.join(store, name); if (!fs.existsSync(src)) continue; folders.push(name);
    for (const f of listFiles(src).sort((a, b) => a.endsWith('.meta.json') - b.endsWith('.meta.json'))) {   // a helper's meta after its transcript
      const r = path.relative(src, f).split(path.sep);
      const keep = (r.length === 1 && f.endsWith('.jsonl')) || (r.length === 3 && r[1] === 'subagents' && /\.(jsonl|meta\.json)$/.test(f));
      if (!keep) continue;
      const dst = path.join(out, 'home', '.claude', 'projects', name, ...r);
      if (upTo && f.endsWith('.meta.json') && !fs.existsSync(dst.replace(/\.meta\.json$/, '.jsonl'))) continue;   // a helper not started yet at "now"
      put(f, dst);
    }
  }
  const copy = (rel) => { const f = path.join(repo, rel); if (!fs.existsSync(f)) return; put(f, path.join(out, 'repo', rel)); };
  const logs = path.join(repo, '.claude', 'logs'); if (fs.existsSync(logs)) for (const f of fs.readdirSync(logs)) if (f.endsWith('.jsonl')) copy(path.join('.claude', 'logs', f));
  copy(path.join('.claude', 'settings.json')); copy(path.join('library', 'INDEX.md'));
  fs.mkdirSync(path.join(out, 'repo', '.claude', 'logs'), { recursive: true });
  const app = upTo ? { profiles: [], records: 0 } : copyAppRecords(home, out);
  return writeManifest(out, { kind, now, folders, appProfiles: app.profiles, appRecords: app.records, note: 'the read step also reads .claude/settings.json under each session\'s own working folder (CHECKS.md 2.5, the known leak)' + (upTo ? '; every JSON-lines file as it stood at "now": later lines left out' : '') });
}

// The desktop app's own records of its sessions (fp-F1a, for the first-page oracle; R-031 as changed): every
// <home>/AppData/Local/Claude-Data/<profile>/claude-code-sessions/**/local_*.json, the profile found by its folder for whoever runs
// this (R-052), never by this PC's name. Copied with their times of last writing, to the same places under <out>/home. They hold
// only their latest state, so an upTo fixture (the after fixture) leaves them out: a record written after "now" would tell the
// oracle what was not known yet (R-090).
export function appRecordDirs(home) {
  const base = path.join(home, 'AppData', 'Local', 'Claude-Data'); let list = [];
  try { list = fs.readdirSync(base, { withFileTypes: true }).filter((e) => e.isDirectory()); } catch { return []; }
  return list.map((e) => ({ profile: e.name, dir: path.join(base, e.name, 'claude-code-sessions') })).filter((x) => fs.existsSync(x.dir));
}
export function copyAppRecords(home, out) {
  const profiles = [], seen = { records: 0 };
  for (const { profile, dir } of appRecordDirs(home)) {
    let n = 0;
    for (const f of listFiles(dir)) {
      if (!/^local_.*.json$/.test(path.basename(f))) continue;
      const dst = path.join(out, 'home', 'AppData', 'Local', 'Claude-Data', profile, 'claude-code-sessions', path.relative(dir, f));
      fs.mkdirSync(path.dirname(dst), { recursive: true }); fs.copyFileSync(f, dst);
      const st = fs.statSync(f); fs.utimesSync(dst, st.atime, st.mtime); n++;
    }
    if (n) { profiles.push(profile); seen.records += n; }
  }
  return { profiles, records: seen.records };
}

// the newest moment written in a fixture's files: transcript timestamps and hook log times
export function lastLine(dir) {
  let last = 0;
  for (const f of listFiles(dir)) if (f.endsWith('.jsonl')) for (const l of fs.readFileSync(f, 'utf8').split('\n')) {
    let o; try { o = JSON.parse(l); } catch { continue; }
    const t = o && (o.timestamp ? Date.parse(o.timestamp) : Number(o.t)); if (Number.isFinite(t) && t > last) last = t;
  }
  return last;
}
export function makeEmpty({ from, out }) {
  const fx = JSON.parse(fs.readFileSync(path.join(from, 'fixture.json'), 'utf8')); freshOut(out);
  for (const sub of ['home', 'repo']) if (fs.existsSync(path.join(from, sub))) fs.cpSync(path.join(from, sub), path.join(out, sub), { recursive: true });
  const last = lastLine(out) || fx.now;
  return writeManifest(out, { kind: 'empty', now: last + 2 * 86400e3, from: path.basename(from), folders: fx.folders || [] });
}

// ---- made up
const ID = { a: 'a1a1a1a1-0000-4000-8000-000000000001', b: 'b2b2b2b2-0000-4000-8000-000000000002', h: 'c3c3c3c3c3c3c3c3' };
function sampleFiles(now, repoDir) {
  const at = (min) => new Date(now - min * 60e3).toISOString(), J = (o) => JSON.stringify(o);
  let k = 0; const mid = () => 'msg_sample_' + (++k), tid = () => 'toolu_sample_' + (++k);
  const usage = { input_tokens: 1200, output_tokens: 300, cache_read_input_tokens: 8000, cache_creation_input_tokens: 500 };
  const say = (sid, min, text, extra = {}) => J({ type: 'assistant', timestamp: at(min), sessionId: sid, cwd: repoDir, uuid: mid(), message: { id: mid(), role: 'assistant', model: 'claude-sonnet-4-5', content: [{ type: 'text', text }], stop_reason: 'end_turn', usage }, ...extra });
  const use = (sid, min, name, input, id = tid()) => [J({ type: 'assistant', timestamp: at(min), sessionId: sid, cwd: repoDir, uuid: mid(), message: { id: mid(), role: 'assistant', model: 'claude-sonnet-4-5', content: [{ type: 'tool_use', id, name, input }], stop_reason: 'tool_use', usage } }), id];
  const result = (sid, min, id, text) => J({ type: 'user', timestamp: at(min), sessionId: sid, cwd: repoDir, uuid: mid(), message: { role: 'user', content: [{ type: 'tool_result', tool_use_id: id, content: text }] } });
  const human = (sid, min, text) => J({ type: 'user', timestamp: at(min), sessionId: sid, cwd: repoDir, uuid: mid(), turnOrigin: 'human', message: { role: 'user', content: text } });
  const A = [J({ type: 'custom-title', customTitle: 'Sample build one', sessionId: ID.a }), human(ID.a, 40, 'Build the sample part.')];
  let [l, i] = use(ID.a, 39, 'Read', { file_path: repoDir + '/library/INDEX.md' }); A.push(l, result(ID.a, 39, i, 'the index'));
  [l, i] = use(ID.a, 30, 'Agent', { subagent_type: 'general-purpose', description: 'build: sample helper', prompt: 'do the sample part' }); A.push(l);
  [l, i] = use(ID.a, 3, 'Edit', { file_path: repoDir + '/library/INDEX.md', old_string: 'a', new_string: 'b' }); A.push(l, result(ID.a, 3, i, 'edited'));
  A.push(say(ID.a, 1, 'Working on the sample part.').replace('"end_turn"', 'null'));
  const H = [J({ type: 'user', timestamp: at(30), sessionId: ID.a, isSidechain: true, agentId: ID.h, uuid: mid(), message: { role: 'user', content: 'do the sample part' } })];
  [l, i] = use(ID.a, 25, 'Read', { file_path: repoDir + '/.claude/settings.json' }); H.push(l.replace('"sessionId"', '"isSidechain":true,"sessionId"'), result(ID.a, 25, i, '{}'));
  H.push(say(ID.a, 20, 'The helper is done.'));
  const B = [J({ type: 'custom-title', customTitle: 'Sample check two', sessionId: ID.b }), human(ID.b, 30, 'Check the sample.')];
  [l, i] = use(ID.b, 29, 'Grep', { pattern: 'sample', path: repoDir }); B.push(l, result(ID.b, 29, i, 'no hits'));
  [l] = use(ID.b, 5, 'AskUserQuestion', { questions: [{ question: 'Shall the sample go on?', options: [{ label: 'Go on' }, { label: 'Hold on' }] }] }); B.push(l);
  const s8 = (x) => x.slice(0, 8), t = (min) => now - min * 60e3;
  const tier = [{ t: t(39), session: s8(ID.a), what: 'tool', decision: 'allow' }, { t: t(30), session: s8(ID.a), what: 'helper', decision: 'deny', why: 'sample refusal' }, { t: t(29), session: s8(ID.b), what: 'tool', decision: 'allow' }, { t: t(3), session: s8(ID.a), what: 'tool', decision: 'allow' }];
  const plan = [{ t: t(38), session: s8(ID.a), ev: 'allow' }, { t: t(28), session: s8(ID.b), decision: 'error', error: 'sample failure: the plan file could not be read' }, { t: t(4), session: s8(ID.b), ev: 'allow' }];
  return { A, B, H, tier, plan };
}
const settingsText = JSON.stringify({ hooks: { PreToolUse: [{ matcher: '*', hooks: [{ type: 'command', command: 'node .claude/hooks/tier-hook.mjs' }, { type: 'command', command: 'node .claude/hooks/plan-gate.mjs' }] }] } }, null, 1);
export function makeSample({ out, now, hostile = false }) {
  freshOut(out); now = Number(now) || Date.UTC(2026, 10, 20, 11, 0, 0);
  const repoDir = path.join(out, 'repo'), proj = path.join(out, 'home', '.claude', 'projects', dash(ROOT)), logs = path.join(repoDir, '.claude', 'logs');
  for (const d of [proj, logs, path.join(repoDir, 'library'), path.join(proj, ID.a, 'subagents')]) fs.mkdirSync(d, { recursive: true });
  const s = sampleFiles(now, repoDir.split(path.sep).join('/')), w = (f, lines, eol = '\n') => fs.writeFileSync(f, lines.join(eol) + eol);
  w(path.join(proj, ID.a + '.jsonl'), s.A); w(path.join(proj, ID.b + '.jsonl'), s.B);
  w(path.join(proj, ID.a, 'subagents', 'agent-' + ID.h + '.jsonl'), s.H);
  fs.writeFileSync(path.join(proj, ID.a, 'subagents', 'agent-' + ID.h + '.meta.json'), JSON.stringify({ description: 'build: sample helper', model: 'sonnet', finished: true }));
  w(path.join(logs, 'tier-hook.jsonl'), s.tier.map((o) => JSON.stringify(o))); w(path.join(logs, 'plan-gate.jsonl'), s.plan.map((o) => JSON.stringify(o)));
  fs.writeFileSync(path.join(repoDir, '.claude', 'settings.json'), settingsText); fs.writeFileSync(path.join(repoDir, 'library', 'INDEX.md'), '# Sample index\n\nA made-up record book for the checks.\n');
  const extra = { kind: hostile ? 'hostile' : 'sample', now, folders: [dash(ROOT)], madeUp: true };
  if (hostile) {
    // FM-11: a byte-order mark, CRLF, an invalid UTF-8 byte, a negative half token count (FM-04), a big integer, deep nesting, duplicate keys, a broken line in the
    // middle and a half-written last line, in a third session's transcript; and a BOM and CRLF in a hook log
    const sid = 'd4d4d4d4-0000-4000-8000-000000000004', at = (min) => new Date(now - min * 60e3).toISOString(), rd = repoDir.split(path.sep).join('/');
    const good = (min, text) => JSON.stringify({ type: 'assistant', timestamp: at(min), sessionId: sid, cwd: rd, message: { id: 'msg_h_' + min, role: 'assistant', model: 'claude-haiku-4-5', content: [{ type: 'text', text }], stop_reason: 'end_turn', usage: { input_tokens: 10, output_tokens: 5 } } });
    let deep = '0'; for (let i = 0; i < 300; i++) deep = '[' + deep + ']';
    const lines = [JSON.stringify({ type: 'custom-title', customTitle: 'Hostile lines', sessionId: sid }), JSON.stringify({ type: 'user', timestamp: at(50), sessionId: sid, cwd: rd, turnOrigin: 'human', message: { role: 'user', content: 'Hostile.' } }),
      good(49, 'negative half, big integer next').replace('"output_tokens":5', '"output_tokens":-2.5'), good(48, 'x').replace('"usage":{', '"usage":{"big":123456789012345678901234567890,'), good(47, 'nested').replace('"usage":{', '"deep":' + deep + ',"usage":{'),
      good(46, 'dup').replace('{"type":"assistant"', '{"type":"user","type":"assistant"'), '{"type":"user","timestamp":"' + at(45) + '","message":{"role":', good(44, 'after the broken line'), good(43, 'BAD_BYTE'), good(42, 'last whole line')];
    const badLineNo = 7, file = path.join(proj, sid + '.jsonl');
    const text = '﻿' + lines.join('\r\n') + '\r\n' + '{"type":"assistant","timestamp":"' + at(41) + '","mess';
    const buf = Buffer.from(text, 'utf8'), mark = buf.indexOf('BAD_BYTE'); buf[mark] = 0xff;           // an invalid UTF-8 byte inside a string
    fs.writeFileSync(file, buf);
    fs.writeFileSync(path.join(logs, 'tier-hook.jsonl'), '﻿' + s.tier.map((o) => JSON.stringify(o)).join('\r\n') + '\r\n{"t":' + (now - 60e3) + ',"sess');
    extra.badLine = { file: path.relative(out, file).split(path.sep).join('/'), line: badLineNo, what: 'a JSON line cut in the middle' };
    extra.cases = ['byte-order mark', 'CRLF', 'invalid UTF-8 byte (line 9)', 'negative half value -2.5 in output_tokens (line 3)', 'big integer (line 4)', 'nesting 300 deep (line 5)', 'duplicate key (line 6)', 'broken line (line 7)', 'half-written last line (line 11)', 'hook log with BOM, CRLF and a half line'];
  }
  return writeManifest(out, extra);
}

// ---- frozen trees in the oracle folder (owner: r58-0054, C-033 and C-034): each a folder of its own under C:/rust-work/oracle,
// its fixture.json holding every file's size and sha256; a check holds the sha256 of that fixture.json (its line) and
// verifyFixture proves the folder still matches it before the check reads it.
export const ORACLE = 'C:/rust-work/oracle';
export function verifyFixture(dir, want) {
  const fj = path.join(dir, 'fixture.json'); if (!fs.existsSync(fj)) return { bad: ['no fixture.json in ' + dir] };
  const raw = fs.readFileSync(fj), rec = JSON.parse(raw), bad = [], listed = new Set();
  if (want && sha(raw) !== want) bad.push('fixture.json is not the one its line names');
  for (const f of rec.files) { listed.add(f.path); let b; try { b = fs.readFileSync(path.join(dir, f.path)); } catch { bad.push(f.path + ' missing'); continue; } if (b.length !== f.size || sha(b) !== f.sha256) bad.push(f.path + ' changed'); }
  for (const f of listFiles(dir)) { const r = path.relative(dir, f).split(path.sep).join('/'); if (r !== 'fixture.json' && !listed.has(r)) bad.push(r + ' added'); }
  return { bad, rec, sha256: sha(raw) };
}

// Today's tool/src/measure/{common,links,rw}.mjs (C-033's reference) name their inputs in two constants, the repository
// (common.mjs REPO, which also locates the parts' data.js) and the session folders (rw.mjs PROJ), and write into tool/data/.
// Run on another tree: the scripts copied as they are into a temporary folder with those two constants pointed at it (each
// must be found exactly once, or the scripts have changed and this refuses), writing into that folder's data/; the repository
// is never written (C-035). Returns { links, rw } as links.json and rw.json would hold them.
const MEASURE_POINTS = { 'common.mjs': [/^export const REPO = '[^']*';$/m, 'export const REPO = '], 'rw.mjs': [/^const PROJ = '[^']*';$/m, 'const PROJ = '] };
const fwd = (p) => path.resolve(p).split(path.sep).join('/');
export function todayMeasure({ repo, proj }) {
  const src = path.join(TOOL, 'src', 'measure'), tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'checks-measure-')), dst = path.join(tmp, 'src', 'measure'), to = { 'common.mjs': repo, 'rw.mjs': proj };
  fs.mkdirSync(dst, { recursive: true }); fs.mkdirSync(path.join(tmp, 'data'));
  try {
    for (const f of fs.readdirSync(src).filter((x) => x.endsWith('.mjs'))) {
      let t = fs.readFileSync(path.join(src, f), 'utf8'); const p = MEASURE_POINTS[f];
      if (p) { const n = (t.match(new RegExp(p[0].source, 'gm')) || []).length; if (n !== 1) throw new Error("today's " + f + ' names its input ' + n + ' times, not once: the measure scripts changed'); t = t.replace(p[0], () => p[1] + "'" + fwd(to[f]) + "';"); }
      fs.writeFileSync(path.join(dst, f), t);
    }
    const out = {};
    for (const k of ['links', 'rw']) {
      const r = spawnSync(process.execPath, [path.join(dst, k + '.mjs')], { cwd: tmp, encoding: 'utf8', timeout: 900e3, maxBuffer: 64 * 1024 * 1024, windowsHide: true });
      if (r.status !== 0) throw new Error("today's " + k + '.mjs failed: ' + String(r.stderr || r.error || '').trim().split('\n').slice(-1)[0]);
      out[k] = JSON.parse(fs.readFileSync(path.join(tmp, 'data', k + '.json'), 'utf8'));
    }
    return out;
  } finally { fs.rmSync(tmp, { recursive: true, force: true }); }
}
// The forms a folder's path takes inside JSON-lines text: forward slashes, JSON-escaped backslashes, Git Bash's /c/...
const pathForms = (p) => { const f = fwd(p); return [f, f.replaceAll('/', '\\\\'), '/' + f[0].toLowerCase() + f.slice(2)]; };
const reEsc = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

// measure: C-033's frozen tree. repo/ holds the files today's measure reads (every part's files, found by today's links.mjs,
// and the parts' data.js); home/.claude/projects/<folder>/ the transcripts (and helpers') of the sessions today's rw.mjs
// measures, with every form of the repository's path pointed at repo/, so a call that touched the repository touches the
// frozen copy on both sides. Both today's scripts and the build's measure command then run on it.
export function makeMeasure({ out, repo = ROOT, home = os.homedir() }) {
  freshOut(out); const proj = path.join(home, '.claude', 'projects'), fRepo = path.join(out, 'repo'), fProj = path.join(out, 'home', '.claude', 'projects');
  const live = todayMeasure({ repo, proj }), files = new Set(Object.values(live.links.files || {}).flat());
  const common = fs.readFileSync(path.join(TOOL, 'src', 'measure', 'common.mjs'), 'utf8'); for (const m of common.matchAll(/join\(REPO, '([^']+)'\)/g)) files.add(m[1]);
  for (const r of files) { const s = path.join(repo, r); if (fs.existsSync(s) && fs.statSync(s).isFile()) { const d = path.join(fRepo, r); fs.mkdirSync(path.dirname(d), { recursive: true }); fs.copyFileSync(s, d); } }
  const from = pathForms(repo).map((x) => new RegExp(reEsc(x), 'gi')), to = pathForms(fRepo), sessions = Object.keys(live.rw);
  const put = (f, d) => { let t = fs.readFileSync(f, 'latin1'); from.forEach((re, i) => { t = t.replace(re, () => to[i]); }); fs.mkdirSync(path.dirname(d), { recursive: true }); fs.writeFileSync(d, t, 'latin1'); };
  for (const folder of fs.readdirSync(proj)) {
    const dir = path.join(proj, folder); let names; try { names = fs.readdirSync(dir); } catch { continue; }
    for (const n of names) {                                    // as rw.mjs finds them: <session...>.jsonl and its <name>/subagents/
      if (!n.endsWith('.jsonl') || !sessions.some((s) => n.startsWith(s))) continue;
      put(path.join(dir, n), path.join(fProj, folder, n));
      for (const f of listFiles(path.join(dir, n.slice(0, -'.jsonl'.length), 'subagents')).filter((x) => x.endsWith('.jsonl'))) put(f, path.join(fProj, folder, path.relative(dir, f)));
    }
  }
  const frozen = todayMeasure({ repo: fRepo, proj: fProj }), count = (x) => JSON.stringify(x).length;
  return writeManifest(out, { kind: 'measure', now: Date.now(), from: { repo: fwd(repo), home: fwd(home) }, sessions: sessions.length, partFiles: files.size,
    same: { links: JSON.stringify(frozen.links) === JSON.stringify(live.links), rw: JSON.stringify(frozen.rw) === JSON.stringify(live.rw) }, sizes: { links: count(frozen.links), rw: count(frozen.rw) } });
}
// after: real files as they stood just after midnight (CHECKS.md 2.5), "now" five minutes past the last local midnight
export const lastMidnight = (t = Date.now()) => { const d = new Date(t); d.setHours(0, 5, 0, 0); if (d.getTime() > t) d.setDate(d.getDate() - 1); return d.getTime(); };
export const makeAfter = ({ out, now, home, repo = ROOT }) => makeMain({ out, now: Number(now) || lastMidnight(), home, repo, watch: repo, kind: 'after', upTo: true });

// ---- the command line
if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const a = process.argv.slice(2), o = {}; for (let i = 0; i < a.length; i++) if (a[i].startsWith('--')) { const k = a[i].slice(2); o[k] = a[i + 1] && !a[i + 1].startsWith('--') ? a[++i] : true; }
  try {
    let rec, out;
    if (o.sample || o.hostile) { out = path.resolve(String(o.sample || o.hostile)); rec = makeSample({ out, now: o.now, hostile: !!o.hostile }); }
    else if (o.measure) { out = path.resolve(String(o.measure)); rec = makeMeasure({ out, repo: o.repo ? path.resolve(String(o.repo)) : undefined }); console.log(JSON.stringify({ same: rec.same, sessions: rec.sessions, partFiles: rec.partFiles })); }
    else if (o.after) { out = path.resolve(String(o.after)); rec = makeAfter({ out, now: o.now, repo: o.repo ? path.resolve(String(o.repo)) : undefined }); }
    else if (o.empty) { if (!o.out) throw new Error('--empty needs --out <dir>'); out = path.resolve(String(o.out)); rec = makeEmpty({ from: path.resolve(String(o.empty)), out }); }
    else {
      const stamp = new Date().toISOString().slice(0, 16).replace(/[:T]/g, '-');
      out = path.resolve(String(o.out || path.join(os.homedir(), 'session-tool-checks', 'fixture-' + stamp)));
      rec = makeMain({ out, now: o.now, home: o.home ? path.resolve(String(o.home)) : undefined, repo: o.repo ? path.resolve(String(o.repo)) : undefined, watch: o.repo ? path.resolve(String(o.repo)) : undefined });   // --repo: also the checkout whose sessions are copied (fp-F1a; as makeAfter does)
      if (!o.home && !o['no-config']) { const cf = path.join(HERE, 'config.json'); let c = {}; try { c = JSON.parse(fs.readFileSync(cf, 'utf8')); } catch { /* none */ } c.fixture = out.split(path.sep).join('/'); fs.writeFileSync(cf, JSON.stringify(c, null, 1) + '\n'); }
    }
    console.log('fixture ' + rec.kind + ' at ' + out + ': ' + rec.files.length + ' files, now ' + new Date(rec.now).toISOString() + (rec.badLine ? ', bad line ' + rec.badLine.file + ':' + rec.badLine.line : '') + '; fixture.json sha256 ' + sha(fs.readFileSync(path.join(out, 'fixture.json'))));
  } catch (e) { console.log('FAIL make-fixture found ' + e.message); process.exit(1); }
}
