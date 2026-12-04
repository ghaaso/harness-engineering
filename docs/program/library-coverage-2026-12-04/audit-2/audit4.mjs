// Audit 2, fourth pass: quotes of backfill rulings against their cited files; backfill claims against the retracted statements.
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
const top = process.cwd().split("\\").join('/'); // run from the repository root
const C = await import('file:///' + top + '/tools/check-record.mjs');
const P = (...a) => console.log(...a);
const cut = (s, n) => { s = String(s || ''); return s.length > n ? s.slice(0, n) + '…' : s; };
const jdir = join(top, 'library', 'journal');
const recs = [];
for (const d of readdirSync(jdir).sort()) for (const f of readdirSync(join(jdir, d)).sort()) {
  if (!f.endsWith('.jsonl')) continue;
  for (const line of readFileSync(join(jdir, d, f), 'utf8').split(/\r?\n/)) { if (!line.trim()) continue; try { const o = JSON.parse(line); for (const k of ['evidence', 'see', 'handles', 'supersedes']) if (k in o && !Array.isArray(o[k])) o[k] = o[k] ? [String(o[k])] : []; recs.push({ o, folder: d }); } catch {} }
}
const sup = new Set(recs.flatMap((r) => r.o.supersedes || []));
const cur = recs.filter((r) => !sup.has(r.o.id));
const norm = (s) => String(s).toLowerCase().replace(/[\u2018\u2019]/g, "'").replace(/[\u201c\u201d]/g, '"').replace(/[*_`>]/g, '').replace(/\s+/g, ' ').trim();
const fileOf = (e) => { const p = C.expand(String(e)).split('#')[0].trim().split(/[,;\s(]/)[0].replace(/\\/g, '/'); try { if (statSync(join(top, p)).isFile()) return readFileSync(join(top, p), 'utf8'); } catch {} return null; };
// 1. quotes
const withQuote = cur.filter((r) => /^lc\d-/.test(r.o.id) && r.o.quote);
P(`== 1. backfill records with a quote: ${withQuote.length}`);
for (const r of withQuote) {
  const texts = (r.o.evidence || []).map(fileOf).filter(Boolean).map(norm);
  const qn = norm(r.o.quote).replace(/^["']|["']$/g, '');
  const whole = texts.some((t) => t.includes(qn));
  const pieces = qn.split(/\s*(?:\.\.\.|…|\[[^\]]*\])\s*/).filter((x) => x.length > 12);
  const part = pieces.length && pieces.every((pc) => texts.some((t) => t.includes(pc)));
  const first8 = qn.split(' ').slice(0, 8).join(' ');
  P(`   ${r.o.id} ${r.o.kind}: ${whole ? 'verbatim in the cited file' : part ? 'in the cited file in pieces' : texts.some((t) => t.includes(first8)) ? 'starts as in the file, then differs' : 'NOT in the cited file'} | ${cut(r.o.quote, 110)}`);
}
// 2. retracted statements
const ret = readFileSync(join(top, 'research-tree/build/RETRACTED-2026-12-02.md'), 'utf8');
const FIG = /(\d[\d.,]*\d|\d)\s?(%|M\b|K\b|ms\b|s\b|x\b|times\b|min\b)/g;
const figs = (t) => { const s = new Set(); for (const m of String(t).matchAll(FIG)) s.add(m[1].replace(/,(?=\d{3}\b)/g, '') + m[2].toLowerCase()); return s; };
const rf = figs(ret);
const sess = cur.filter((r) => !/^x\d+-/.test(r.o.id) && r.folder >= '2026-11-30');
const cand = [];
for (const r of sess) {
  const f = [...figs(r.o.claim || '')]; if (f.length < 3) continue;
  const inRet = f.filter((g) => rf.has(g));
  if (inRet.length >= 3 && inRet.length / f.length >= 0.6) cand.push({ r, inRet, n: f.length, says: /withdr|retract|reject|wrong|superseded|not a test|estimate|taken out|no longer/i.test(r.o.claim + ' ' + (r.o.note || '')) });
}
P(`== 2. records since 2026-11-30 whose figures are mostly figures of the retracted statements: ${cand.length}; of them not saying so in claim or note: ${cand.filter((c) => !c.says).length}`);
for (const c of cand) P(`   ${c.r.o.id} [${c.r.o.kind},${c.r.o.status}] ${c.says ? 'says so' : 'SILENT'} ${c.inRet.length}/${c.n}: ${cut(c.r.o.claim, 330)}`);
P('   records that cite the retracted file: ' + cur.filter((r) => (r.o.evidence || []).some((e) => /RETRACTED-2026-12-02/.test(e))).map((r) => `${r.o.id}(${r.o.kind})`).join(' '));
P('   records that cite KIT-SPEED-STATE.md: ' + cur.filter((r) => (r.o.evidence || []).some((e) => /KIT-SPEED-STATE/.test(e))).map((r) => `${r.o.id}(${r.o.kind},${r.o.status})`).join(' '));
