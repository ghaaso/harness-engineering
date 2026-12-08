// The first-page oracle (fp-F1a; FIRST-PAGE-ORCH.md (c) F1a; SRS R-031 as changed, R-027, R-091, R-092, R-090). The approved
// picture's own scripts, first-page-poc/measure.mjs and build.mjs, run on a fixture with a fixed "now". Their facts.json (who
// started each session and how that is known, who took over from whom, each status word with its basis and its record) is what
// the Rust reader's starter, take-over and status are judged against: FM-01's rule, expected values come from JavaScript run
// on real files, never from the new code.
//
// The scripts are kept in checks/first-page-js/ byte for byte as first-page-poc holds them (SOURCES below gives each one's
// sha256; the folder first-page-poc is not on the build line). They are copied into a work folder with four constants pointed at
// the fixture, each found exactly once or this refuses (the scripts changed), as make-fixture.mjs's todayMeasure does:
//   measure.mjs PROJ (the checkout's session folder: the fixture's first folder), APP (the app's profile: the fixture's first
//   appProfiles entry), DAY0 (local midnight of the fixed now: "today" is the fixture's day); build.mjs PROJ (the same folder).
// Both run with USERPROFILE and HOME set to the fixture's home, NOW_MS and FIXED_NOW set to the fixture's now (fixed-now.mjs is
// preloaded, so Date.now() holds still too). build.mjs also reads data.json, the tool's own data, for the hooks block and its
// count of today's page: that is today's reader on the same fixture and now (today-reader.mjs, as the data checks run it).
// Nothing is written into the fixture or the repository: only into the work folder named.
//
//   node first-page-oracle.mjs --fixture <dir> --out <dir> [--js <dir>]   run it; <out> gets the scripts as run, data.json,
//                                                                          measured.json, facts.json, page.html and run.json
//   node first-page-oracle.mjs --again <dir>                               the scripts kept in <dir> once more on its fixture,
//                                                                          into <dir>/again: facts.json byte-equal, or exit 1
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL, fileURLToPath } from 'node:url';
import { HERE, ROOT, run, sha } from './lib.mjs';

