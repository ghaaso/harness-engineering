// Audit 2, second pass: rulings known from an independent list, handles, open tasks, kinds.
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
const top = process.cwd().split("\\").join('/'); // run from the repository root
const P = (...a) => console.log(...a);
const cut = (s, n) => { s = String(s || ''); return s.length > n ? s.slice(0, n) + '…' : s; };
const jdir = join(top, 'library', 'journal');
const recs = [];
for (const d of readdirSync(jdir).sort()) for (const f of readdirSync(join(jdir, d)).sort()) {
  if (!f.endsWith('.jsonl')) continue;
  for (const line of readFileSync(join(jdir, d, f), 'utf8').split(/\r?\n/)) { if (!line.trim()) continue; try { const o = JSON.parse(line); for (const k of ['evidence', 'see', 'handles', 'footprint', 'supersedes']) if (k in o && !Array.isArray(o[k])) o[k] = o[k] ? [String(o[k])] : []; recs.push({ o, line, folder: d, stem: f.slice(0, -6) }); } catch {} }
}
const sup = new Set(recs.flatMap((r) => r.o.supersedes || []));
const cur = recs.filter((r) => !sup.has(r.o.id) && !/^x\d+-/.test(r.o.id));
const pre = (r) => r.o.id.replace(/-\d+$/, '');
// 1. the owner's standing instructions, from the sessions' memory index (an independent list), each with words that
// its record would have to hold. all: every regex must match the whole line (any field), case-insensitive.
const T = [
  ['2026-11-24 proof of concept before build', [/proof.of.concept/i, /before/i]],
  ['2026-11-24 a brief carries his words in full', [/brief/i, /water|in full|unedited|his words/i]],
  ['2026-11-24 glance, not tables (monitor page)', [/glance/i]],
  ['2026-11-24 no procedural creep', [/procedural creep|creep/i]],
  ['2026-11-23 big picture, not per-helper figures', [/big picture|per-helper|lost him/i]],
  ['2026-11-25 hung job: fix obvious faults, hang watchdog', [/watchdog|hung/i]],
  ['2026-11-25 plateau means change the approach', [/plateau|22 sizes|limit is the signal/i]],
  ['2026-11-25 derive the architecture by a chain of reasoning', [/chain of reasoning|derive/i, /architecture|design/i]],
  ['2026-11-25 generalise: any repository, unseen repositories', [/unseen|not trained on|held.out|any repositor/i]],
  ['2026-11-25 read the material yourself (decks in full)', [/deck|material/i, /in full|himself|itself|yourself/i]],
  ['2026-11-25 graph of thoughts is the method', [/graph of thoughts/i]],
  ['2026-11-25 commit and push before limits', [/push/i, /commit/i]],
  ['2026-11-25 branch scheme (bilal/build)', [/bilal\/build/i]],
  ['2026-11-30 work from what he gives (pasted report)', [/pasted|re-read|re-check/i, /report|figures|sources/i]],
  ['2026-12-01 structural repairs, not case patches', [/if.statement|case patch|per case|structural/i, /repair|fix|patch|cause/i]],
  ['2026-12-01 name the field before a limit', [/field/i, /cannot be fixed|compilers|program analysis|before saying/i]],
  ['2026-12-01 keep the Rust build folders', [/target/i, /delete|keep|free space/i, /rust/i]],
  ['2026-12-01 speed-up from the work itself / stock Claude Code', [/stock|as shipped|work itself|start-up/i, /speed|gain/i]],
  ['2026-12-01 an estimate is not a test', [/estimate/i, /not a test|never .tested|called a test|simulation/i]],
  ['2026-12-01 never show unknown as fact (lying)', [/lying|unknown/i, /fact|guess/i]],
  ['2026-12-01 no self-made method to a same-model session', [/talking to himself|same model/i]],
  ['2026-12-01 first screen sparse, design skills by the table', [/report sheet|excel|overloaded|sparse/i]],
  ['2026-12-01 session tool first page: nine review points', [/nine points|draggable|scroll jump|narrower/i]],
  ['2026-12-01 Topaz licence deleted by a wildcard (mistake)', [/topaz|\.lic\b|licen[cs]e/i]],
  ['2026-12-02 teaching material as wide as the task', [/teaching/i, /scope|as wide|equal/i]],
  ['2026-11-30 Docker down: stale secrets socket', [/docker/i, /secret|socket|engine/i]],
  ['2026-11-20 plain wording, no movie titles', [/plain/i, /title|wording|catchy|movie/i]],
  ['2026-11-20 diagrams: pipelines, not flat boxes', [/flat boxes|pipeline/i, /diagram/i]],
  ['2026-11-20 a tree is nodes and lines (draw.io)', [/draw\.io|nodes and lines/i]],
  ['2026-11-25 owner track vs teammate (library is the teammate\'s)', [/teammate/i, /track|library|record book/i]],
];
P('== 1. standing instructions of the owner (from the memory index) against the records: matches | rulings among them | newest ids');
let found = 0, asRuling = 0;
for (const [name, res] of T) {
  const hits = cur.filter((r) => res.every((re) => re.test(r.line)));
  const rul = hits.filter((r) => r.o.kind === 'ruling' || r.o.status === 'owner');
  if (hits.length) found++; if (rul.length) asRuling++;
  const show = (rul.length ? rul : hits).sort((a, b) => (a.o.date < b.o.date ? 1 : -1)).slice(0, 3).map((r) => `${r.o.id}(${r.o.kind},${r.o.date.slice(5)})`).join(' ');
  P(`  ${name}: ${hits.length} | ${rul.length} | ${show}`);
}
P(`  any record: ${found} of ${T.length}; an owner's ruling: ${asRuling} of ${T.length}`);
// 2. handles by writer since 2026-11-25
const late = cur.filter((r) => r.folder >= '2026-11-25');
const bw = new Map(); for (const r of late) { const e = bw.get(pre(r)) || [0, 0]; e[0]++; if (!(r.o.handles || []).length) e[1]++; bw.set(pre(r), e); }
P('== 2. records without handles, by writer, from 2026-11-25: ' + [...bw].map(([k, e]) => `${k} ${e[1]}/${e[0]}`).join(' ; '));
// 3. open tasks
const opens = recs.filter((r) => r.o.kind === 'open' && !/^x\d+-/.test(r.o.id));
const seeAll = new Map(); for (const r of recs) for (const s of r.o.see || []) { if (!seeAll.has(s)) seeAll.set(s, []); seeAll.get(s).push(r.o.id); }
const oc = opens.filter((r) => !sup.has(r.o.id) && !/^\s*proposed correction of/i.test(r.o.claim));
const byMonth = new Map(); for (const r of oc) { const k = r.o.date.slice(0, 10) < '2026-11-25' ? 'before 11-25' : 'from 11-25'; byMonth.set(k, (byMonth.get(k) || 0) + 1); }
P(`== 3. open-task records of sessions: ${opens.length}; superseded (closed) ${opens.filter((r) => sup.has(r.o.id)).length}; current and not a proposal ${oc.length} (${[...byMonth].map(([k, v]) => k + ': ' + v).join(', ')}); of the current, named in a later record's see: ${oc.filter((r) => (seeAll.get(r.o.id) || []).length).length}`);
const next = recs.find((r) => r.o.id === 'r57-0533'); if (next) P(`  NEXT r57-0533: date ${next.o.date}, superseded ${sup.has('r57-0533')}, named in see by ${(seeAll.get('r57-0533') || []).join(',') || 'none'}`);
const nx = recs.filter((r) => /"next"/i.test(JSON.stringify(r.o.handles || [])) || /^next\b/i.test(r.o.claim || '')).sort((a, b) => (a.o.date < b.o.date ? 1 : -1)).slice(0, 5);
P('  newest records with a handle "next": ' + nx.map((r) => `${r.o.id}(${r.o.kind},${r.o.date})`).join(' '));
// 4. kind "result" by status, and what the newest records are
const res = cur.filter((r) => r.o.kind === 'result'); const rs = new Map(); for (const r of res) { const k = (r.folder >= '2026-11-25' ? 'late ' : 'early ') + r.o.status; rs.set(k, (rs.get(k) || 0) + 1); }
P('== 4. kind result by status: ' + [...rs].map(([k, v]) => k + ':' + v).join(' ; '));
const byDay = new Map(); for (const r of recs.filter((r) => !/^x\d+-/.test(r.o.id))) { const e = byDay.get(r.folder) || new Map(); e.set(pre(r), (e.get(pre(r)) || 0) + 1); byDay.set(r.folder, e); }
P('== 5. session records by folder and writer: ' + [...byDay].filter(([d]) => d >= '2026-11-24').map(([d, e]) => `${d.slice(5)}: ${[...e].map(([k, v]) => k + ' ' + v).join(', ')}`).join(' | '));
// 6. rulings since 2026-11-24 that the board holds only as a number: how long are they, do they have "when"
const rl = cur.filter((r) => r.o.kind === 'ruling' && r.o.date >= '2026-11-24');
P(`== 6. rulings dated from 2026-11-24: ${rl.length}; with "when" ${rl.filter((r) => r.o.when).length}; with handles ${rl.filter((r) => (r.o.handles || []).length).length}; claims total ${Math.round(rl.reduce((a, r) => a + r.o.claim.length, 0) / 1024)} KB`);
// 7. string-typed list fields
P('== 7. list field written as a string: ' + recs.filter((r) => ['evidence', 'see', 'handles', 'footprint', 'supersedes'].some((k) => { try { const o = JSON.parse(r.line); return k in o && !Array.isArray(o[k]); } catch { return false; } })).map((r) => r.o.id).join(' '));
