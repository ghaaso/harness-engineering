// Checks CARRY-OVER.md: every decision heading of the four earlier designs has a row; every row of the six readers'
// lists is placed exactly once; counts the rows by code. Reads only; writes CARRY-CHECK.txt beside the table.
// usage (from the repository root): node research-tree/build/units/kit-final/carry-check.mjs
import fs from 'node:fs'; import path from 'node:path';
const ROOT = process.cwd(), U = path.join(ROOT, 'research-tree/build/units/kit-final');
const H = 'docs/program/hypotheses/';
const DESIGNS = ['KIT-REDESIGN-HYPOTHESIS-2026-12-08.md', 'KIT-FINAL-HYPOTHESIS-2026-12-10.md', 'KIT-POSITIONS-HYPOTHESIS-2026-12-10.md', 'KIT-POSITIONS-RECHECK-2026-12-10.md'];
const out = []; let bad = 0; const say = (s) => out.push(s);
const co = fs.readFileSync(path.join(U, 'CARRY-OVER.md'), 'utf8').split(/\r?\n/);
// part 1
const rows = []; for (const l of co) { const m = /^\| (D(\d+)([a-z]?)) \| (.*?) \| ([KNRIOS]) \| /.exec(l); if (m) rows.push({ id: m[1], d: +m[2], sub: m[3], code: m[5] }); }
const ids = new Set(); for (const r of rows) { if (ids.has(r.id)) { say(`DUPLICATE ROW ${r.id}`); bad++; } ids.add(r.id); }
say('# Check of CARRY-OVER.md (made by carry-check.mjs)'); say('');
say('## Part 1: decision headings of the earlier designs'); say('');
let heads = 0, missing = 0;
for (const f of DESIGNS) { const t = fs.readFileSync(path.join(ROOT, H, f), 'utf8').split(/\r?\n/); const ds = [];
  for (const l of t) { const m = /^### D(\d+)\./.exec(l); if (m) ds.push(+m[1]); }
  const miss = ds.filter((d) => !rows.some((r) => r.d === d && r.sub === '')); heads += ds.length; missing += miss.length; bad += miss.length;
  say(`${f}: ${ds.length} decision headings (D${Math.min(...ds)} to D${Math.max(...ds)}); with a row of their own: ${ds.length - miss.length}; missing: ${miss.length ? miss.map((d) => 'D' + d).join(', ') : 'none'}`); }
say(''); say(`Decision headings in all: ${heads}; without a row: ${missing}.`);
const NAMES = { K: 'kept', N: 'kept under another name', R: 'replaced on a stated ground', I: 'missing, put back', O: 'stays out, on a measurement', S: 'a switch that stays off' };
const cnt = {}; for (const r of rows) cnt[r.code] = (cnt[r.code] || 0) + 1;
say(''); say(`Rows in part 1 (decisions and their mechanisms): ${rows.length}`);
for (const k of 'KNRIOS') say(`  ${k} ${NAMES[k]}: ${cnt[k] || 0}`);
say(`  already in (K + N): ${(cnt.K || 0) + (cnt.N || 0)}; replaced on a stated ground: ${cnt.R || 0}; lost unseen (I + O + S): ${(cnt.I || 0) + (cnt.O || 0) + (cnt.S || 0)}, of them put back ${cnt.I || 0}`);
const strays = rows.filter((r) => r.d < 110 || r.d > 173); if (strays.length) { say('ROWS OUTSIDE D110 TO D173: ' + strays.map((r) => r.id).join(', ')); bad++; }
// the 558 blocks of the 10 December design, by the decision each hangs on
try { const bl = fs.readFileSync(path.join(U, 'design/BLOCKS.jsonl'), 'utf8').split(/\r?\n/).filter(Boolean).map((l) => JSON.parse(l));
  const st = {}; for (const b of bl) st[b.state] = (st[b.state] || 0) + 1; say(''); say(`Blocks of the 10 December design: ${bl.length} (${Object.entries(st).map(([k, v]) => `${k} ${v}`).join(', ')})`);
  const by = {}; let noRow = 0; for (const b of bl) { if (b.state !== 'used') continue; for (const d of String(b.decision || '').match(/D\d+/g) || ['none']) { by[d] = (by[d] || 0) + 1; if (d !== 'none' && !ids.has(d)) noRow++; } }
  say('Used blocks by the decision they hang on, with the codes of that decision\'s rows:');
  for (const d of Object.keys(by).sort()) say(`  ${d}: ${by[d]} blocks; rows ${rows.filter((r) => 'D' + r.d === d).map((r) => r.id + ' ' + r.code).join(', ') || 'NONE'}`);
  say(`Used blocks whose decision has no row: ${noRow}`); bad += noRow;
} catch (e) { say('BLOCKS.jsonl not read: ' + e.message); }
// part 2
say(''); say('## Part 2: rows of the six readers\' lists'); say('');
const TR = { a: 'a-record-book.md', b: 'b-session-tree.md', c: 'c-locating.md', d: 'd-first-kit.md', e: 'e-kit-before-redo.md', f: 'f-time-and-tokens.md' };
const placed = {}; const c2 = {};
for (const l of co) { const m = /^\| ([a-f]) \| ([0-9, ]+) \| (IN|P|OWN|OUT|BG) \| /.exec(l); if (!m) continue;
  for (const n of m[2].split(',').map((s) => +s.trim()).filter(Boolean)) { (placed[m[1]] ||= []).push(n); c2[m[3]] = (c2[m[3]] || 0) + 1; } }
let total = 0;
for (const [k, f] of Object.entries(TR)) { const t = fs.readFileSync(path.join(U, 'tracks', f), 'utf8').split(/\r?\n/); const nums = [];
  for (const l of t) { const m = /^\| (\d+) \|/.exec(l); if (m) nums.push(+m[1]); }
  const p = placed[k] || []; const twice = p.filter((n, i) => p.indexOf(n) !== i); const miss = nums.filter((n) => !p.includes(n)); const extra = p.filter((n) => !nums.includes(n));
  total += nums.length; bad += twice.length + miss.length + extra.length;
  say(`track ${k} (${f}): ${nums.length} rows; placed ${new Set(p).size}; not placed: ${miss.join(', ') || 'none'}; placed twice: ${twice.join(', ') || 'none'}; no such row: ${extra.join(', ') || 'none'}`); }
say(''); say(`Rows in all: ${total}. By code: ` + ['IN', 'P', 'OWN', 'OUT', 'BG'].map((k) => `${k} ${c2[k] || 0}`).join(', '));
say(''); say(bad ? `FAULTS: ${bad}` : 'ALL DECISIONS HAVE A ROW AND EVERY READER ROW IS PLACED ONCE');
fs.writeFileSync(path.join(U, 'CARRY-CHECK.txt'), out.join('\n') + '\n'); console.log(out.join('\n')); process.exit(bad ? 1 : 0);
