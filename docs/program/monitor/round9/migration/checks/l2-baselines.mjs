// Level 2, unit l2-checks-2 (skeleton by A-skel-checks, 2026-11-30): the JavaScript baselines level 2 is judged against,
// taken once on today's tool before level 2's gate (research-tree/build/rust-plan/_page-runs.md, runs B1 and B2).
//
//   element lists   layouts.mjs --sets and --configs frozen to <out>/l2-sets.json: { made, sha256 of tool/src/draw.js and of
//                   round8/clickable/shared/data.js, configs, sets }. FM-01.picture reads them from there (l2-checks-3 wires
//                   it), so a later change of today's tool (not committed, F-08) cannot move the floor. Its line goes into
//                   checks/oracle.sha256, which FM-01.oracle checks every level.
//   frames          today's frames on a quiet machine: C-004 (the fix group of shoot.mjs), C-006 and C-011 with --target
//                   today, three runs, each value and the CPU load at the time, to <out>/l2-frames-today.json. A record beside
//                   the floors of CHECKS.md (today slowest 16.8 ms, none over 34 ms: FM-15, R-040); the floors themselves
//                   still run today's tool in the same run as the build (CHECKS.md 2.6).
//   layout time     not here: l2-sets.mjs --time --out <out>/l2-layout-time.json (it owns the 88 inputs).
//
// Never replaces a file in <out> (the oracle is a record; replacing it needs the owner, like baseline.json, r57-0083).
// Command line: node l2-baselines.mjs --sets|--frames [--out <dir>, default C:/rust-work/oracle] [--runs <n>, default 3]
// Each run of --frames is its own child process (--frames-once, internal): behaviour.mjs keeps one fix group run per target
// and process, so three runs in one process would be one run read three times.
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { pathToFileURL } from 'node:url';
import { HERE, MON, TOOL, readJson } from './lib.mjs';
import { ORACLE_DIR as FP_ORACLE } from './first-page-data.mjs';

export const ORACLE = 'C:/rust-work/oracle';
const LIST = path.join(HERE, 'oracle.sha256');
const FRAME_IDS = ['C-004', 'C-006', 'C-011'];
// the files of today's tool the frames come from (the list of run.mjs's baseline, under monitor/), pinned in the frames record
const TODAY_FILES = ['round9/tool/index.html', 'round9/tool/server.mjs', 'round9/tool/live/convert.mjs', 'round9/tool/live/asks.mjs', 'round9/tool/src/app.js', 'round9/tool/src/draw.js', 'build/snapshot.mjs'];
const hashFile = (f) => crypto.createHash('sha256').update(fs.readFileSync(f)).digest('hex');

/** Writes record to <out>/<name> unless that file exists; returns { file, sha256 } of what was written. */
export function freeze(out, name, record) {
  fs.mkdirSync(out, { recursive: true });
  const file = path.join(out, name), text = JSON.stringify(record, null, 1) + '\n';
  try { fs.writeFileSync(file, text, { flag: 'wx' }); }   // exclusive create: an existing record is never replaced
  catch (e) { if (e.code === 'EEXIST') throw new Error(file + ' exists: the oracle is a record, replacing it needs the owner'); throw e; }
  return { file, sha256: hashFile(file) };
}

/** The line FM-01.oracle reads for one file: "<sha256>  <name>". */
export function oracleLine(file) {
  return hashFile(file) + '  ' + path.basename(file);
}

/** Adds the line of file to checks/oracle.sha256 (or to the given list file); an existing line for the same name is refused. */
export function addOracleLine(file, listFile = LIST) {
  const name = path.basename(file), old = fs.existsSync(listFile) ? fs.readFileSync(listFile, 'utf8') : '';
  // the names as FM-01.oracle parses them (fm.mjs): split(/\s+\*?/), the second field
  if (old.split('\n').filter(Boolean).some((l) => l.split(/\s+\*?/)[1] === name)) return false;
  fs.writeFileSync(listFile, old + (old && !old.endsWith('\n') ? '\n' : '') + oracleLine(file) + '\n');
  return true;
}

function layoutsJson(flag) {
  const r = spawnSync(process.execPath, [path.join(HERE, 'layouts.mjs'), flag], { encoding: 'utf8', timeout: 140e3, maxBuffer: 256 * 1024 * 1024, windowsHide: true });
  if (r.status !== 0) throw new Error('layouts.mjs ' + flag + ' exited ' + r.status + ': ' + String(r.stderr || r.stdout).trim().split('\n').slice(-1)[0]);
  const line = String(r.stdout).split('\n').find((l) => l.startsWith('[') || l.startsWith('{'));
  if (!line) throw new Error('layouts.mjs ' + flag + ' printed no JSON');
  return JSON.parse(line);
}

/** The element lists record: { made, sha256: { draw, data, facts, firstPageData }, configs, sets } from layouts.mjs. fp-B2 (owner:
 *  fp1-0011): the view-0 sets come from the first-page oracle, so its facts.json and data.json are pinned beside draw.js and
 *  data.js. */
