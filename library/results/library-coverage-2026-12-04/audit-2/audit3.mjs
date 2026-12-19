// Audit 2, third pass: depth proxies, figures of backfill records against their cited files, status of backfill records, glossary.
import { readFileSync, readdirSync, statSync, existsSync } from 'node:fs';
import { join, basename, dirname } from 'node:path';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
const top = process.cwd().split("\\").join('/'); // run from the repository root
const C = await import('file:///' + top + '/tools/check-record.mjs');
const git = (...a) => execFileSync('git', ['-c', 'core.longpaths=true', '-c', 'core.quotepath=false', '-C', top, ...a], { encoding: 'utf8', maxBuffer: 1 << 28 });
const P = (...a) => console.log(...a);
const cut = (s, n) => { s = String(s || ''); return s.length > n ? s.slice(0, n) + '…' : s; };
const med = (xs) => { if (!xs.length) return 0; const s = [...xs].sort((a, b) => a - b); return s[Math.floor(s.length / 2)]; };
const jdir = join(top, 'library', 'journal');
const recs = [];
for (const d of readdirSync(jdir).sort()) for (const f of readdirSync(join(jdir, d)).sort()) {
  if (!f.endsWith('.jsonl')) continue;
  for (const line of readFileSync(join(jdir, d, f), 'utf8').split(/\r?\n/)) { if (!line.trim()) continue; try { const o = JSON.parse(line); for (const k of ['evidence', 'see', 'handles', 'footprint', 'supersedes']) if (k in o && !Array.isArray(o[k])) o[k] = o[k] ? [String(o[k])] : []; recs.push({ o, line, folder: d }); } catch {} }
}
const sup = new Set(recs.flatMap((r) => r.o.supersedes || []));
const cur = recs.filter((r) => !sup.has(r.o.id));
const tracked = git('ls-files', '-z').split('\0').filter(Boolean);
const untracked = git('ls-files', '-z', '--others', '--exclude-standard').split('\0').filter(Boolean);
const nameCount = new Map(); for (const f of [...tracked, ...untracked]) { const b = basename(f).toLowerCase(); nameCount.set(b, (nameCount.get(b) || 0) + 1); }
const hay = cur.map((r) => ({ r, all: C.expand(r.line).toLowerCase().replace(/\\\\/g, '/') }));
const esc = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
function naming(f) {
  const p = f.toLowerCase(), b = basename(p), two = basename(dirname(p)) + '/' + b;
  const reP = new RegExp('(^|[^a-z0-9_./-])' + esc(p)), reTwo = new RegExp('(^|[^a-z0-9_.-])' + esc(two)), reB = new RegExp('(^|[^a-z0-9_.-])' + esc(b));
  const uniq = (nameCount.get(b) || 0) === 1;
  return hay.filter((h) => reP.test(h.all) || reTwo.test(h.all) || (uniq && reB.test(h.all))).map((h) => h.r);
}
// figures: a number with a unit
const FIG = /(\d[\d.,]*\d|\d)\s?(%|percent|M\b|K\b|B\b|ms\b|GB\b|MB\b|KB\b|tokens\b|s\b|x\b|times\b|hours?\b|min(?:utes)?\b)/g;
const figs = (t) => { const s = new Set(); for (const m of String(t).matchAll(FIG)) { let n = m[1].replace(/,(?=\d{3}\b)/g, '').replace(/[.,]$/, ''); let u = m[2].toLowerCase().replace(/^percent$/, '%').replace(/^hours?$/, 'h').replace(/^min(utes)?$/, 'min'); s.add(n + u); } return s; };
// ---- 1. depth proxies over the work-result documents
const since = '2026-11-18';
const added = new Set(git('log', `--since=${since}`, '--no-merges', '--diff-filter=A', '--name-only', '--format=').split(/\r?\n/).filter(Boolean));
for (const f of untracked) added.add(f);
const docs = [...added].filter((f) => C.isWorkResult(f) && existsSync(join(top, f))).sort();
const seen = new Map(); const rows = [];
for (const f of docs) {
  const text = readFileSync(join(top, f), 'utf8'); const h = createHash('sha256').update(text).digest('hex');
  const nm = naming(f);
  if (seen.has(h)) { const row = seen.get(h); for (const r of nm) row.nm.set(r.o.id, r); continue; }
  const row = { f, size: text.length, sections: (text.match(/^##\s/gm) || []).length, figs: figs(text), nm: new Map(nm.map((r) => [r.o.id, r])) };
  seen.set(h, row); rows.push(row);
}
const named = rows.filter((x) => x.nm.size);
const backOnly = named.filter((x) => [...x.nm.keys()].every((id) => /^lc\d-/.test(id)));
for (const [label, set] of [['all named documents', named], ['named only by the backfill', backOnly]]) {
  let fAll = 0, fHeld = 0; const shares = []; let sec = 0, rc = 0, bytes = 0, claimBytes = 0;
  for (const x of set) {
    const recFigs = new Set(); for (const r of x.nm.values()) { for (const g of figs((r.o.claim || '') + ' ' + (r.o.note || ''))) recFigs.add(g); claimBytes += (r.o.claim || '').length; }
    const held = [...x.figs].filter((g) => recFigs.has(g)).length; fAll += x.figs.size; fHeld += held; if (x.figs.size >= 5) shares.push(held / x.figs.size);
    sec += x.sections; rc += x.nm.size; bytes += x.size;
  }
  P(`== 1. ${label}: ${set.length} documents, ${Math.round(bytes / 1024)} KB, ${sec} second-level sections (median ${med(set.map((x) => x.sections))} a document), naming records ${rc} (median ${med(set.map((x) => x.nm.size))}); documents with more sections than naming records: ${set.filter((x) => x.sections > x.nm.size).length}; with at least 5 sections and 1 record: ${set.filter((x) => x.sections >= 5 && x.nm.size === 1).length}`);
  P(`   figures with a unit in the documents: ${fAll} distinct per document in all; held in a naming record's claim or note: ${fHeld} (${Math.round(1000 * fHeld / fAll) / 10} %); median share per document (5 figures or more): ${Math.round(1000 * med(shares)) / 10} % over ${shares.length} documents; documents where the records hold none of the figures: ${set.filter((x) => x.figs.size >= 5 && ![...x.nm.values()].some((r) => [...figs((r.o.claim || '') + ' ' + (r.o.note || ''))].some((g) => x.figs.has(g)))).length}`);
}
// ---- 2. the backfill's figures against the files its records cite
const lc = cur.filter((r) => /^lc\d-/.test(r.o.id));
const fileText = new Map();
const readEv = (e) => { const p = C.expand(String(e)).split('#')[0].trim().split(/[,;\s(]/)[0].replace(/\\/g, '/'); if (!p || !/[./]/.test(p)) return null; if (!fileText.has(p)) { let t = null; try { if (statSync(join(top, p)).isFile()) t = readFileSync(join(top, p), 'utf8'); } catch {} fileText.set(p, t); } return fileText.get(p); };
let checked = 0, noFile = 0, figN = 0, figMiss = 0; const bad = [];
for (const r of lc) {
  const texts = (r.o.evidence || []).map(readEv).filter((t) => t != null);
  if (!texts.length) { noFile++; continue; }
  checked++;
  const docFigs = new Set(); for (const t of texts) for (const g of figs(t)) docFigs.add(g);
  const plain = texts.join('\n').replace(/,(?=\d{3}\b)/g, '');
  const miss = [];
  for (const g of figs(r.o.claim || '')) { figN++; const num = g.match(/^[\d.]+/)[0]; if (docFigs.has(g)) continue; if (new RegExp('(^|[^\\d.])' + esc(num) + '([^\\d]|$)').test(plain)) continue; figMiss++; miss.push(g); }
  if (miss.length) bad.push({ id: r.o.id, miss, ev: (r.o.evidence || [])[0] });
}
P(`== 2. backfill records: ${lc.length}; with a readable cited file ${checked}, without ${noFile}; figures in their claims ${figN}; figures whose number is nowhere in the cited files ${figMiss} in ${bad.length} records`);
for (const b of bad.slice(0, 16)) P(`   ${b.id}: ${b.miss.slice(0, 5).join(', ')}  [${cut(b.ev, 80)}]`);
// ---- 3. status of backfill records against the kind of document cited
const designDoc = /(HYPOTHESIS|DESIGN|PLAN|PROPOSAL|ARCH)[^/]*\.md/i;
const st = lc.filter((r) => ['measured', 'observed'].includes(r.o.status) && (r.o.evidence || []).length && (r.o.evidence || []).every((e) => designDoc.test(String(e))));
P(`== 3. backfill records marked measured or observed whose every cited file is a hypothesis, design or plan: ${st.length} (measured ${st.filter((r) => r.o.status === 'measured').length})`);
for (const r of st.filter((r) => r.o.status === 'measured').slice(0, 5)) P(`   ${r.o.id} [${r.o.status}] ${cut(r.o.claim, 230)}  [${cut((r.o.evidence || [])[0], 70)}]`);
const evDate = lc.filter((r) => r.o.date < '2026-12-04').length; P(`   backfill records dated before the day they were written: ${evDate} of ${lc.length}; by ${[...new Set(lc.map((r) => r.o.by))].join(',')}`);
// ---- 4. glossary
const gl = readFileSync(join(top, 'library/GLOSSARY.md'), 'utf8').toLowerCase();
const hc = new Map(); for (const r of cur.filter((r) => r.folder >= '2026-11-25')) for (const h of new Set((r.o.handles || []).map((x) => x.toLowerCase().trim()))) hc.set(h, (hc.get(h) || 0) + 1);
const topH = [...hc].filter(([h, c]) => c >= 6 && !/^\d/.test(h)).sort((a, b) => b[1] - a[1]);
P(`== 4. handles used by 6 or more records since 2026-11-25: ${topH.length}; not in the glossary: ${topH.filter(([h]) => !gl.includes(h)).map(([h, c]) => `${h}(${c})`).join(', ')}`);
// ---- 5. unlinked commits by unit-shaped subject
const subj = git('log', `--since=${since}`, '--no-merges', '--format=%s').split(/\r?\n/).filter(Boolean);
P(`== 5. commits since ${since}: ${subj.length}; subject starts with a unit name (mb-, fp-, l1-, l2-, S<n>., FX-, U-, par-, check-): ${subj.filter((s) => /^(mb|fp|l\d|FX|U|par|check)-|^S\d+\.\d/.test(s)).length}`);
