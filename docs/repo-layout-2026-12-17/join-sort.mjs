// The sort of 2026-12-19, step 3: join the readers' tables into one list and check that every set is covered once.
// node join-sort.mjs <sort folder> [--extract]     Read-only on the repository; writes SORTED.tsv (and, with --extract,
// in/second-<letter>.txt: for each document a first reading called a process paper, its headings and the lines that
// carry figures or verdicts, for a second reading).
import { readFileSync, writeFileSync, existsSync, statSync } from 'node:fs';
const dir = process.argv[2]; const EXTRACT = process.argv.includes('--extract');
const sets = new Map(); // id -> [paths]
for (const l of readFileSync(`${dir}/sets.tsv`, 'utf8').split('\n').slice(1).filter(Boolean)) { const [id, , p] = l.split('\t'); if (!sets.has(id)) sets.set(id, []); sets.get(id).push(p); }
const cls = new Map(readFileSync(`${dir}/to-read.tsv`, 'utf8').split('\n').slice(1).filter(Boolean).map((l) => { const [p, c, s] = l.split('\t'); return [p, { c, s: +s }]; }));
const WORD = { R: 'report of a result', D: 'data of a result', C: 'code', P: 'process paper', U: 'unsure' };
const asked = new Set(); // sets a second reading was asked about: every one must come back
for (const b of 'ABCDEFGH') { const f = `${dir}/in/second-${b}.txt`; if (existsSync(f) && !EXTRACT) for (const l of readFileSync(f, 'utf8').split('\n')) { const m = /^([A-H]\d{3}) \| /.exec(l); if (m) asked.add(m[1]); } }
const got = new Map(); const problems = []; const second = new Map();
const read = (file, into, isSecond) => {
  const lines = readFileSync(file, 'utf8').split(/\r?\n/).filter((l) => l.trim());
  if (!/^DONE\b/.test(lines[lines.length - 1] || '')) problems.push(`${file.split('/').pop()}: no DONE line last`);
  for (const l of lines) { if (/^DONE\b/.test(l)) continue; const [a, letter, ...rest] = l.split('\t'); const m = /^([A-H])(\d{3})(?:\s*[-–]\s*[A-H]?(\d{3}))?$/.exec((a || '').trim());
    if (!m || !WORD[(letter || '').trim()]) { problems.push(`${file.split('/').pop()}: unreadable row: ${l.slice(0, 80)}`); continue; }
    for (let i = +m[2]; i <= +(m[3] || m[2]); i++) { const id = m[1] + String(i).padStart(3, '0'); if (!sets.has(id)) { problems.push(`${id}: not a set`); continue; }
      if (into.has(id) && !isSecond) problems.push(`${id}: twice`); into.set(id, { letter: letter.trim(), why: rest.join(' ').trim() }); } } };
