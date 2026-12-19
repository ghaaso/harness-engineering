// Step 1 of the kit-algorithm task: which of the owner's jobs could speed up at all under the kit.
// Reads jobs.jsonl and constants.json (from count-jobs.mjs). Every assumption is chosen in the kit's favour, so the
// shares are upper bounds: all work after the first file write is taken as perfectly divisible into p equal,
// independent units (p at most the number of files written), units need no re-reading, and clashes cost nothing.
import fs from 'fs'; import path from 'path'; import { fileURLToPath } from 'url';
const D = path.dirname(fileURLToPath(import.meta.url));
const jobs = fs.readFileSync(path.join(D, 'jobs.jsonl'), 'utf8').split('\n').filter(Boolean).map(JSON.parse);
const C = JSON.parse(fs.readFileSync(path.join(D, 'constants.json'), 'utf8'));
const s = C.helperStartSeconds.median ?? 0;                 // a helper's start: spawn to its first model reply
const Sall = C.testSecondsAll.median ?? 0;
const Sof = (p) => C.testSecondsByProject[p]?.median ?? Sall;  // one landing check on that project
const research = (p) => /harness-engineering|research-runs|Codex|scratch-workspaces|AppData-Local-Temp/.test(p);
function best(j, serialLandings) { // the best speed-up over p = 2..min(files, 16); 1 if none
  const F = j.front, W = j.workAfter, S = Sof(j.proj); const solo = F + W + S; let b = 1, bp = 1;
  for (let p = 2; p <= Math.min(j.files, 16); p++) { const kit = F + W / p + s + (serialLandings ? p : 1) * S; if (solo / kit > b) { b = solo / kit; bp = p; } }
  return [b, bp];
}
const rows = jobs.map(j => { const [loose] = best(j, false); const [strict] = best(j, true);
  return { ...j, research: research(j.proj), code: j.codeFiles > 0, any: loose > 1.0001, x15: loose >= 1.5, x2: loose >= 2, strict15: strict >= 1.5, byHand: j.maxConcHelpers >= 2 || j.sessionsStarted >= 2, check: j.tests > 0 }; });
const groups = { 'all jobs': rows, 'product projects': rows.filter(r => !r.research), 'research projects': rows.filter(r => r.research), 'jobs that wrote code': rows.filter(r => r.code), 'product jobs that wrote code': rows.filter(r => r.code && !r.research) };
const pct = (a, b) => (b ? (100 * a / b).toFixed(0) + ' %' : '-');
const sum = (a, k) => a.reduce((x, r) => x + r[k], 0);
const cls = [['wrote no file', r => r.files === 0], ['wrote 1 file', r => r.files === 1], ['could speed up at all (loose)', r => r.any], ['at least 1.5 x (loose)', r => r.x15], ['at least 2 x (loose)', r => r.x2], ['at least 1.5 x (landings one at a time)', r => r.strict15], ['1.5 x (loose) and ran tests', r => r.x15 && r.check], ['already ran 2+ helpers or sessions at once', r => r.byHand]];
let out = `constants: helper start s = ${s} s (median of ${C.helperStartSeconds.n}); landing check S = per-project median test command (all projects ${Sall} s, n ${C.testSecondsAll.n})\n`;
for (const [g, a] of Object.entries(groups)) {
  const W = sum(a, 'wall'), T = sum(a, 'tokens');
  out += `\n${g}: ${a.length} jobs, ${(W / 3600).toFixed(0)} h active, ${(T / 1e6).toFixed(0)} M tokens\n`;
  for (const [name, f] of cls) { const b = a.filter(f); out += `  ${name.padEnd(44)} ${String(b.length).padStart(5)} jobs ${pct(b.length, a.length).padStart(5)} | time ${pct(sum(b, 'wall'), W).padStart(5)} | tokens ${pct(sum(b, 'tokens'), T).padStart(5)}\n`; }
  const big = a.filter(r => r.x15); const fr = big.map(r => r.front / Math.max(1, r.front + r.workAfter)).sort((x, y) => x - y);
  if (fr.length) out += `  among the 1.5 x jobs: median share of time before the first write ${(100 * fr[Math.floor(fr.length / 2)]).toFixed(0)} %, median files written ${big.map(r => r.files).sort((x, y) => x - y)[Math.floor(big.length / 2)]}\n`;
}
fs.writeFileSync(path.join(D, 'classify.txt'), out); console.log(out);
fs.writeFileSync(path.join(D, 'jobs-classified.jsonl'), rows.map(r => JSON.stringify({ id: r.id, proj: r.proj, t0: r.t0, prompt: r.prompt, wall: r.wall, files: r.files, code: r.code, any: r.any, x15: r.x15, x2: r.x2, strict15: r.strict15, byHand: r.byHand, check: r.check })).join('\n') + '\n');
