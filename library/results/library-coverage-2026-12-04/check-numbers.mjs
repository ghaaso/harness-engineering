// check-numbers.mjs: the one check on the backfill records before they are appended (2026-12-04).
//   node docs/program/library-coverage-2026-12-04/check-numbers.mjs records/B1.jsonl [...]
// For each record: every evidence path exists, and every number in its claim appears, as written or without its
// thousands commas, in the text of the files its evidence names. Prints failures; writes <file>.checked.jsonl holding
// only the records that pass, and exits 0.
import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import { join, dirname, resolve } from 'node:path';
import { execFileSync } from 'node:child_process';

const top = execFileSync('git', ['rev-parse', '--show-toplevel'], { encoding: 'utf8' }).trim();
const expand = (s) => s.replace(/^R:/, 'docs/program/evidence/round3-2026-11-18/').replace(/^E:/, 'docs/program/evidence/harness-method-status-2026-11-18/');
let pass = 0, fail = 0;
for (const arg of process.argv.slice(2)) {
  const file = resolve(arg);
  const keep = [];
  readFileSync(file, 'utf8').split(/\r?\n/).filter((l) => l.trim()).forEach((l, i) => {
    let r; try { r = JSON.parse(l); } catch { console.log(`${arg}:${i + 1} not JSON`); fail++; return; }
    const paths = (r.evidence || []).map((e) => expand(e.split('#')[0].trim())).filter(Boolean);
    const missing = paths.filter((p) => !existsSync(join(top, p)));
    const text = paths.filter((p) => existsSync(join(top, p))).map((p) => readFileSync(join(top, p), 'utf8')).join('\n');
    const flat = text.replace(/(\d),(\d{3})/g, '$1$2');
    const nums = (r.claim.match(/\d+(?:[.,]\d+)*/g) || []);
    const absent = nums.filter((n) => !text.includes(n) && !flat.includes(n.replace(/,(\d{3})/g, '$1')));
    if (!paths.length || missing.length || absent.length) {
      fail++;
      console.log(`${arg}:${i + 1} ${!paths.length ? 'no evidence path' : ''}${missing.length ? ' missing file ' + missing.join(', ') : ''}${absent.length ? ' numbers not at the cited place: ' + absent.join(' ') : ''} | ${r.claim.slice(0, 120)}`);
    } else { pass++; keep.push(l); }
  });
  writeFileSync(file.replace(/\.jsonl$/, '.checked.jsonl'), keep.join('\n') + (keep.length ? '\n' : ''));
}
console.log(`pass ${pass}, fail ${fail}`);