export const JS = path.join(HERE, 'first-page-js');
export const SOURCES = {                     // sha256 of the scripts as first-page-poc held them on 2026-12-01 (design session 81fb06d2)
  'measure.mjs': '52c43137facc27566c8789aa80f91ba55b79a2fed83c00ab9bc1658d5176fbf8',
  'build.mjs': '4057d0ba76153fdf07c34e7dfd12b67b9dcb6147c3fd7fe555fc90337de76897',
};
const inside = (base, p) => { const r = path.relative(path.resolve(base), path.resolve(p)); return r === '' || (!r.startsWith('..') && !path.isAbsolute(r)); };
const q = (s) => "'" + String(s).replace(/\\/g, '\\\\').replace(/'/g, "\\'") + "'";
const POINTS = {
  'measure.mjs': [
    [/^const PROJ = join\(homedir\(\), '\.claude', 'projects', '[^']*'\);$/m, (v) => `const PROJ = join(homedir(), '.claude', 'projects', ${q(v.folder)});`],
    [/^const APP = join\(homedir\(\), 'AppData', 'Local', 'Claude-Data', '[^']*'\);$/m, (v) => `const APP = join(homedir(), 'AppData', 'Local', 'Claude-Data', ${q(v.profile)});`],
    [/^const DAY0 = Date\.parse\('[^']*'\);[^\n]*$/m, (v) => `const DAY0 = ${v.day0};                                   // first-page-oracle.mjs: local midnight of the fixture's now`],
  ],
  'build.mjs': [[/^const PROJ = join\(homedir\(\), '\.claude', 'projects', '[^']*'\);$/m, (v) => `const PROJ = join(homedir(), '.claude', 'projects', ${q(v.folder)});`]],
};
// R-092 as changed on 2026-12-08 (owner: r58-1012, "Yes, these" to the fourteen pictures): the status words of the approved
// screens, by the rules of docs/program/session-tool-picture-2026-12-08/README.md ("The rules the pictures use"). The scripts
// above stay frozen with their six old words (OLD_STATUS_WORDS), a record that judges nothing new. A session's word on the
// screens is judged against the screens oracle (screens-oracle.mjs, C-115), never mapped from an old word.
export const STATUS_WORDS = ['working', 'asks you', 'stopped, no report', 'reported', 'new report', 'finished', 'not known'];
export const STATUS_RULES = {
  working: 'in a turn',
  'asks you': 'a report or a question card carries a question and no answer follows',
  'stopped, no report': 'the last turn ended with no report after it, a plan step was in progress, nothing it started works',
  reported: 'its last turn ended with a report; the report is quoted, not judged',
  'new report': 'a report written while no message came from him in this project, until he marks it seen or writes in the project',
  finished: 'the app\'s record or its last report says so',
  'not known': 'no rule holds',
};
export const OLD_STATUS_WORDS = ['working', 'waits for you', 'quiet', 'finished', 'abandoned', 'not known'];
export const localMidnight = (t) => { const d = new Date(t); d.setHours(0, 0, 0, 0); return d.getTime(); };

// The scripts, pointed at the fixture. Refuses a script whose sha256 is not its SOURCES line, and a constant not found once.
export function pointScripts(js, v) {
  const out = {};
  for (const [name, pts] of Object.entries(POINTS)) {
    const raw = fs.readFileSync(path.join(js, name)); if (sha(raw) !== SOURCES[name]) throw new Error(name + ' in ' + js + ' is not the approved picture\'s script (sha256 differs from SOURCES)');
    let t = raw.toString('utf8');
    for (const [re, to] of pts) { const n = (t.match(new RegExp(re.source, 'gm')) || []).length; if (n !== 1) throw new Error(name + ' names ' + re.source.slice(7, 12) + ' ' + n + ' times, not once: the script changed'); t = t.replace(re, () => to(v)); }
    out[name] = t;
  }
  return out;
}

function fixtureOf(dir) {
  const rec = JSON.parse(fs.readFileSync(path.join(dir, 'fixture.json'), 'utf8'));
  if (!rec.now) throw new Error('fixture.json in ' + dir + ' has no now');
  return { dir, rec, sha256: sha(fs.readFileSync(path.join(dir, 'fixture.json'))), now: Number(rec.now), home: path.join(dir, 'home'), repo: path.join(dir, 'repo'), logs: path.join(dir, 'repo', '.claude', 'logs') };
}
const envOf = (fx) => ({ USERPROFILE: fx.home, HOME: fx.home, NOW_MS: String(fx.now), FIXED_NOW: String(fx.now), NODE_OPTIONS: '--import=' + pathToFileURL(path.join(HERE, 'fixed-now.mjs')).href });
function step(out, file, fx, args = []) {
  const r = run(process.execPath, [path.join(out, file), ...args], { cwd: out, env: envOf(fx), timeout: 900e3 });
  if (r.code !== 0) throw new Error(file + ' failed (exit ' + r.code + '): ' + (r.err || r.out).trim().split('\n').slice(-3).join(' | '));
  return r;
}

// Runs the oracle. Returns { out, run: run.json's record, facts }.
export function runOracle({ fixture, out, js = JS }) {
  const fx = fixtureOf(path.resolve(fixture)); out = path.resolve(out);
  if (inside(ROOT, out)) throw new Error('the oracle\'s work folder holds what the fixture says about real sessions: it goes outside the repository, not ' + out);
  if (inside(fx.dir, out)) throw new Error('nothing is written into the fixture: ' + out);
  if (fs.existsSync(out) && fs.readdirSync(out).length) throw new Error(out + ' is not empty: an oracle is never written over');
  fs.mkdirSync(out, { recursive: true });
  const folder = (fx.rec.folders || [])[0]; if (!folder) throw new Error('fixture.json names no session folder');
  const profile = (fx.rec.appProfiles || [])[0] || 'no-app-records';          // none: measure.mjs finds no app record, as on a PC without the app
  const v = { folder, profile, day0: localMidnight(fx.now) };
  const scripts = pointScripts(js, v);
  for (const [n, t] of Object.entries(scripts)) fs.writeFileSync(path.join(out, n), t);
  const td = run(process.execPath, [path.join(HERE, 'today-reader.mjs'), '--home', fx.home, '--repo', fx.repo, '--logs', fx.logs, '--now', String(fx.now), '--out', path.join(out, 'data.json')],
    { env: envOf(fx), timeout: 600e3 });
  if (td.code !== 0 || !fs.existsSync(path.join(out, 'data.json'))) throw new Error("today's reader failed on the fixture: " + (td.err || td.out).trim().split('\n').slice(-1)[0]);
  step(out, 'measure.mjs', fx); step(out, 'build.mjs', fx);
  const factsRaw = fs.readFileSync(path.join(out, 'facts.json')), facts = JSON.parse(factsRaw);
  const rec = { kind: 'first-page oracle', made: new Date().toISOString(), fixture: fx.dir.split(path.sep).join('/'), fixtureSha256: fx.sha256, now: fx.now, ...v,
    scripts: Object.fromEntries(Object.keys(scripts).map((n) => [n, { source: SOURCES[n], asRun: sha(Buffer.from(scripts[n])) }])),
    files: ['data.json', 'measured.json', 'facts.json'].map((n) => ({ path: n, sha256: sha(fs.readFileSync(path.join(out, n))) })),
    counts: facts.counts };
  fs.writeFileSync(path.join(out, 'run.json'), JSON.stringify(rec, null, 1));
  return { out, run: rec, facts, factsSha256: sha(factsRaw) };
}

// The kept scripts once more on the same fixture: the oracle holds only if it gives the same facts.
export function again(dir) {
  dir = path.resolve(dir); const rec = JSON.parse(fs.readFileSync(path.join(dir, 'run.json'), 'utf8')), fx = fixtureOf(rec.fixture);
  if (fx.sha256 !== rec.fixtureSha256) return { same: false, why: 'the fixture changed since the oracle ran (fixture.json differs)' };
  const out = path.join(dir, 'again'); fs.rmSync(out, { recursive: true, force: true }); fs.mkdirSync(out);
  for (const n of ['measure.mjs', 'build.mjs', 'data.json']) fs.copyFileSync(path.join(dir, n), path.join(out, n));
  step(out, 'measure.mjs', fx); step(out, 'build.mjs', fx);
  const a = fs.readFileSync(path.join(dir, 'facts.json')), b = fs.readFileSync(path.join(out, 'facts.json'));
  return { same: sha(a) === sha(b), why: sha(a) === sha(b) ? 'facts.json equal' : 'facts.json differs on a second run' };
}

// facts.json by session: short id -> { starter, tookOverFrom, status, today }
export function factsBySession(facts) { return new Map((facts.sessions || []).map((s) => [s.id, s])); }

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const a = process.argv.slice(2), o = {}; for (let i = 0; i < a.length; i++) if (a[i].startsWith('--')) { const k = a[i].slice(2); o[k] = a[i + 1] && !a[i + 1].startsWith('--') ? a[++i] : true; }
  try {
    if (o.again) { const r = again(String(o.again)); console.log((r.same ? 'PASS' : 'FAIL') + ' first-page oracle again: ' + r.why); process.exit(r.same ? 0 : 1); }
    if (!o.fixture || !o.out) throw new Error('usage: --fixture <dir> --out <dir> [--js <dir>], or --again <dir>');
    const r = runOracle({ fixture: String(o.fixture), out: String(o.out), js: o.js ? path.resolve(String(o.js)) : JS });
    console.log('first-page oracle at ' + r.out + ': ' + JSON.stringify(r.run.counts.starter) + ' ' + JSON.stringify(r.run.counts.status) + '; facts.json sha256 ' + r.factsSha256);
  } catch (e) { console.log('FAIL first-page-oracle found ' + (e && e.message ? e.message : e)); process.exit(1); }
}
