// unseen-count.mjs <judge-tests.txt> <junit xml> [<vitest json>]: how many of the job's judge tests pass in a judge run.
// A judge test counts as passing if its testcase is in the result and has no failure, error or skip. Prints
// "judge tests N, passing P, failing F, not in the result M" (not in the result = the module did not load). 12 Dec 2026.
import fs from 'node:fs';
const [jt, xml, web] = process.argv.slice(2);
const dec = (s) => s.replace(/&quot;/g, '"').replace(/&apos;/g, "'").replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&#(\d+);/g, (_, n) => String.fromCodePoint(+n)).replace(/&amp;/g, '&');
const pass = new Set(), seen = new Set();
const x = fs.readFileSync(xml, 'utf8'); const re = /<testcase\b([^>]*?)(\/>|>([\s\S]*?)<\/testcase>)/g; let m;
while ((m = re.exec(x))) {
  const a = m[1]; const cn = dec((/classname="([^"]*)"/.exec(a) || [])[1] ?? ''), nm = dec((/(?<![a-z])name="([^"]*)"/.exec(a) || [])[1] ?? '');
  const id = cn ? `${cn}::${nm}` : nm; seen.add(id); if (!/<(failure|error|skipped)\b/.test(m[3] || '')) pass.add(id);
}
const hasPrefix = fs.readFileSync(jt, 'utf8').split('\n').some((l) => l.startsWith('server '));
const P2 = new Set(), S2 = new Set();
for (const id of pass) P2.add(hasPrefix ? 'server ' + id : id); for (const id of seen) S2.add(hasPrefix ? 'server ' + id : id);
if (web && fs.existsSync(web)) {
  const r = JSON.parse(fs.readFileSync(web, 'utf8'));
  for (const s of r.testResults) for (const t of s.assertionResults || []) {
    const id = 'web ' + s.name.replace(/\\/g, '/').replace(/^.*\/(src|test|packages)\//, '$1/') + ' :: ' + t.fullName; S2.add(id); if (t.status === 'passed') P2.add(id);
  }
}
const want = fs.readFileSync(jt, 'utf8').split('\n').filter(Boolean);
let p = 0, f = 0, miss = 0; for (const id of want) { if (P2.has(id)) p++; else if (S2.has(id)) f++; else miss++; }
console.log(`judge tests ${want.length}, passing ${p}, failing ${f}, not in the result ${miss}`);
