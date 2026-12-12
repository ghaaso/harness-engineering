// The recount's driver: joins the four programs (index2, facts-ts / facts-py, rules, measures).
//   stateOf(repoDir, commit, lang)      one state of the project: sources of the commit in a work directory of its own
//   (this comment is from the original; paths in it are of the machine it ran on)
//   recordForChange({ repo, name, sha, lang })   the places as analyse.mjs prepares them, the state of the commit before
//                                       and of the commit itself, recordOf. Returns { record, timing, stats }.
//   command line: node scripts/v2/run.mjs <name> <repoDir> [limit] [--states]
//   (this comment is from the original; paths in it are of the machine it ran on)
//   (this comment is from the original; paths in it are of the machine it ran on)
// No model writes or judges code here. Nothing printed by it is a result.
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import os from 'node:os';
import crypto from 'node:crypto';
import { spawn, spawnSync } from 'node:child_process';
import { git, parseLog, computeChange } from '../lib/git.mjs';
import { fileClass } from '../lib/places.mjs';
import { indexDir } from './index2.mjs';
import { factsOf as factsTs } from './facts-ts.mjs';
import { factsOf as factsPy } from './facts-py.mjs';
import { buildState, recordOf } from './rules.mjs';
import { measure } from './measures.mjs';

export const WT = path.resolve(process.env.COUNT_WORK || path.join(os.tmpdir(), 'count-work'));
const SB = os.tmpdir();
export const MAX_TEXT = 600000; // as lib/git.mjs: a larger file is not parsed
const FMT = '%x01COMMIT%x00%H%x00%P%x00%cI%x00%s';
let counter = 0;

export function freeGB(p = SB) { const s = fs.statfsSync(p); return Number(s.bavail) * Number(s.bsize) / 1e9; }
const rmDir = d => { try { fs.rmSync(d, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 }); } catch (e) { /* left for the final clean */ } };
export const cleanWork = () => rmDir(WT);

// the sources of a commit in a fresh directory under runs2/_wt/; git archive leaves the repository as it is
function extract(repo, commit, tag) {
  const dest = path.join(WT, `${tag}-${process.pid}-${++counter}`);
  rmDir(dest); fs.mkdirSync(dest, { recursive: true });
  const tarFile = dest + '.tar';
  const a = spawnSync('git', ['-c', 'core.longpaths=true', '-C', repo, 'archive', '--format=tar', '-o', tarFile, commit], { encoding: 'utf8' });
  if (a.status !== 0) throw new Error('git archive failed: ' + String(a.stderr).slice(0, 300));
  const t = spawnSync('tar', ['-xf', path.basename(tarFile), '-C', path.basename(dest)], { cwd: WT, encoding: 'utf8' }); // relative names: GNU tar reads 'C:' as a host
  try { fs.unlinkSync(tarFile); } catch { /* none */ }
  if (t.status !== 0 && !fs.readdirSync(dest).length) throw new Error('tar failed: ' + String(t.stderr).slice(0, 300));
  return dest;
}
const lsTree = (repo, commit) => git(repo, ['ls-tree', '-r', '--name-only', '-z', commit]).split('\0').filter(Boolean);

const sigOf = (text, occs, syms) => {
  const h = crypto.createHash('sha1'); h.update(text); h.update('\0');
  if (occs) h.update(JSON.stringify(occs.map(o => [o[0], o[1], o[2], o[3], syms[o[4]], o[5]])));
  return h.digest('hex');
};

// ADAPTER 1 (facts and rules do not fit): the facts programs mark a declaration by its syntax (a name bound by an import
// inside a function, a property name in an object literal) as a 'def' use, with the indexer's symbol; rules.buildState
// takes every 'def' use with a symbol as the place that defines the symbol. Where the symbol is external (the indexer
// reports no Definition occurrence of it anywhere in the project) that makes a false project definition (a stdlib
// function 'defined' in the body that imports it). Such a use is given the role 'other' here, in a copy: the use stays,
// the facts are not changed, the shared facts of an unchanged file are not touched.
function defSymbols(index) {
  const s = new Set();
  for (const occs of Object.values(index.files)) for (const o of occs) if (o[5] & 1) s.add(index.syms[o[4]]);
  return s;
}
export function adaptFacts(factsByPath, index) {
  const defSyms = defSymbols(index); const out = {}; let demoted = 0;
  for (const [f, F] of Object.entries(factsByPath)) {
    let n = 0;
    for (const u of F.uses) if (u.role === 'def' && u.sym && !defSyms.has(u.sym)) n++;
    if (!n) { out[f] = F; continue; }
    demoted += n;
    out[f] = { ...F, uses: F.uses.map(u => (u.role === 'def' && u.sym && !defSyms.has(u.sym)) ? { ...u, role: 'other', demotedFrom: 'def' } : u) };
  }
  return { facts: out, demoted };
}