export function setsRecord() {
  const draw = path.join(TOOL, 'src', 'draw.js'), data = path.resolve(TOOL, '..', '..', 'round8', 'clickable', 'shared', 'data.js');
  const facts = path.join(FP_ORACLE, 'facts.json'), fpData = path.join(FP_ORACLE, 'data.json');
  const pin = () => ({ draw: hashFile(draw), data: hashFile(data), facts: hashFile(facts), firstPageData: hashFile(fpData) });
  const before = pin();
  const configs = layoutsJson('--configs').configs, sets = layoutsJson('--sets');
  const after = pin();
  if (Object.keys(after).some((k) => before[k] !== after[k])) throw new Error('draw.js, data.js or the first-page oracle changed while the element lists were taken');
  if (sets.length !== configs.length) throw new Error(sets.length + ' element lists for ' + configs.length + ' configurations');
  return { made: new Date().toISOString(), sha256: after, configs, sets };
}

/** One run of the three frame checks on today's tool in this process: [{ id, value, pass, cpu, ms }]. */
async function framesOnce() {
  const { fixCheck } = await import('./behaviour.mjs'), { PAGE, cpuLoad } = await import('./page.mjs');
  const ctx = { opts: {}, target: 'today', level: 2 };
  const fx = process.env.CHECKS_FIXTURE || readJson(path.join(HERE, 'config.json'), {}).fixture;
  if (fx && fs.existsSync(fx)) ctx.fixtureDir = fx;
  const out = [];
  for (const id of FRAME_IDS) {
    const t0 = Date.now(); let r;
    try { r = id === 'C-004' ? await fixCheck(ctx, id) : await PAGE[id](ctx); } catch (e) { r = { value: 'did not run (' + (e && e.message ? e.message : e) + ')', pass: false }; }
    out.push({ id, value: String(r.value), pass: !!r.pass, cpu: cpuLoad(), ms: Date.now() - t0 });
  }
  return out;
}

/** Today's frames: runs times C-004, C-006 and C-011 with --target today; [{ id, value, pass, cpu }] per run. */
export async function framesToday(runs = 3) {
  const all = [];
  for (let i = 1; i <= runs; i++) {
    const r = spawnSync(process.execPath, [path.join(HERE, 'l2-baselines.mjs'), '--frames-once'], { encoding: 'utf8', timeout: 1900e3, maxBuffer: 64 * 1024 * 1024, windowsHide: true });
    const line = String(r.stdout || '').split('\n').reverse().find((l) => l.startsWith('['));
    if (!line) { for (const id of FRAME_IDS) all.push({ run: i, id, value: 'did not run (the run printed no result; exit ' + r.status + ')', pass: false, cpu: null }); continue; }
    for (const x of JSON.parse(line)) all.push({ run: i, ...x });
  }
  return all;
}

async function main(argv) {
  const at = (k) => { const i = argv.indexOf(k); return i >= 0 && argv[i + 1] && !argv[i + 1].startsWith('--') ? argv[i + 1] : null; };
  const out = at('--out') || ORACLE;
  if (argv.includes('--frames-once')) { console.log(JSON.stringify(await framesOnce())); return 0; }
  let name, record;
  if (argv.includes('--sets')) { name = 'l2-sets.json'; record = setsRecord(); }
  else if (argv.includes('--frames')) {
    const runs = Number(at('--runs') || 3);
    if (!(Number.isInteger(runs) && runs >= 1)) { console.log('l2-baselines.mjs: --runs takes a whole number of at least 1'); return 2; }
    const files = {}; for (const f of TODAY_FILES) { const p = path.join(MON, f); files[f] = fs.existsSync(p) ? hashFile(p) : null; }
    const frames = await framesToday(runs);
    name = 'l2-frames-today.json'; record = { made: new Date().toISOString(), files, runs, frames };
    const bad = frames.filter((f) => !f.pass);
    if (bad.length) { console.log('FAIL l2-baselines --frames floor every run of today\'s tool holds found ' + bad.map((f) => 'run ' + f.run + ' ' + f.id + ': ' + f.value.replace(/\s+/g, ' ').slice(0, 160)).join(' | ') + ' (nothing frozen: run it again in a quiet slot)'); return 1; }
  } else { console.log('l2-baselines.mjs: --sets or --frames [--out <dir>] [--runs <n>]'); return 2; }
  let r;
  try { r = freeze(out, name, record); } catch (e) { console.log('FAIL l2-baselines floor a new record found ' + e.message); return 1; }
  const listed = path.resolve(out) === path.resolve(ORACLE) ? addOracleLine(r.file) : null;
  console.log('frozen ' + r.file + ' sha256 ' + r.sha256 + (listed === null ? ' (not the oracle folder: no line added)' : listed ? '; its line added to checks/oracle.sha256' : '; checks/oracle.sha256 already names it: no line added'));
  return listed === false ? 1 : 0;
}

if (import.meta.url === pathToFileURL(process.argv[1] || '').href) process.exit(await main(process.argv.slice(2)));
