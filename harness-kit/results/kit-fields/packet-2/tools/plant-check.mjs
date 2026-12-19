// plant-check.mjs: plants one fault in each of 50 drawn places of each language and checks that every plant still parses
// (TypeScript parser here; Python ast in a container with the network off).  usage: node tools/plant-check.mjs
import fs from 'node:fs'; import path from 'node:path'; import os from 'node:os'; import { execFileSync, spawnSync } from 'node:child_process'; import { createRequire } from 'node:module';
import { plant } from './plant.mjs';
const HERE = path.resolve(import.meta.dirname, '..'); const CB = 'C:/Users/User/Documents/projects/kit-sandbox-codebases/';
const ts = createRequire(import.meta.url)('C:/Users/User/Documents/projects/kit-sandbox/tools/node_modules/typescript');
const P = JSON.parse(fs.readFileSync(path.join(HERE, 'places/places.json'), 'utf8')).places.filter((p) => p.sample === 'c4' || p.sample === 'm1');
const textOf = (p) => execFileSync('git', ['-C', CB + p.codebase, 'show', p.end + ':' + p.file], { encoding: 'utf8', maxBuffer: 2 ** 30 }).replace(/\r/g, '').split('\n').slice(p.span[0] - 1, p.span[1]).join('\n');
const res = {};
for (const lang of ['ts', 'py']) {
  const pool = P.filter((p) => (p.codebase === 'black') === (lang === 'py')); const pick = []; const step = pool.length / 50; for (let i = 0; i < 50; i++) pick.push(pool[Math.floor(i * step)]);
  const out = []; let refused = 0; const ops = {};
  pick.forEach((p, i) => { const t = textOf(p); const r = plant(t, lang, 20261211 + i); if (!r) { refused++; return; } ops[r.operator] = (ops[r.operator] || 0) + 1; out.push({ id: p.id, text: r.text, orig: t, operator: r.operator }); });
  let bad = [];
  if (lang === 'ts') { for (const o of out) { const w = (x, wrap) => ts.createSourceFile('x.ts', wrap ? 'class __W {\n' + x + '\n}' : x, ts.ScriptTarget.ESNext, true).parseDiagnostics.length; const ok = (x) => Math.min(w(x, false), w(x, true)); if (ok(o.text) > ok(o.orig)) bad.push(o.id + ' ' + o.operator); } }
  else { const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'p2plant-')); fs.writeFileSync(path.join(tmp, 'in.jsonl'), out.map((o) => JSON.stringify(o)).join('\n') + '\n');
    fs.writeFileSync(path.join(tmp, 'chk.py'), "import ast,json,textwrap,sys\nfor l in open('/in/in.jsonl'):\n    o=json.loads(l)\n    try:\n        ast.parse(textwrap.dedent(o['text']))\n    except Exception as e:\n        print('BAD', o['id'], o['operator'], e)\nprint('checked')\n");
    const r = spawnSync('docker', ['run', '--rm', '--network', 'none', '-v', tmp.split(path.sep).join('/') + ':/in:ro', 'python:3.12-slim', 'python', '-I', '/in/chk.py'], { encoding: 'utf8' });
    bad = r.stdout.split('\n').filter((l) => l.startsWith('BAD')); if (!r.stdout.includes('checked')) bad.push('container failed: ' + r.stderr.slice(-200)); fs.rmSync(tmp, { recursive: true, force: true }); }
  res[lang] = { places: pick.length, planted: out.length, refused, operators: ops, notParsing: bad };
}
console.log(JSON.stringify(res, null, 1));