// opts: prior (a result of stateOf: its facts are reused for a file whose text and uses are the same), saveTo (the
// index kept compressed), keepIndex (return the indexer's uses), keepDir (leave the work directory)
export function stateOf(repoDir, commit, lang, opts = {}) {
  const T = {}; const tick = () => Date.now();
  const stats = { files: 0, filesNoIndex: 0, factsFailed: [], skippedBig: 0, reused: 0, indexFailed: false, indexError: null };
  let t = tick();
  const dir = extract(repoDir, commit, path.basename(repoDir));
  const names = lsTree(repoDir, commit).filter(f => { const c = fileClass(f); return c === 'ts' || c === 'py'; });
  T.checkoutMs = tick() - t;
  const index = indexDir(dir, lang);
  T.indexMs = index.indexMs; T.readMs = index.readMs;
  if (index.failed) { stats.indexFailed = true; stats.indexError = index.error; }
  if (opts.saveTo) {
    t = tick();
    fs.mkdirSync(path.dirname(opts.saveTo), { recursive: true });
    const buf = zlib.gzipSync(JSON.stringify({ commit, files: index.files, syms: index.syms, defNames: index.defNames, indexMs: index.indexMs }), { level: 6 });
    fs.writeFileSync(opts.saveTo, buf); T.saveMs = tick() - t; stats.savedBytes = buf.length;
  }
  t = tick();
  const factsByPath = {}, sigs = {}, texts = {};
  const prior = opts.prior;
  for (const f of names) {
    const fp = path.join(dir, f);
    let text;
    try { text = fs.readFileSync(fp, 'utf8'); } catch (e) { stats.factsFailed.push({ file: f, error: 'unreadable: ' + e.message }); continue; }
    if (text.length > MAX_TEXT) { stats.skippedBig++; continue; }
    stats.files++;
    const occs = index.files[f] || null;
    if (!occs) stats.filesNoIndex++;
    const sig = sigOf(text, occs, index.syms);
    sigs[f] = sig; texts[f] = text;
    if (prior && prior.sigs[f] === sig && prior.factsByPath[f]) { factsByPath[f] = prior.factsByPath[f]; stats.reused++; continue; }
    try { factsByPath[f] = { ...(fileClass(f) === 'py' ? factsPy : factsTs)(f, text, occs, index.syms), text }; }
    catch (e) { stats.factsFailed.push({ file: f, error: String(e && e.message || e).slice(0, 200) }); }
  }
  T.factsMs = tick() - t;
  t = tick();
  const ad = opts.adapt === false ? { facts: factsByPath, demoted: 0 } : adaptFacts(factsByPath, index);
  stats.demoted = ad.demoted;
  const state = buildState(ad.facts);
  T.buildMs = tick() - t;
  if (!opts.keepDir) rmDir(dir);
  return { state, factsByPath, sigs, texts, index: opts.keepIndex ? index : { syms: index.syms, nDocs: index.nDocs }, timing: T, stats, dir: opts.keepDir ? dir : null };
}

const emptyState = () => ({ state: buildState({}), factsByPath: {}, sigs: {}, texts: {}, index: { syms: [], nDocs: 0 }, timing: {}, stats: { files: 0, filesNoIndex: 0, factsFailed: [], skippedBig: 0, reused: 0 } });

// opts: statesDir (keep both states' indexes compressed there), reuse (default true)
export function recordForChange({ repo, name, sha, lang }, opts = {}) {
  const T = {}; let t = Date.now();
  const c = parseLog(git(repo, ['log', '-1', '-p', '-U0', '-M', '--no-color', `--format=${FMT}`, sha]))[0];
  const ch = computeChange(repo, c);
  T.placesMs = Date.now() - t;
  const sv = k => opts.statesDir ? path.join(opts.statesDir, `${sha.slice(0, 12)}-${k}.json.gz`) : null;
  const oldS = c.parent ? stateOf(repo, c.parent, lang, { saveTo: sv('old') }) : emptyState();
  const newS = stateOf(repo, sha, lang, { prior: opts.reuse === false ? null : oldS, saveTo: sv('new') });
  t = Date.now();
  const record = recordOf({ sha, name, date: c.date, subject: c.subject, places: ch.places, oldState: oldS.state, newState: newS.state });
  T.rulesMs = Date.now() - t;
  const sum = k => (oldS.timing[k] || 0) + (newS.timing[k] || 0);
  T.checkoutMs = sum('checkoutMs'); T.indexMs = sum('indexMs'); T.readMs = sum('readMs'); T.factsMs = sum('factsMs'); T.buildMs = sum('buildMs'); T.saveMs = sum('saveMs');
  const st = s => ({ files: s.stats.files, filesNoIndex: s.stats.filesNoIndex, factsFailed: s.stats.factsFailed.length, skippedBig: s.stats.skippedBig, reused: s.stats.reused, demoted: s.stats.demoted || 0, indexFailed: !!s.stats.indexFailed, indexError: s.stats.indexError || null, savedBytes: s.stats.savedBytes || 0 });
  return { record, timing: T, stats: { old: st(oldS), new: st(newS), places: ch.places.length, errors: ch.errors, bigSkipped: ch.bigSkipped, factsFailedList: [...oldS.stats.factsFailed, ...newS.stats.factsFailed].slice(0, 5) } };
}
var DONE
DONE
