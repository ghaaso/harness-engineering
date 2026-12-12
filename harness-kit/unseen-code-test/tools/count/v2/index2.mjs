// The recount's index step: runs the installed indexer (scip-typescript or scip-python, the same ones and the same
// settings as the first count's index-states.mjs) on a directory of sources and returns EVERY project file's uses
// in the form of the kept `occ` files (runs/<name>/occ/<sha>.json), not only the touched ones:
//   { files: { path: [[startLine, startCol, endLine, endCol, symId, roles], ...] }, syms: [string], defNames: {name: n},
//     indexMs, readMs, nDocs, lang, failed?, error? }
// Same filters as the first count: no 'local N' symbols, no parameters, modules, type parameters or other kinds.
// Synchronous (spawnSync), so a caller may or may not await it.
// usage as a program: node scripts/v2/index2.mjs <dir> <ts|py> [out.json]
import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { readScip, rng, symKind } from '../lib/scip.mjs';

import { PKGS } from '../pkgs.mjs';
import os from 'node:os';
const TOOLS = path.join(PKGS, '@sourcegraph');
// an empty environment file for scip-python, written before its first use (the original read a file kept beside the runs)
const ENV_EMPTY = path.join(os.tmpdir(), 'count-env-empty-' + process.pid + '.json');

function simpleName(sym) {
  const d = sym.split(' ').slice(4).join(' ').replace(/\(\)\.$|#$|\.$/, '');
  return d.split(/[\/#.]/).pop();
}

// the paths of the settings: what the first count did for the three codebases, said generally.
// TypeScript: tsconfig.spec.json when there is one, else the default tsconfig.json, else an inferred one.
// Python: every folder (the first count named src and tests for black; here the whole tree, minus what lib/places.mjs
// leaves out of the project), with no site-packages scan (the empty environment file).
function tsArgs(dir) {
  const spec = fs.existsSync(path.join(dir, 'tsconfig.spec.json'));
  const base = fs.existsSync(path.join(dir, 'tsconfig.json'));
  return spec ? ['tsconfig.spec.json'] : base ? [] : ['--infer-tsconfig'];
}
const PY_EXCLUDE = ['**/node_modules', '**/.git', '**/tests/data', '**/test/data', '**/profiling', '**/build', '**/dist', '**/__snapshots__', '**/fixtures', '**/testdata'];

export function indexDir(dir, lang, opts = {}) {
  dir = path.resolve(dir);
  const t0 = Date.now();
  const out = path.join(path.dirname(dir), `${path.basename(dir)}.${process.pid}.scip`);
  try { fs.unlinkSync(out); } catch { /* none */ }
  let res;
  const run = (args) => spawnSync(process.execPath, ['--max-old-space-size=8192', ...args], { cwd: dir, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], maxBuffer: 1 << 28, windowsHide: true, timeout: opts.timeoutMs || 1800000 });
  if (lang === 'ts') {
    res = run([path.join(TOOLS, 'scip-typescript', 'dist', 'src', 'main.js'), 'index', '--no-progress-bar', '--output', out, ...tsArgs(dir)]);
  } else if (lang === 'py') {
    fs.writeFileSync(path.join(dir, 'pyrightconfig.json'), JSON.stringify({ include: ['.'], exclude: PY_EXCLUDE }));
    fs.writeFileSync(ENV_EMPTY, '[]');
    res = run([path.join(TOOLS, 'scip-python', 'index.js'), 'index', '.', '--project-name', opts.projectName || 'project', '--project-version', '0', '--environment', ENV_EMPTY, '--output', out]);
  } else throw new Error('indexDir: language must be ts or py, got ' + lang);
  const indexMs = Date.now() - t0;
  const empty = (error) => ({ files: {}, syms: [], defNames: {}, indexMs, readMs: 0, nDocs: 0, lang, failed: true, error });
  if (!fs.existsSync(out) || fs.statSync(out).size === 0) return empty(`index failed, exit ${res.status}: ${String(res.stderr || '').slice(-300).replace(/\s+/g, ' ')}`);
  const t1 = Date.now();
  const docs = readScip(out);
  const symIds = new Map(); const syms = [];
  const id = sy => { let v = symIds.get(sy); if (v === undefined) { v = syms.length; symIds.set(sy, v); syms.push(sy); } return v; };
  const files = {}; const defNames = {};
  for (const d of docs) {
    const p = d.path.replace(/\\/g, '/');
    const occ = [];
    for (const o of d.occ) {
      if (!o.sym || o.sym.startsWith('local ')) continue;
      const k = symKind(o.sym);
      if ((o.roles & 1) && (k === 'func' || k === 'type')) { const n = simpleName(o.sym); if (n.length >= 3) defNames[n] = (defNames[n] || 0) + 1; }
      if (k === 'param' || k === 'module' || k === 'typeparam' || k === 'other') continue;
      const r = rng(o.r);
      occ.push([r.sl, r.sc, r.el, r.ec, id(o.sym), o.roles]);
    }
    files[p] = occ;
  }
  try { fs.unlinkSync(out); } catch { /* none */ }
  return { files, syms, defNames, indexMs, readMs: Date.now() - t1, nDocs: docs.length, lang };
}

if (process.argv[1] && path.resolve(process.argv[1]) === path.resolve(import.meta.filename)) {
  const [dir, lang, outFile] = process.argv.slice(2);
  const r = indexDir(dir, lang);
  console.log(`indexed ${dir}: ${r.nDocs} documents, ${Object.keys(r.files).length} files, ${r.syms.length} symbols, ${r.indexMs} ms${r.failed ? ' FAILED ' + r.error : ''}`);
  if (outFile) fs.writeFileSync(outFile, JSON.stringify(r));
}
var DONE
DONE
