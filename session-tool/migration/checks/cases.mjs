// FM-04.cases (CK/cases.mjs of FAILURE-MODES.md): counts, in the .jsonl files of fixture folders, the cases JavaScript and
// Rust read differently: a negative half value, NaN, -0, an empty string, a non-ASCII string.
//   node cases.mjs <dir> [<dir> ...]   prints the counts as JSON
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export function countCases(dirs) {
  const c = { negativeHalf: 0, NaN: 0, negativeZero: 0, emptyString: 0, nonAscii: 0 };
  const walk = (v) => {
    if (typeof v === 'number') { if (v < 0 && Math.abs(v % 1) === 0.5) c.negativeHalf++; if (Number.isNaN(v)) c.NaN++; if (Object.is(v, -0)) c.negativeZero++; }
    else if (typeof v === 'string') { if (v === '') c.emptyString++; else if (/[^\x00-\x7f]/.test(v)) c.nonAscii++; if (v === 'NaN') c.NaN++; }
    else if (v && typeof v === 'object') for (const x of Object.values(v)) walk(x);
  };
  const go = (p) => { let es = []; try { es = fs.readdirSync(p, { withFileTypes: true }); } catch { return; } for (const e of es) { const f = path.join(p, e.name); if (e.isDirectory()) go(f); else if (f.endsWith('.jsonl')) for (const l of fs.readFileSync(f, 'utf8').split('\n')) {
    if (!l.trim()) continue; if (/[:,[]\s*NaN\s*[,}\]]/.test(l)) c.NaN++; if (/[:,[]\s*-0(\.0+)?\s*[,}\]]/.test(l)) c.negativeZero++;
    try { walk(JSON.parse(l.replace(/^﻿/, ''))); } catch { /* a bad line: counted by the readers, not here */ }
  } } };
  for (const d of dirs) go(d);
  return c;
}
if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) console.log(JSON.stringify(countCases(process.argv.slice(2))));
