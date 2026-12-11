// fastcheck-check.mjs: runs both workers on five places of their language: the authors' text of the file (must pass) and the file with
// the place's span replaced by a planted fault (verdict reported); prints median ms.  usage: node tools/fastcheck-check.mjs
import fs from 'node:fs'; import path from 'node:path'; import os from 'node:os'; import readline from 'node:readline'; import { spawn, execFileSync } from 'node:child_process';
import { plant } from './plant.mjs';
const HERE = path.resolve(import.meta.dirname, '..'); const CB = 'C:/Users/User/Documents/projects/kit-sandbox-codebases/'; const TS = 'C:/Users/User/Documents/projects/kit-sandbox/tools/node_modules/typescript';
const P = JSON.parse(fs.readFileSync(path.join(HERE, 'places/places.json'), 'utf8')).places.filter((p) => p.sample === 'c4');
const file = (p) => execFileSync('git', ['-C', CB + p.codebase, 'show', p.end + ':' + p.file], { encoding: 'utf8', maxBuffer: 2 ** 30 }).replace(/\r/g, '');
function client(proc) { const rl = readline.createInterface({ input: proc.stdout }); const q = []; rl.on('line', (l) => q.shift()(JSON.parse(l))); return (m) => new Promise((res) => { q.push(res); proc.stdin.write(JSON.stringify(m) + '\n'); }); }
const med = (a) => { const s = a.slice().sort((x, y) => x - y); return s[Math.floor(s.length / 2)]; };
const spliced = (p, text, lang, i) => { const L = text.split('\n'); const old = L.slice(p.span[0] - 1, p.span[1]).join('\n'); const r = plant(old, lang, 7 + i); if (!r) return null; return [...L.slice(0, p.span[0] - 1), r.text, ...L.slice(p.span[1])].join('\n'); };
const report = {};
// Python
{ const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'p2fc-')); fs.copyFileSync(path.join(HERE, 'tools/fastcheck-py.py'), path.join(tmp, 'fastcheck-py.py'));
  const proc = spawn('docker', ['run', '-i', '--rm', '--network', 'none', '-v', tmp.split(path.sep).join('/') + ':/w:ro', 'python:3.12-slim', 'python', '-I', '/w/fastcheck-py.py'], { stdio: ['pipe', 'pipe', 'inherit'] }); const ask = client(proc);
  const pick = P.filter((p) => p.codebase === 'black' && p.job === 'black-w2-4').slice(0, 5); const ms = [], rows = [];
  for (const [i, p] of pick.entries()) { const t = file(p); await ask({ file: p.file, base_text: t }); const a = await ask({ file: p.file, text: t }); const sp = spliced(p, t, 'py', i); const b = sp ? await ask({ file: p.file, text: sp }) : null; ms.push(a.ms); if (b) ms.push(b.ms); rows.push({ place: p.id, authors: a.ok, authorsMs: a.ms, planted: b && b.ok, plantedMs: b && b.ms, plantedErrors: b && b.errors.slice(0, 2) }); }
  proc.stdin.end(); report.py = { rows, medianMs: med(ms) }; fs.rmSync(tmp, { recursive: true, force: true }); }
// TypeScript: a temporary export of hono-w5's end tree
{ const p0 = P.filter((p) => p.job === 'hono-w5'); const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'p2fc-')); const tar = path.join(tmp, 't.tar');
  execFileSync('git', ['-C', CB + 'hono', 'archive', '-o', tar.split(path.sep).join('/'), p0[0].end]); const tree = path.join(tmp, 'tree'); fs.mkdirSync(tree); execFileSync('tar', ['-xf', '../t.tar', '--exclude=deno_dist'], { cwd: tree });
  const proc = spawn('node', [path.join(HERE, 'tools/fastcheck-ts.mjs'), TS, tree], { stdio: ['pipe', 'pipe', 'inherit'] }); const ask = client(proc);
  const pick = p0.filter((p) => !/deno_dist/.test(p.file)).slice(0, 5); const ms = [], rows = [];
  for (const [i, p] of pick.entries()) { const t = file(p); await ask({ file: p.file, base_text: t }); const a = await ask({ file: p.file, text: t }); const sp = spliced(p, t, 'ts', i); const b = sp ? await ask({ file: p.file, text: sp }) : null; ms.push(a.ms); if (b) ms.push(b.ms); rows.push({ place: p.id, authors: a.ok, authorsMs: Math.round(a.ms), planted: b && b.ok, plantedMs: b && Math.round(b.ms), plantedErrors: b && b.errors.slice(0, 2).map((e) => e.slice(0, 100)) }); }
  proc.stdin.end(); report.ts = { rows, medianMs: Math.round(med(ms)) }; await new Promise((r) => setTimeout(r, 300)); fs.rmSync(tmp, { recursive: true, force: true }); }
console.log(JSON.stringify(report, null, 1));
