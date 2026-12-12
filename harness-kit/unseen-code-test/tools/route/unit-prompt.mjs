// unit-prompt.mjs: the prompt of one unit, from the request, the head's plan and the unit's group.
import fs from 'node:fs';
if (process.argv[2] === undefined || process.argv[2] === '--help') {
  console.log(`usage: node unit-prompt.mjs <PLAN.json> <UNITS.json> <unit id> <request file> <out prompt file>
  PLAN.json   the head's plan (tools/split/validate-plan.mjs form: places, entries, leans)
  UNITS.json  { "units": [ { "id": "u1", "title": "...", "places": ["p1","p4",...], "write_set": ["src/a/**", ...], "brief": "..." } ] }
              Each place of the plan is in exactly one unit. tools/formula/count-plan.mjs gives the group SIZES (floor 45
              counted places), not their members: you list the members, keeping each group's places together as the
              count showed; this tool checks that every place is in one unit and says so if not.
  request file  the job's request.md from tools/run/prepare.mjs (the unit gets it word for word, with its run note)
  Writes the prompt: the request, the unit's places, its borders (places of other units that its places lean on, and
  who leans on them), and the plan's entries that touch the unit, exactly as the head wrote them. Needs node only.`);
  process.exit(0);
}
const [planF, unitsF, u, reqF, out] = process.argv.slice(2);
if (!out) { console.error('FAULT: five arguments are needed'); process.exit(1); }
const plan = JSON.parse(fs.readFileSync(planF, 'utf8')), U = JSON.parse(fs.readFileSync(unitsF, 'utf8'));
const x = U.units.find((y) => y.id === u);
if (!x) { console.error(`FAULT: no unit ${u}`); process.exit(1); }
const owner = new Map(); const bad = [];
for (const y of U.units) for (const p of y.places) { if (owner.has(p)) bad.push(`${p} is in ${owner.get(p)} and ${y.id}`); owner.set(p, y.id); }
for (const p of plan.places) if (!owner.has(p.id)) bad.push(`${p.id} is in no unit`);
if (bad.length) { console.error('FAULT: ' + bad.slice(0, 10).join('; ')); process.exit(1); }
const P = new Map(plan.places.map((p) => [p.id, p]));
const line = (p) => `- ${p.id}: ${p.action} ${p.file} :: ${p.name} (${p.kind})`;
const mine = new Set(x.places);
const borders = [];
for (const p of plan.places) for (const l of p.leans || []) {
  if (mine.has(p.id) && !mine.has(l.on)) borders.push(`- ${p.id} reads the ${l.what} of ${l.on} (${P.get(l.on).file} :: ${P.get(l.on).name}), in unit ${owner.get(l.on)}`);
  if (!mine.has(p.id) && mine.has(l.on)) borders.push(`- ${p.id} (${P.get(p.id).file} :: ${P.get(p.id).name}, unit ${owner.get(p.id)}) reads the ${l.what} of ${l.on}, which is yours`);
}
const entries = plan.entries.filter((e) => [...(e.fixes || []), ...(e.readers || [])].some((q) => mine.has(q)));
const others = U.units.filter((y) => y.id !== u).map((y) => `${y.id}: ${y.title}`).join('; ');
const t = `${fs.readFileSync(reqF, 'utf8').replace(/\n*$/, '\n')}
How this change is being done: several sessions work side by side, each in its own copy of this folder, each on one
piece; their results are joined afterwards and the whole test command is run once on the joined result. A head session
has planned the places and fixed what crosses between pieces (the entries below).

YOUR PIECE: unit ${u}, "${x.title}" (${x.places.length} places). The other units: ${others}.
${x.brief || ''}

You may write only these paths: ${(x.write_set || []).join(', ')}
Do not change any other file: the other units rely on them as they are. If an entry below is wrong, write what and why in
UNIT-NOTES.md at the top of this folder and work around it inside your own paths.

The plan's entries that touch your piece (fixed by the head; use them exactly as written):
${entries.map((e) => `- ${e.id} (${e.kind}): ${e.text}`).join('\n') || '(none)'}

Your borders (what crosses to other units):
${borders.join('\n') || '(none)'}

Your places (the head's plan; private helpers may be split or merged as you see fit):
${x.places.map((p) => line(P.get(p))).join('\n')}

Write, build and test your own piece until it works, running commands through the container command given above. The
whole test command may not pass in your copy alone, since the other pieces are not in it; your piece is done when the
tests that reach it pass and nothing outside your paths is changed.
End with one line: UNIT DONE ${u}.
`;
fs.writeFileSync(out, t);
console.log(`${u}: ${x.places.length} places, ${entries.length} entries, ${borders.length} border lines, ${t.length} characters -> ${out}`);

var DONE
DONE