for (const b of 'ABCDEFGH') { const f = `${dir}/batch-${b}.tsv`; if (existsSync(f)) read(f, got, false); else problems.push(`batch ${b}: no table`); }
for (const n of '12345678') { const g = `${dir}/second-${n}.tsv`; if (existsSync(g)) read(g, second, true); }
for (const id of sets.keys()) if (!got.has(id)) problems.push(`${id}: no row`);
if (second.size) for (const id of asked) if (!second.has(id)) problems.push(`${id}: asked of the second reading, no row`);
for (const id of second.keys()) if (asked.size && !asked.has(id)) problems.push(`${id}: second reading gave a row for a set it was not asked about`);
let changed = 0; for (const [id, v] of second) { if (asked.size && !asked.has(id)) continue; const first = got.get(id); if (first && first.letter !== v.letter) changed++; if (first) got.set(id, { letter: v.letter, why: v.why + (first.letter !== v.letter ? ` (first reading: ${first.letter})` : ''), second: true }); }
const out = ['path\tkind\tset\tlist\twhat it is']; const tally = {}; const mb = (x) => (x / 1048576).toFixed(1);
for (const [id, paths] of sets) { const v = got.get(id) || { letter: 'U', why: 'no row from the reader' }; for (const p of paths) { out.push(`${p}\t${WORD[v.letter]}\t${id}\t${cls.get(p).c}\t${v.why}`); const k = id[0] + v.letter; (tally[k] = tally[k] || { n: 0, s: 0 }).n++; tally[k].s += cls.get(p).s; } }
for (const l of readFileSync(`${dir}/copies.tsv`, 'utf8').split('\n').slice(1).filter(Boolean)) { const [p, c, twin] = l.split('\t'); out.push(`${p}\tcopy\t-\t${c}\tthe same bytes are at ${twin}`); }
writeFileSync(`${dir}/SORTED.tsv`, out.join('\n') + '\n');
console.log(`sets ${sets.size}; rows read ${got.size}; second readings ${second.size} (letter changed in ${changed}); problems ${problems.length}`); for (const p of problems.slice(0, 25)) console.log('   !', p);
console.log('files by batch and kind (files, MB):'); console.log('batch      R            D            C            P           U');
const tot = {}; for (const b of 'ABCDEFGH') console.log('  ' + b + '   ' + 'RDCPU'.split('').map((k) => { const t = tally[b + k] || { n: 0, s: 0 }; (tot[k] = tot[k] || { n: 0, s: 0 }).n += t.n; tot[k].s += t.s; return (String(t.n).padStart(4) + ' ' + mb(t.s).padStart(5)).padEnd(13); }).join(''));
console.log('  all ' + 'RDCPU'.split('').map((k) => (String(tot[k].n).padStart(4) + ' ' + mb(tot[k].s).padStart(5)).padEnd(13)).join(''));
if (EXTRACT) {
  const DOCX = /\.(md|txt|html?)$/i; const FIG = /(\d[\d.,]*\s?(%|M\b|K\b|k\b|MB\b|GB\b|ms\b|s\b|min\b|tokens|files|tests|cases|runs|times)|\b\d+ of \d+|\[m\]|measured|verdict|passed|failed|\bholds?\b|refuted|confirmed|contradict)/i;
  const ext = (p, n) => { let t; try { if (statSync(p).size > 600000) return '(large file, not extracted)'; t = readFileSync(p, 'utf8'); } catch { return '(unreadable)'; } if (/\.html?$/i.test(p)) t = t.replace(/<script[\s\S]*?<\/script>|<style[\s\S]*?<\/style>/gi, ' ').replace(/<[^>]+>/g, '\n');
    const lines = t.split(/\r?\n/).map((l) => l.replace(/\s+/g, ' ').trim()).filter(Boolean); const heads = lines.filter((l) => /^#{1,3} /.test(l)).slice(0, 7).map((l) => l.slice(0, 90)); const figs = lines.filter((l) => !/^#/.test(l) && FIG.test(l)).slice(0, 9).map((l) => l.slice(0, 170));
    return (`lines ${lines.length}; headings: ${heads.join(' / ') || 'none'}; lines with figures or verdicts (${lines.filter((l) => FIG.test(l)).length} in all): ${figs.join(' || ') || 'none'}`).slice(0, n); };
  let nAll = 0; const sizes = [];
  for (const b of 'ABCDEFGH') { const ids = [...sets.keys()].filter((id) => id[0] === b && got.get(id) && got.get(id).letter === 'P' && DOCX.test(sets.get(id)[0])); nAll += ids.length;
    const render = (n) => [`# Batch ${b}, second reading: ${ids.length} sets that the first reading called process papers. For each: the first reading's words, then more of the file.`].concat(ids.map((id) => { const ps = sets.get(id); return `${id} | ${ps.length} file${ps.length > 1 ? 's' : ''} | ${ps[0]} | first reading: ${got.get(id).why.slice(0, 110)} | ${ext(ps[0], n)}` + (ps.length > 1 ? ` | last file ${ps[ps.length - 1].split('/').pop()}: ${ext(ps[ps.length - 1], Math.round(n / 2))}` : ''); })).join('\n') + '\n';
    let n = 1100, text = render(n); while (Buffer.byteLength(text) > 90000 && n > 300) { n = Math.round(n * 0.8); text = render(n); }
    writeFileSync(`${dir}/in/second-${b}.txt`, text); sizes.push(`${b}: ${ids.length} sets, ${Math.round(Buffer.byteLength(text) / 1024)} KB (${n} chars each)`); }
  console.log(`second reading: ${nAll} document sets called process papers; ${sizes.join('; ')}`);
  const other = [...sets.keys()].filter((id) => got.get(id) && got.get(id).letter === 'P' && !DOCX.test(sets.get(id)[0])); const byx = {}; for (const id of other) { const e = (/\.([a-z0-9]+)$/i.exec(sets.get(id)[0]) || [, '-'])[1].toLowerCase(); byx[e] = (byx[e] || 0) + sets.get(id).length; }
  console.log('process papers that are not documents (kept as first read), files by type:', Object.entries(byx).sort((a, b) => b[1] - a[1]).map(([k, v]) => k + ' ' + v).join(', '));
}
