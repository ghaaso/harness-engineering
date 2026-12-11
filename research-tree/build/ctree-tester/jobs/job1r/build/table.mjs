// Prints the per-step estimate as a markdown table (same formulas as estimate.mjs).
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
const steps = Object.keys(JSON.parse(readFileSync('reference/steps.json', 'utf8')));
const walk = (d) => readdirSync(d, { withFileTypes: true }).flatMap((f) => (f.isDirectory() ? walk(join(d, f.name)) : [join(d, f.name).split(String.fromCharCode(92)).join('/')]));
let sb = 0, sp = 0;
const rows = ['| step | prompt bytes | source bytes | hidden check bytes | growth, from check size | growth, from prompt length |', '|---|---|---|---|---|---|'];
for (const s of steps) {
  const P = statSync(`prompts/${s}.md`).size;
  const R = walk(`reference/${s}/files`).filter((f) => !/\/test\//.test(f)).reduce((a, f) => a + statSync(f).size, 0);
  const C = statSync(`checks/${s}/works.mjs`).size;
  const gb = 0.72 * (2.4 * C + 2.9 * R) + P / 3.6 + 600;
  const gp = 0.72 * (7.0 * P + 2.9 * R) + P / 3.6 + 600;
  sb += gb; sp += gp;
  rows.push(`| ${s} | ${P} | ${R} | ${C} | ${Math.round(gb / 100) / 10} K | ${Math.round(gp / 100) / 10} K |`);
}
rows.push(`| mean of ${steps.length} | | | | ${Math.round(sb / steps.length / 100) / 10} K | ${Math.round(sp / steps.length / 100) / 10} K |`);
console.log(rows.join('\n'));
// where the compactions fall: first window 25 230, compaction near 368 K, window after one 31 K (D4 point 4, shake-down)
for (const [name, f] of [['from check size', (P, R, C) => 0.72 * (2.4 * C + 2.9 * R) + P / 3.6 + 600], ['from prompt length', (P, R) => 0.72 * (7.0 * P + 2.9 * R) + P / 3.6 + 600]]) {
  let win = 25230;
  const at = [];
  steps.forEach((s, i) => {
    const P = statSync(`prompts/${s}.md`).size;
    const R = walk(`reference/${s}/files`).filter((x) => !/\/test\//.test(x)).reduce((a, x) => a + statSync(x).size, 0);
    const C = statSync(`checks/${s}/works.mjs`).size;
    win += f(P, R, C);
    if (win >= 368000) { at.push(`after step ${i + 1} (${s})`); win = 31000; }
  });
  console.error(`${name}: compactions ${at.length}: ${at.join(', ')}; window at the end ${Math.round(win / 1000)} K`);
}
