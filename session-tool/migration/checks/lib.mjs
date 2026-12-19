// Shared helpers of the floor checks runner. Plain Node, nothing installed.
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { fileURLToPath } from 'node:url';

export const HERE = path.dirname(fileURLToPath(import.meta.url));
export const ROUND9 = path.resolve(HERE, '..', '..');
export const ROOT = path.resolve(HERE, '..', '..', '..', '..', '..', '..');
export const TOOL = path.join(ROUND9, 'tool');
export const MON = path.join(ROUND9, '..');
export const RW = path.join(ROUND9, 'rust');
export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
export const sha = (buf) => crypto.createHash('sha256').update(buf).digest('hex');
export const rel = (f) => path.relative(ROOT, f).split(path.sep).join('/');

// A check that cannot run throws this; the runner turns it into a failure with the reason as its value.
export class CannotRun extends Error {}
export const cannot = (why) => { throw new CannotRun(why); };

export function readJson(file, fallback) {
  try { return JSON.parse(fs.readFileSync(file, 'utf8')); } catch { if (fallback !== undefined) return fallback; throw new CannotRun('cannot read ' + rel(file)); }
}
// step 0.4 (folded): run.mjs --targets <file> reads another targets file in place of checks/targets.json (run.test.mjs uses an
// empty one, so its "not built" case holds whatever targets.json names)
let TARGETS_FILE = path.join(HERE, 'targets.json');
export function useTargets(file) { TARGETS_FILE = path.resolve(file); }
export function targets() { return readJson(TARGETS_FILE, {}); }

// Runs a program and returns { code, out, err, missing }. missing is true when the program is not installed.
export function run(cmd, args = [], opts = {}) {
  const r = spawnSync(cmd, args, { cwd: opts.cwd || ROOT, env: { ...process.env, ...(opts.env || {}) }, encoding: 'utf8', timeout: opts.timeout || 1800e3, maxBuffer: 256 * 1024 * 1024, windowsHide: true, shell: !!opts.shell, input: opts.input });
  const missing = !!(r.error && r.error.code === 'ENOENT');
  return { code: r.status === null ? -1 : r.status, out: r.stdout || '', err: (r.stderr || '') + (r.error && !missing ? String(r.error.message) : ''), missing };
}
export const toolVersion = (cmd, args = ['--version']) => { const r = run(cmd, args, { timeout: 20e3 }); return r.missing || r.code !== 0 ? null : r.out.trim().split('\n')[0]; };
export function needCargo() { if (!toolVersion('cargo')) cannot('not installed: cargo (the Rust toolchain is not on this machine)'); }
export function needWorkspace() { if (!fs.existsSync(path.join(RW, 'Cargo.toml'))) cannot('not built: no Rust workspace at ' + rel(RW) + ' (PLAN.md names it)'); }
export function needFile(name, base = RW) { const f = path.join(base, name); if (!fs.existsSync(f)) cannot('not built: ' + rel(f) + ' is missing'); return f; }

export function walk(dir, keep = () => true, out = []) {
  let list; try { list = fs.readdirSync(dir, { withFileTypes: true }); } catch { return out; }
  for (const e of list) {
    if (e.name === 'target' || e.name === 'node_modules' || e.name === '.git') continue;
    const f = path.join(dir, e.name);
    if (e.isDirectory()) walk(f, keep, out); else if (keep(f)) out.push(f);
  }
  return out;
}
// Lines of the Rust files under dirs (relative to RW) that match a regex: [{ file, line, text }]
export function grepRust(re, dirs = ['.'], opts = {}) {
  const hits = [];
  for (const d of dirs) for (const f of walk(path.join(RW, d), (x) => x.endsWith('.rs') && !(opts.skip && opts.skip.test(x.split(path.sep).join('/')))))
    fs.readFileSync(f, 'utf8').split('\n').forEach((t, i) => { if (re.test(t)) hits.push({ file: path.relative(RW, f).split(path.sep).join('/'), line: i + 1, text: t.trim() }); });
  return hits;
}
export const hitText = (hits) => hits.length + (hits.length ? ' (' + hits.slice(0, 3).map((h) => h.file + ':' + h.line).join(', ') + (hits.length > 3 ? ', ...' : '') + ')' : '');
