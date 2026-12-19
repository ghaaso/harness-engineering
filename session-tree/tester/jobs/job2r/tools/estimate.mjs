// node tools/estimate.mjs : the window-growth estimate of every step of job two r, from the measurements of the shake-down (job one, Opus).
// Calibration (C:/ctt-runs/stage0/runs/sd1, six steps, future stay; growth = window at the step's last call minus at its first):
//   step  prompt chars  work-check assertions  growth tokens
const JOB1 = [['F1', 1131, 16, 10000], ['F2', 1186, 13, 12320], ['F3', 843, 9, 5822], ['A1', 924, 11, 7989], ['A2', 679, 12, 6730], ['A3', 496, 4, 4960]];
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const J = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const fit = (xs, ys) => { const n = xs.length, mx = xs.reduce((a, b) => a + b) / n, my = ys.reduce((a, b) => a + b) / n; const b = xs.reduce((a, x, i) => a + (x - mx) * (ys[i] - my), 0) / xs.reduce((a, x) => a + (x - mx) ** 2, 0); return { a: my - b * mx, b }; };
const fa = fit(JOB1.map((r) => r[1]), JOB1.map((r) => r[3]));      // growth = a + b * prompt chars
const fb = fit(JOB1.map((r) => r[2]), JOB1.map((r) => r[3]));      // growth = a + b * assertions
// assertions of job two r, counted in the sources of the works checks
const src = ['works.mjs', 'w/F.mjs', 'w/A.mjs', 'w/B.mjs', 'w/C.mjs'].map((f) => fs.readFileSync(path.join(J, 'tools', f), 'utf8')).join('\n');
const re = /^ {2}'([A-Z]\d\.[a-z0-9-]+)': \{/gm; const idx = []; let m; while ((m = re.exec(src))) idx.push([m[1], m.index]);
const asserts = {};
idx.forEach(([id, at], i) => { const body = src.slice(at, i + 1 < idx.length ? idx[i + 1][1] : src.length); asserts[id.split('.')[0]] = (asserts[id.split('.')[0]] || 0) + (body.match(/\bt\.(ok|eq|is|thrown)\(/g) || []).length; });
// what a step has to read, in characters: files of this repository at that step (measured) and regions of mustache.js (measured by line ranges)
const mj = fs.readFileSync(path.join(J, 'start/mustache.js'), 'utf8').split('\n');
const region = (a, b) => mj.slice(a - 1, b).join('\n').length;
const REG = { whole: mj.join('\n').length, parse: region(104, 270), context: region(334, 456), writer: region(459, 715), escapedValue: region(675, 692), cache: region(459, 516) };
const FILES = { core: 5200, args: 1450, errors: 1150, index: 1700, strictExt: 3800, commentExt: 3000, urlExt: 2300, filtersA: 1900, defaultTag: 1700, filtersB: 2500, jsonMode: 2500, depthExt: 3200, cacheExt: 2900, repeatExt: 2800, filtersC: 3400, shellExt: 2800, requiredExt: 4500 };
const READS = {
  F1: 3000, F2: REG.whole + 1500, F3: FILES.core + FILES.index + 2000,
  A1: FILES.core + FILES.index + REG.parse, A2: FILES.core + FILES.args, A3: FILES.core + REG.escapedValue + FILES.filtersA, A4: FILES.core + REG.writer + FILES.filtersA + FILES.urlExt,
  A5: FILES.core + REG.cache, A6: FILES.index + FILES.strictExt + FILES.commentExt + FILES.urlExt,
  B1: FILES.core + REG.escapedValue + 1500, B2: FILES.core + FILES.args, B3: FILES.core + REG.escapedValue + FILES.filtersB, B4: FILES.core + REG.writer + FILES.defaultTag + FILES.filtersB,
  B5: FILES.core + REG.cache + FILES.depthExt, B6: FILES.core + FILES.index + FILES.jsonMode + FILES.depthExt + FILES.cacheExt,
  C1: FILES.core + REG.parse + 3000, C2: FILES.core + FILES.args, C3: FILES.core + REG.escapedValue + FILES.filtersC, C4: FILES.core + REG.context + FILES.repeatExt + FILES.shellExt,
  C5: FILES.core + FILES.requiredExt, C6: FILES.index + FILES.repeatExt + FILES.requiredExt + FILES.filtersC,
};
const steps = Object.keys(READS);
const rows = [];
for (const s of steps) {
  const prompt = fs.readFileSync(path.join(J, 'prompts', s + '.md'), 'utf8').length;
  const lensA = fa.a + fa.b * prompt;
  const lensB = fb.a + fb.b * (asserts[s] || 0);
  const base = (lensA + lensB) / 2;
  const reads = Math.max(0, READS[s] - 1000) * 0.30;                       // job one steps read about 1,000 characters; the rest is extra, 0.30 tokens a character
  const doc = /^[FA]?/.test(s) && !'F1F2F3'.includes(s) ? 0.6 * prompt * 0.80 : 0;   // the documentation page: about 0.6 of the request, 0.80 tokens a character written
  rows.push({ s, prompt, asserts: asserts[s], lensA: Math.round(lensA), lensB: Math.round(lensB), reads: Math.round(reads), doc: Math.round(doc), total: Math.round(base + reads + doc) });
}
const sum = rows.reduce((a, r) => a + r.total, 0);
console.log('fit A: growth = ' + Math.round(fa.a) + ' + ' + fa.b.toFixed(2) + ' x prompt chars;  fit B: growth = ' + Math.round(fb.a) + ' + ' + Math.round(fb.b) + ' x assertions');
console.log('step  prompt  asserts  lensA  lensB  reads  doc  estimate');
for (const r of rows) console.log(r.s.padEnd(5), String(r.prompt).padStart(6), String(r.asserts).padStart(7), String(r.lensA).padStart(6), String(r.lensB).padStart(6), String(r.reads).padStart(6), String(r.doc).padStart(5), String(r.total).padStart(8));
console.log('sum', sum, 'mean', Math.round(sum / rows.length), 'regions', JSON.stringify(REG));
fs.writeFileSync(path.join(J, 'estimate.json'), JSON.stringify({ fitA: fa, fitB: fb, regions: REG, rows, sum, mean: Math.round(sum / rows.length) }, null, 1));
