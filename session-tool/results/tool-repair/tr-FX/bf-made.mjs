// tr-FX: find the `made` time that makes a remade record hash to a line of checks/oracle.sha256 (the rest of the record is
// the same text). node bf-made.mjs <file> <wantHashPrefix> <fromISO> <toISO> <workers>
import fs from 'node:fs';
import crypto from 'node:crypto';
import { Worker, isMainThread, workerData, parentPort } from 'node:worker_threads';
import { fileURLToPath } from 'node:url';
if (isMainThread) {
  const [file, want, from, to, nw] = process.argv.slice(2); const lo = Date.parse(from), hi = Date.parse(to), n = Number(nw), step = Math.ceil((hi - lo) / n);
  let done = 0;
  for (let i = 0; i < n; i++) { const w = new Worker(fileURLToPath(import.meta.url), { workerData: { file, want, lo: lo + i * step, hi: Math.min(hi, lo + (i + 1) * step) } });
    w.on('message', (m) => { console.log(JSON.stringify(m)); }); w.on('exit', () => { if (++done === n) console.log('done'); }); }
} else {
  const { file, want, lo, hi } = workerData; const t = fs.readFileSync(file, 'utf8'); const m = t.match(/"made": "([^"]+)"/)[1], at = t.indexOf(m);
  const pre = t.slice(0, at), post = t.slice(at + m.length);
  const Hc = crypto.createHash('sha256');   // the prefix is short; hash the whole each time
  for (let x = lo; x < hi; x++) { const h = crypto.createHash('sha256').update(pre).update(new Date(x).toISOString()).update(post).digest('hex'); if (h.startsWith(want)) { parentPort.postMessage({ found: new Date(x).toISOString(), h }); break; } }
}
