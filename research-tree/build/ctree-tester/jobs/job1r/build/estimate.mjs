// Estimate of the window growth of each step from the shake-down's measured ratios (see BUILT.md).
//   model test chars  = 7.0   x chars of the step's prompt        (measured 5.3 to 8.4, mean 7.0)
//   model source chars = 2.9  x chars of the reference's src files (measured 1.4 to 5.9, mean 2.9)
//   output tokens      = 0.72 x chars written                      (measured 0.64 to 0.79)
//   growth             = output + prompt/3.6 + 600                 (prompt and tool results read, final report)
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
const steps = Object.keys(JSON.parse(readFileSync('reference/steps.json', 'utf8')));
const walk = (d) => readdirSync(d, { withFileTypes: true }).flatMap((f) => (f.isDirectory() ? walk(join(d, f.name)) : [join(d, f.name)]));
let total = 0;
let totalA = 0;
const out = [];
for (const s of steps) {
  const P = statSync(`prompts/${s}.md`).size;
  const files = walk(`reference/${s}/files`).map((f) => f.split(String.fromCharCode(92)).join('/'));
  const R = files.filter((f) => !/\/test\//.test(f)).reduce((a, f) => a + statSync(f).size, 0);
  const T = files.filter((f) => /\/test\//.test(f)).reduce((a, f) => a + statSync(f).size, 0);
  const C = statSync(`checks/${s}/works.mjs`).size;
  const wa = 7.0 * P + 2.9 * R;
  const w = 2.4 * C + 2.9 * R;
  const ga = 0.72 * wa + P / 3.6 + 600;
  const g = 0.72 * w + P / 3.6 + 600;
  totalA += ga;
  total += g;
  out.push({ s, P, R, T, C, w: Math.round(w), g: Math.round(g), ga: Math.round(ga) });
}
for (const o of out) console.log(`${o.s}\tprompt ${o.P}\trefSrc ${o.R}\trefTest ${o.T}\twritten ${o.w}\tgrowth ${o.g}`);
console.log(`steps ${out.length}; mean growth ${Math.round(total / out.length)}; total ${Math.round(total)}; by prompt length: mean ${Math.round(totalA / out.length)}`);
// where the compactions fall: first window 25230, compaction at 368K, window after it 31K
let win = 25230;
let n = 0;
const marks = [];
out.forEach((o, i) => {
  win += o.g;
  if (win >= 368000) { n += 1; marks.push(`step ${i + 1} (${o.s}) at ${Math.round(win)}`); win = 31000; }
});
console.log(`compactions: ${n}; ${marks.join('; ')}; end window ${Math.round(win)}`);
