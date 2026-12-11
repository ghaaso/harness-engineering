// reach.mjs: for each place, the test files whose run executed a line of its end span.
// usage: node tools/reach.mjs <coverage folder> <places.json> [<out.json>] [--job <job>]
// The folder holds one file per test file, named <test file id>.json: istanbul coverage-final.json (jest, vitest) or coverage.py's JSON report.
// A file path in the coverage matches a place's file when the path (slashes normalised, backslashes turned to /) equals it or ends with "/" + it.
import fs from 'node:fs'; import path from 'node:path';
const a = process.argv.slice(2); const ji = a.indexOf('--job'); const job = ji >= 0 ? a.splice(ji, 2)[1] : null;
const [dir, placesFile, outFile] = a; if (!dir || !placesFile) { console.error('usage: node tools/reach.mjs <coverage folder> <places.json> [out.json] [--job <job>]'); process.exit(2); }
const norm = (p) => p.split(String.fromCharCode(92)).join('/');
function executedLines(cov) { // Map path -> Set of executed lines
  const m = new Map();
  if (cov && cov.files && typeof cov.files === 'object') { for (const [f, d] of Object.entries(cov.files)) m.set(norm(f), new Set(d.executed_lines || [])); return m; } // coverage.py
  for (const [f, d] of Object.entries(cov || {})) { // istanbul
    if (!d || !d.statementMap) continue; const s = new Set(); const file = norm(d.path || f);
    for (const [id, loc] of Object.entries(d.statementMap)) if ((d.s || {})[id] > 0) s.add(loc.start.line);
    for (const [id, fn] of Object.entries(d.fnMap || {})) if ((d.f || {})[id] > 0) s.add((fn.loc || fn.decl).start.line);
    for (const [id, br] of Object.entries(d.branchMap || {})) (d.b || {})[id]?.forEach((c, i) => { if (c > 0 && br.locations[i] && br.locations[i].start.line) s.add(br.locations[i].start.line); });
    m.set(file, s); }
  return m;
}
let places = JSON.parse(fs.readFileSync(placesFile, 'utf8')).places; if (job) places = places.filter((p) => p.job === job);
const cov = fs.readdirSync(dir).filter((f) => f.endsWith('.json')).sort().map((f) => ({ id: f.slice(0, -5), lines: executedLines(JSON.parse(fs.readFileSync(path.join(dir, f), 'utf8'))) }));
const res = {};
for (const p of places) { const hit = [];
  for (const c of cov) { let ok = false; for (const [f, set] of c.lines) { if (f === p.file || f.endsWith('/' + p.file)) { for (let l = p.span[0]; l <= p.span[1] && !ok; l++) if (set.has(l)) ok = true; } if (ok) break; } if (ok) hit.push(c.id); }
  res[p.id] = hit; }
const text = JSON.stringify(res, null, 1); if (outFile) fs.writeFileSync(outFile, text); else console.log(text);
console.error(`places ${places.length}, coverage files ${cov.length}, places reached by at least one test file ${Object.values(res).filter((x) => x.length).length}`);
