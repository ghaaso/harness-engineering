// numbers.mjs: the numbers of one run, as one numbers.md.
import fs from 'node:fs';
import path from 'node:path';
import { usage, fail, loadJob, dataLines, writeData, countTokens, transcriptLines } from './lib.mjs';

usage(`usage: node numbers.mjs <job> <run name> <record line or stream file> <transcript file or folder> [--judge <file>] [--wrapper <file>] [--out <file>]
  <record line>   the line sessions.jsonl got from run-session.mjs (as text), or that file (several lines: a resumed
                  run; wall times and turns are added), or the <label>.stream.jsonl file (wall time from its last stamp)
  --judge         the judge-<time>.txt that judge.mjs wrote (default: the latest one beside the run folder)
  --wrapper       the wrapper.log of in-container.mjs (default: beside the run folder, found from the record)
  --out           where numbers.md is written (default: beside the run folder, or here)
  Writes numbers.md (last line DONE): wall time T, time to the first edit (first Edit or Write call), turns, stops,
  tokens by kind, wrapper seconds, counted places n (from job.mjs), b = (T - 150) / n, b1 = (T - first edit) / n and
  the judge's verdict. It holds only the job id and the run name you chose: no file name, path or code.
  Marks: [m] measured on the run, [c] counted or computed by this program.`);

const a = process.argv.slice(2); const pos = []; const opt = {};
for (let i = 0; i < a.length; i++) { if (a[i].startsWith('--')) opt[a[i].slice(2)] = a[++i]; else pos.push(a[i]); }
const [jobArg, runName, recArg, trArg] = pos;
if (!trArg) fail('usage: node numbers.mjs <job> <run name> <record line or stream file> <transcript file or folder>');
const { job } = await loadJob(jobArg);
let recText = recArg;
if (fs.existsSync(recArg)) recText = fs.readFileSync(recArg, 'utf8');
const recs = []; let streamEnd = null;
for (const l of recText.split('\n').filter((x) => x.trim())) {
  let o; try { o = JSON.parse(l); } catch { fail('the record is not JSON'); }
  if (o && o.line !== undefined && o.ms !== undefined) streamEnd = o.ms; else recs.push(o);
}
let Tms = recs.reduce((s, r) => s + (r.wall_ms || 0), 0) || streamEnd;
if (!Tms) fail('no wall time in the record');
const turns = recs.reduce((s, r) => s + (r.turns || 0), 0) || null;
const spawned = recs.length ? recs[0].spawned : null;
const rows = transcriptLines(trArg);
const spawnMs = spawned ? Date.parse(spawned) : (rows.length ? Date.parse(rows[0].timestamp) : null);
let firstEdit = null, stops = -1;
for (const o of rows) {
  const c = o.message && o.message.content;
  if (o.type === 'assistant' && Array.isArray(c) && firstEdit === null && c.some((b) => b.type === 'tool_use' && (b.name === 'Edit' || b.name === 'Write'))) firstEdit = (Date.parse(o.timestamp) - spawnMs) / 1000;
  if (o.type === 'user' && !o.isSidechain && c && (typeof c === 'string' || (Array.isArray(c) && c.some((b) => b.type === 'text')))) stops++;
}
const T = Tms / 1000;
const tok = countTokens(trArg);
const work = recs.length && recs[0].work ? recs[0].work : null;
const base = work ? path.dirname(work) : '.';
let wrapper = null; const wf = opt.wrapper || path.join(base, 'wrapper.log');
if (fs.existsSync(wf)) { wrapper = 0; for (const l of fs.readFileSync(wf, 'utf8').split('\n').filter(Boolean)) { const [s, e] = l.split(' ').map(Number); if (e >= s) wrapper += (e - s) / 1000; } }
let verdict = 'not given';
let jf = opt.judge;
if (!jf && fs.existsSync(base)) { const c = fs.readdirSync(base).filter((x) => /^judge-.*\.txt$/.test(x)).sort(); if (c.length) jf = path.join(base, c[c.length - 1]); }
if (jf && fs.existsSync(jf)) { const L = fs.readFileSync(jf, 'utf8').split('\n').filter(Boolean); verdict = L[0] + (L.length > 1 && L[0] === 'NOT FINISHED' ? ` (${L.length - 1} failing test line(s) in ${path.basename(jf)})` : ''); }
const n = job.places;
const f1 = (x) => (x === null || x === undefined ? 'n/a' : (Math.round(x * 10) / 10).toString());
const f2 = (x) => (x === null || x === undefined ? 'n/a' : (Math.round(x * 100) / 100).toString());
const md = `# Numbers of one run
Job: ${job.id}. Run: ${runName}.

- Wall time T: ${f1(T)} s [m]
- Time to the first edit (first Edit or Write call): ${firstEdit === null ? 'no edit' : f1(firstEdit) + ' s'} [m]
- Turns: ${turns === null ? 'n/a' : turns} [m]
- Stops (messages sent after the first request): ${stops < 0 ? 'n/a' : stops} [c]
- Tokens, once per message id: input ${tok.input}, cache creation ${tok.cache_creation}, cache read ${tok.cache_read}, output ${tok.output}, total ${tok.total} [c]
- Wrapper seconds (time inside in-container.mjs): ${wrapper === null ? 'no wrapper log' : f1(wrapper) + ' s'} [m]
- Counted places n: ${n === null || n === undefined ? 'not given in job.mjs' : n} [c]
- b = (T - 150) / n: ${n ? f2((T - 150) / n) + ' s a place' : 'n/a'} [c]
- b1 = (T - first edit) / n: ${n && firstEdit !== null ? f2((T - firstEdit) / n) + ' s a place' : 'n/a'} [c]
- Judge: ${verdict} [m]
`;
const out = opt.out || path.join(base, 'numbers.md');
writeData(out, md);
console.log(md + 'written: ' + out);

var DONE
DONE
