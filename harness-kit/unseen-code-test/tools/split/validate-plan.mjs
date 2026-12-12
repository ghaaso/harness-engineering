// validate-plan.mjs (copied from the cut run; the checks are unchanged, only a usage message for no argument or --help is added): checks that a head's PLAN.json is in the fixed form a program can count.
// usage: node validate-plan.mjs PLAN.json   -> "OK <places> places, <leans> leans, <entries> entries" or the faults, exit 1
import fs from 'node:fs';
if (process.argv[2] === undefined || process.argv[2] === '--help') { console.log('usage: node validate-plan.mjs PLAN.json   (checks that a head\x27s PLAN.json is in the fixed form; prints OK <places> places, <leans> leans, <entries> entries, or the faults and exits 1)'); process.exit(0); }
const f = process.argv[2];
const bad = [];
let p;
try { p = JSON.parse(fs.readFileSync(f, 'utf8')); } catch (e) { console.log('FAULT: not readable JSON: ' + e.message); process.exit(1); }
const PK = new Set(['function', 'method', 'class', 'type', 'constant', 'binding', 'config', 'module']);
const PA = new Set(['create', 'change', 'move', 'delete']);
const EK = new Set(['outline', 'shape', 'reserved-name', 'list', 'convention', 'order', 'forwarding', 'rewrite']);
if (!Array.isArray(p.places) || !p.places.length) bad.push('places: a non-empty array is needed');
if (!Array.isArray(p.entries)) bad.push('entries: an array is needed (it may be empty)');
const ids = new Set(), eids = new Set();
let leans = 0;
for (const x of p.places || []) {
  if (!x || typeof x.id !== 'string') { bad.push('a place without a string id'); continue; }
  if (ids.has(x.id)) bad.push(`place ${x.id}: id used twice`); ids.add(x.id);
  if (typeof x.file !== 'string' || !x.file) bad.push(`place ${x.id}: file missing`);
  if (typeof x.name !== 'string' || !x.name) bad.push(`place ${x.id}: name missing`);
  if (!PK.has(x.kind)) bad.push(`place ${x.id}: kind must be one of ${[...PK].join(', ')}`);
  if (!PA.has(x.action)) bad.push(`place ${x.id}: action must be one of ${[...PA].join(', ')}`);
  if (x.leans !== undefined && !Array.isArray(x.leans)) bad.push(`place ${x.id}: leans must be an array`);
}
for (const e of p.entries || []) {
  if (!e || typeof e.id !== 'string') { bad.push('an entry without a string id'); continue; }
  if (eids.has(e.id) || ids.has(e.id)) bad.push(`entry ${e.id}: id used twice`); eids.add(e.id);
  if (!EK.has(e.kind)) bad.push(`entry ${e.id}: kind must be one of ${[...EK].join(', ')}`);
  if (typeof e.text !== 'string' || !e.text.trim()) bad.push(`entry ${e.id}: text missing`);
  for (const k of ['fixes', 'readers']) { if (!Array.isArray(e[k])) { bad.push(`entry ${e.id}: ${k} must be an array`); continue; }
    for (const q of e[k]) if (!ids.has(q)) bad.push(`entry ${e.id}: ${k} names ${q}, which is not a place`); }
}
const fixed = new Set(); for (const e of p.entries || []) for (const q of e.fixes || []) fixed.add(q);
for (const x of p.places || []) for (const l of x.leans || []) {
  leans++;
  if (!l || !ids.has(l.on)) { bad.push(`place ${x.id}: a lean on ${l && l.on}, which is not a place`); continue; }
  if (l.on === x.id) bad.push(`place ${x.id}: a lean on itself`);
  if (l.what !== 'outline' && l.what !== 'inside') bad.push(`place ${x.id}: lean on ${l.on}: what must be outline or inside`);
  if (l.doubt !== undefined && typeof l.doubt !== 'boolean') bad.push(`place ${x.id}: lean on ${l.on}: doubt must be true or false`);
  if (l.what === 'outline' && !fixed.has(l.on)) bad.push(`place ${x.id}: reads the outline of ${l.on}, but no entry fixes ${l.on}`);
}
for (const x of p.places || []) if (x.rewrite !== undefined && x.rewrite !== null) {
  const e = (p.entries || []).find((y) => y.id === x.rewrite);
  if (!e || e.kind !== 'rewrite') bad.push(`place ${x.id}: rewrite ${x.rewrite} is not an entry of kind rewrite`);
}
if (bad.length) { console.log(bad.slice(0, 60).join('\n') + (bad.length > 60 ? `\n... and ${bad.length - 60} more` : '') + `\nFAULTS ${bad.length}`); process.exit(1); }
console.log(`OK ${ids.size} places, ${leans} leans, ${eids.size} entries`);

var DONE
DONE
