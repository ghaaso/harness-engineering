// C-030, C-031, C-033 and FM-01.data: does the Rust reader yield every fact today's reader yields? (more is allowed)
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { HERE, run, cannot, readJson, targets } from './lib.mjs';
import { ORACLE, verifyFixture, todayMeasure } from './make-fixture.mjs';

const SKIP = new Set(['generated', 'madeMs', 'week']);                  // not compared: the time the data was made; nothing reads week
const near = (x, y) => (typeof x === 'number' && typeof y === 'number' ? Math.abs(x - y) < 1e-9 : x === y);
const evKey = (e) => JSON.stringify([e.session, e.part, e.result, e.kind == null ? null : e.kind, e.n == null ? null : e.n, e.ms]);

// Every fact of a (today) must be in b (the build) with the same value. Returns the list of what is missing or different.
export function contains(a, b, where = '', out = []) {
  if (out.length > 200) return out;
  if (Array.isArray(a)) {
    if (!Array.isArray(b)) { out.push(where + ': not a list'); return out; }
    if (a.length && a.every((x) => x && typeof x === 'object' && !Array.isArray(x) && x.id !== undefined)) {
      const m = new Map(b.filter((x) => x && x.id !== undefined).map((x) => [x.id, x]));
      for (const x of a) { const y = m.get(x.id); if (!y) out.push(where + '[' + x.id + ']: missing'); else contains(x, y, where + '[' + x.id + ']', out); }
    } else if (a.every((x) => typeof x === 'string')) { const s = new Set(b); for (const x of a) if (!s.has(x)) out.push(where + ': missing ' + x); }
    else { if (b.length < a.length) out.push(where + ': ' + b.length + ' entries, today ' + a.length); for (let i = 0; i < a.length && i < b.length; i++) contains(a[i], b[i], where + '[' + i + ']', out); }
  } else if (a && typeof a === 'object') {
    if (!b || typeof b !== 'object') { out.push(where + ': missing'); return out; }
    for (const k of Object.keys(a)) { if (SKIP.has(k) && where === '') continue; if (!(k in b)) { if (a[k] !== null && a[k] !== undefined) out.push(where + '.' + k + ': missing'); } else contains(a[k], b[k], where + '.' + k, out); }
  } else if (!near(a, b)) out.push(where + ': ' + JSON.stringify(b) + ' not ' + JSON.stringify(a));
  return out;
}
// fp-K9 (PLAN.md 9.6; owner: fp1-0011, "Yes, all 16"; SRS R-031 as changed): R-031's one exception. Today's session `parent`
// is guessed from the title where no launch record names one and is empty when the parent is not on show; it is replaced by
// the starter with how it is known, which C-090 (truth.mjs) and FM-01.picture's view-0 sets (first-page-data.mjs) judge
// against the first-page oracle, not this comparison. A today's fact named here is left out only where the build's session carries its replacement with a "how"
// (recorded, worked out or not known): a session with neither still misses the fact. Every other fact is compared as before.
export const REPLACED = { parent: 'starter' };
const replacedBy = (y, k) => { const r = y && y[REPLACED[k]]; return Boolean(r && typeof r === 'object' && typeof r.how === 'string' && r.how); };
// Compares two tool data objects. Returns { missing: [...], waits: [...], extras: n }.
export function compareData(today, build) {
  const missing = [];
  const t = { ...today }, b = { ...build };
  for (const k of ['events', 'waiting', 'sessions']) delete t[k];
  contains(t, b, '', missing);
  const bs = new Map((build.sessions || []).map((s) => [s.id, s]));
  for (const s of today.sessions || []) {
    const y = bs.get(s.id); if (!y) { missing.push('session ' + s.id + ': missing'); continue; }
    const { tokens, helpers, ...rest } = s;
    for (const k of Object.keys(REPLACED)) if (k in rest && !(k in y) && replacedBy(y, k)) delete rest[k];
    contains(rest, y, 'session ' + s.id, missing);
    const yt = y.tokens || []; (tokens || []).forEach((p, i) => { if (!yt[i] || yt[i][0] !== p[0] || Math.abs(yt[i][1] - p[1]) > 1) missing.push('session ' + s.id + ' tokens[' + i + ']'); });
    contains(helpers || [], y.helpers || [], 'session ' + s.id + ' helpers', missing);
  }
  const have = new Map(); for (const e of build.events || []) have.set(evKey(e), (have.get(evKey(e)) || 0) + 1);
  for (const e of today.events || []) { const k = evKey(e), n = have.get(k) || 0; if (!n) missing.push('event ' + k); else have.set(k, n - 1); }
  const extras = [...have.values()].reduce((x, y) => x + y, 0);
  return { missing, waits: waitDiff(today, build), extras };
}
// C-031: the same set of waits, the same question and dummy flag; an extra one fails and a missing one fails.
export function waitDiff(today, build) {
  const key = (w) => JSON.stringify([w.session, w.from, w.to, w.question, !!w.dummy]);
  const count = (l) => l.map(key).reduce((m, k) => m.set(k, (m.get(k) || 0) + 1), new Map());
  const ca = count(today.waiting || []), cb = count(build.waiting || []), out = [];
  for (const [k, n] of ca) if ((cb.get(k) || 0) < n) out.push('missing wait ' + k);
  for (const [k, n] of cb) if ((ca.get(k) || 0) < n) out.push('extra wait ' + k);
  return out;
}

