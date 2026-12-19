import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
const j = JSON.parse(readFileSync(process.argv[2], 'utf8'));
const seed = 'lib2-r7 blind sample 2026-12-04';
const h = (p) => createHash('sha256').update(seed + ' ' + p).digest('hex');
const rows = j.docRows.map((r) => ({ ...r, k: h(r.f) })).sort((a, b) => (a.k < b.k ? -1 : 1)).slice(0, 12);
for (const r of rows) console.log([r.f, r.kb + ' KB', 'sections ' + r.sections, 'records ' + r.records, 'figures ' + r.figures, 'held ' + r.held].join('\t'));
console.log('total KB', Math.round(rows.reduce((a, r) => a + r.kb, 0)), 'of', j.docRows.length, 'documents');
