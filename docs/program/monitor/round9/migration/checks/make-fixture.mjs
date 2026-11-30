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
// The folder is laid out so today's server runs on it unchanged: home/.claude/projects/<folders> (USERPROFILE=home),
// repo/.claude/logs (HOOK_LOGS), repo/.claude/settings.json, repo/library/INDEX.md; fixture.json holds now, the folders and
// every file with its size and sha256.
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { HERE, ROOT, sha } from './lib.mjs';

const dash = (p) => p.replace(/[:\\/]/g, '-');                       // as tool/server.mjs names a project folder
export const watched = (repo) => [dash(repo), dash(path.join(repo, 'library')), 'C--research-runs-2026-11-harness-leads'];
const inside = (base, p) => { const r = path.relative(path.resolve(base), path.resolve(p)); return r === '' || (!r.startsWith('..') && !path.isAbsolute(r)); };

function listFiles(dir) { const o = []; const go = (p) => { for (const e of fs.readdirSync(p, { withFileTypes: true })) { const f = path.join(p, e.name); if (e.isDirectory()) go(f); else o.push(f); } }; if (fs.existsSync(dir)) go(dir); return o; }
function writeManifest(out, extra) {
  const files = listFiles(out).filter((f) => path.basename(f) !== 'fixture.json').map((f) => { const b = fs.readFileSync(f); return { path: path.relative(out, f).split(path.sep).join('/'), size: b.length, sha256: sha(b) }; });
  const rec = { made: new Date().toISOString(), ...extra, files };
  fs.writeFileSync(path.join(out, 'fixture.json'), JSON.stringify(rec, null, 1)); return rec;
}
function freshOut(out) {
  if (inside(ROOT, out)) throw new Error('the fixture holds whole transcripts: it goes outside the repository, not ' + out);
  if (fs.existsSync(out) && fs.readdirSync(out).length) throw new Error(out + ' is not empty: a fixture is never written over');
  fs.mkdirSync(out, { recursive: true });
}

// ---- main: the copy
export function makeMain({ out, now, home = os.homedir(), repo = ROOT }) {
  freshOut(out); now = Number(now) || Date.now();
  const store = path.join(home, '.claude', 'projects'), folders = [];
  for (const name of watched(ROOT)) {                                    // the folders today's server watches: named for its own repository
    const src = path.join(store, name); if (!fs.existsSync(src)) continue; folders.push(name);
    for (const f of listFiles(src)) {
      const r = path.relative(src, f).split(path.sep);
      const keep = (r.length === 1 && f.endsWith('.jsonl')) || (r.length === 3 && r[1] === 'subagents' && /\.(jsonl|meta\.json)$/.test(f));
      if (!keep) continue;
      const dst = path.join(out, 'home', '.claude', 'projects', name, ...r); fs.mkdirSync(path.dirname(dst), { recursive: true }); fs.copyFileSync(f, dst);
    }
  }
  const copy = (rel) => { const f = path.join(repo, rel); if (!fs.existsSync(f)) return; const dst = path.join(out, 'repo', rel); fs.mkdirSync(path.dirname(dst), { recursive: true }); fs.copyFileSync(f, dst); };
  const logs = path.join(repo, '.claude', 'logs'); if (fs.existsSync(logs)) for (const f of fs.readdirSync(logs)) if (f.endsWith('.jsonl')) copy(path.join('.claude', 'logs', f));
  copy(path.join('.claude', 'settings.json')); copy(path.join('library', 'INDEX.md'));
  fs.mkdirSync(path.join(out, 'repo', '.claude', 'logs'), { recursive: true });
  return writeManifest(out, { kind: 'main', now, folders, note: 'the read step also reads .claude/settings.json under each session\'s own working folder (CHECKS.md 2.5, the known leak)' });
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

// ---- the command line
if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const a = process.argv.slice(2), o = {}; for (let i = 0; i < a.length; i++) if (a[i].startsWith('--')) { const k = a[i].slice(2); o[k] = a[i + 1] && !a[i + 1].startsWith('--') ? a[++i] : true; }
  try {
    let rec, out;
    if (o.sample || o.hostile) { out = path.resolve(String(o.sample || o.hostile)); rec = makeSample({ out, now: o.now, hostile: !!o.hostile }); }
    else if (o.empty) { if (!o.out) throw new Error('--empty needs --out <dir>'); out = path.resolve(String(o.out)); rec = makeEmpty({ from: path.resolve(String(o.empty)), out }); }
    else {
      const stamp = new Date().toISOString().slice(0, 16).replace(/[:T]/g, '-');
      out = path.resolve(String(o.out || path.join(os.homedir(), 'session-tool-checks', 'fixture-' + stamp)));
      rec = makeMain({ out, now: o.now, home: o.home ? path.resolve(String(o.home)) : undefined, repo: o.repo ? path.resolve(String(o.repo)) : undefined });
      if (!o.home && !o['no-config']) { const cf = path.join(HERE, 'config.json'); let c = {}; try { c = JSON.parse(fs.readFileSync(cf, 'utf8')); } catch { /* none */ } c.fixture = out.split(path.sep).join('/'); fs.writeFileSync(cf, JSON.stringify(c, null, 1) + '\n'); }
    }
    console.log('fixture ' + rec.kind + ' at ' + out + ': ' + rec.files.length + ' files, now ' + new Date(rec.now).toISOString() + (rec.badLine ? ', bad line ' + rec.badLine.file + ':' + rec.badLine.line : ''));
  } catch (e) { console.log('FAIL make-fixture found ' + e.message); process.exit(1); }
}