// A fixture is a folder laid out as CHECKS.md 2.5 says: home/.claude/projects, repo/.claude/logs, and fixture.json holding "now".
export function fixtureOf(ctx) {
  const cfg = readJson(path.join(HERE, 'config.json'), {});
  const dir = ctx.opts.fixture || process.env.CHECKS_FIXTURE || cfg.fixture;
  if (!dir) cannot('no fixture: run make-fixture.mjs, or give --fixture <dir> (CHECKS.md section 2.5)');
  if (!fs.existsSync(path.join(dir, 'fixture.json'))) cannot('no fixture.json in ' + dir);
  const f = readJson(path.join(dir, 'fixture.json'));
  return { dir, now: f.now, home: path.join(dir, 'home'), repo: path.join(dir, 'repo'), logs: path.join(dir, 'repo', '.claude', 'logs') };
}
export function readerCmd(ctx) {
  const rc = ctx.opts.reader || (targets().build || {}).readerCmd;
  if (!rc) cannot('not built: no Rust reader command (targets.json build.readerCmd or --reader "<command>"; it prints the data as JSON on stdout; {now} {home} {repo} {logs} are filled in)');
  return rc;
}
// fp-K9: one read per fixture and reader command. The key was one constant, so FM-11.hostile, run after C-030 in the same
// process, was given the main fixture's reads and never compared the hostile fixture (its "29 facts missing" were C-030's).
const cache = new Map();
export function bothReads(ctx) {
  const fx = fixtureOf(ctx), cmd = readerCmd(ctx), key = path.resolve(fx.dir) + '|' + cmd;
  if (cache.has(key)) return cache.get(key);
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'checks-data-'));
  const outToday = path.join(tmp, 'today.json');
  const preload = pathToFileURL(path.join(HERE, 'fixed-now.mjs')).href;
  const r1 = run(process.execPath, [path.join(HERE, 'today-reader.mjs'), '--home', fx.home, '--repo', fx.repo, '--logs', fx.logs, '--now', String(fx.now), '--out', outToday],
    { env: { NODE_OPTIONS: '--import=' + preload, FIXED_NOW: String(fx.now) }, timeout: 140e3 });
  if (r1.code !== 0 || !fs.existsSync(outToday)) cannot("today's reader failed: " + (r1.err || r1.out).trim().split('\n').slice(-1)[0]);
  const full = cmd.replaceAll('{now}', String(fx.now)).replaceAll('{home}', fx.home).replaceAll('{repo}', fx.repo).replaceAll('{logs}', fx.logs);
  const r2 = run(full, [], { shell: true, timeout: 600e3, env: { USERPROFILE: fx.home } });
  if (r2.missing || r2.code !== 0) cannot('the Rust reader did not run: exit ' + r2.code + ' ' + (r2.err || '').trim().split('\n').slice(-1)[0]);
  let b; try { b = JSON.parse(r2.out); } catch { cannot('the Rust reader printed no JSON'); }
  const res = { today: JSON.parse(fs.readFileSync(outToday, 'utf8')), build: b };
  cache.set(key, res); return res;
}
export function dataCheck(ctx) {
  const { today, build } = bothReads(ctx), c = compareData(today, build);
  return { value: c.missing.length + ' facts missing or different' + (c.missing.length ? ' (' + c.missing.slice(0, 3).join('; ') + ')' : '') + ', ' + c.extras + ' extra events listed', pass: c.missing.length === 0 };
}
export function waitCheck(ctx) {
  const { today, build } = bothReads(ctx), d = waitDiff(today, build);
  return { value: d.length + ' differences in who waits' + (d.length ? ' (' + d[0] + ')' : ''), pass: d.length === 0 };
}
// C-033: every link pair and every (session, part, read or write) of today's measured files is in the build's.
// owner: r58-0054: both sides measure one frozen tree in the oracle, one after the other (CHECKS.md C-033): today's links.mjs
// and rw.mjs (make-fixture.mjs todayMeasure) and the build's measure command with {repo} and {home} filled in. The stored
// tool/data/ files were measured on a working tree and transcripts that have changed since, so they are not the reference.
// The tree (make-fixture.mjs --measure) is proved to match its line, the sha256 of its fixture.json, before it is read.
export const MEASURE_TREE = { dir: ORACLE + '/measure-20261201', sha256: 'fd70066d8e5e8fccdd97b684e2319afd8a7848b77ffa1d0f4fa4e233b1d3ff6b' };
export function linksCheck() {
  const rc = (targets().build || {}).measureCmd; if (!rc) cannot('not built: no Rust measure command (targets.json build.measureCmd; prints {links, rw} as JSON)');
  if (!rc.includes('{repo}') || !rc.includes('{home}')) cannot('targets.json build.measureCmd names no {repo} and {home}: C-033 measures the frozen tree ' + MEASURE_TREE.dir + ', not the live one');
  if (!fs.existsSync(MEASURE_TREE.dir)) cannot('no frozen tree at ' + MEASURE_TREE.dir + ' (make-fixture.mjs --measure <dir>)');
  const v = verifyFixture(MEASURE_TREE.dir, MEASURE_TREE.sha256); if (v.bad.length) return { value: 'the frozen tree does not match its line: ' + v.bad.slice(0, 3).join(', '), pass: false };
  const repo = path.join(MEASURE_TREE.dir, 'repo').split(path.sep).join('/'), home = path.join(MEASURE_TREE.dir, 'home').split(path.sep).join('/');
  let a; try { a = todayMeasure({ repo, proj: home + '/.claude/projects' }); } catch (e) { cannot(e.message); }
  const r = run(rc.replaceAll('{repo}', repo).replaceAll('{home}', home), [], { shell: true, timeout: 600e3 }); if (r.missing || r.code !== 0) cannot('the Rust measure command did not run: exit ' + r.code);
  let b; try { b = JSON.parse(r.out); } catch { cannot('the Rust measure command printed no JSON'); }
  const miss = []; contains(a.links, b.links || {}, 'links', miss); contains(a.rw, b.rw || {}, 'rw', miss);
  return { value: miss.length + " of today's link or read/write facts missing" + (miss.length ? ' (' + miss.slice(0, 3).join('; ') + ')' : '') + ', on the frozen tree ' + path.basename(MEASURE_TREE.dir), pass: miss.length === 0 };
}
