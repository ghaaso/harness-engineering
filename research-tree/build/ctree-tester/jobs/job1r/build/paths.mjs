import { readdirSync, readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
const walk = (d, p = '') => readdirSync(join(d, p), { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? walk(d, `${p}${e.name}/`) : [`${p}${e.name}`]));
const steps = Object.keys(JSON.parse(readFileSync('reference/steps.json', 'utf8')));
const all = new Set();
let writes = 0, edits = 0;
for (const s of steps) {
  for (const f of walk(`reference/${s}/files`)) { all.add(f); writes += 1; }
  if (existsSync(`reference/${s}/patches.json`)) for (const p of JSON.parse(readFileSync(`reference/${s}/patches.json`, 'utf8'))) { all.add(p.file); edits += 2; }
  edits += 1; // CHANGELOG.md
}
all.add('CHANGELOG.md');
const bad = [...all].filter((p) => /(^|\/)\.(git|claude|vscode|idea|husky)(\/|$)/.test(p) || p.startsWith('/') || p.includes('..'));
console.log(JSON.stringify({ steps: steps.length, distinctPaths: all.size, writesPerOrder: writes, editsPerOrder: edits, tops: [...new Set([...all].map((p) => p.split('/')[0]))], protectedOrOutside: bad }));
