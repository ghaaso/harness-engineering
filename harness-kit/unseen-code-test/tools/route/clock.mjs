// clock.mjs: the route's clock, from the run records.
import fs from 'node:fs';
import path from 'node:path';
if (process.argv[2] === undefined || process.argv[2] === '--help') {
  console.log(`usage: node clock.mjs --head <sessions.jsonl> --unit <sessions.jsonl> [--unit ...] --land <landing folder> [--land ...] --check <seconds> [--mend <sessions.jsonl>]
  The clock is the sum of the spans a program would run back to back: the head's wall time, the slowest unit's wall time,
  the last landing's span (start.txt to end.txt of the landing that ends last), the whole check's seconds (time the judge
  with the clock, or take the job's check), and the mending session's wall time if there was one. Your own waits between
  stages are not in it. A record file may hold several lines (a resumed session): their wall times are added.
  --land is a landing/<unit> folder written by land.mjs. Prints the parts and the total in seconds.`);
  process.exit(0);
}
const a = process.argv.slice(2); const o = { unit: [], land: [] };
for (let i = 0; i < a.length; i += 2) { const k = a[i].slice(2); if (k === 'unit' || k === 'land') o[k].push(a[i + 1]); else o[k] = a[i + 1]; }
const wall = (f) => fs.readFileSync(f, 'utf8').split('\n').filter((l) => l.trim()).reduce((s, l) => s + JSON.parse(l).wall_ms, 0) / 1000;
const head = o.head ? wall(o.head) : 0;
const units = o.unit.map(wall);
const slowest = units.length ? Math.max(...units) : 0;
let last = 0, lastEnd = 0;
for (const d of o.land) { const s = Date.parse(fs.readFileSync(path.join(d, 'start.txt'), 'utf8')), e = Date.parse(fs.readFileSync(path.join(d, 'end.txt'), 'utf8')); if (e > lastEnd) { lastEnd = e; last = (e - s) / 1000; } }
const check = Number(o.check || 0), mend = o.mend ? wall(o.mend) : 0;
const total = head + slowest + last + check + mend, r = (x) => Math.round(x * 10) / 10;
console.log(JSON.stringify({ head: r(head), slowest_unit: r(slowest), last_landing: r(last), whole_check: r(check), mending: r(mend), total_s: r(total) }));

var DONE
DONE
