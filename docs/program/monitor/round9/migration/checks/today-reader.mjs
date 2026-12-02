// Today's reader on a fixture, as tool/server.mjs runs it: snapshot.mjs, then toToolData with the asks.
// Usage: node today-reader.mjs --home <dir with .claude/projects> --repo <dir> --logs <dir> --now <ms> --out <file>
// Run it with NODE_OPTIONS=--import=<fixed-now.mjs> and FIXED_NOW=<ms> (run.mjs does).
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { MON, TOOL } from './lib.mjs';
const argv = process.argv.slice(2), a = {};
argv.forEach((x, i) => { if (x.startsWith('--')) a[x.slice(2)] = argv[i + 1]; });
const store = path.join(a.home, '.claude', 'projects'), now = Number(a.now);
const folders = fs.existsSync(store) ? fs.readdirSync(store, { withFileTypes: true }).filter((e) => e.isDirectory()).map((e) => path.join(store, e.name)) : [];
const next = a.out + '.snapshot.json';
const r = spawnSync(process.execPath, [path.join(MON, 'build', 'snapshot.mjs'), next, a.repo, ...folders], { cwd: a.repo, stdio: 'inherit', env: { ...process.env, USERPROFILE: a.home, HOME: a.home } });
if (r.status !== 0) { console.error('snapshot.mjs failed'); process.exit(2); }
const snap = JSON.parse(fs.readFileSync(next, 'utf8'));
const { toToolData } = await import(pathToFileURL(path.join(TOOL, 'live', 'convert.mjs')).href);
const { readAsks } = await import(pathToFileURL(path.join(TOOL, 'live', 'asks.mjs')).href);
const data = toToolData(snap, { logsDir: a.logs, asks: readAsks(snap.sessions, store, now - 48 * 3600e3), now });
fs.writeFileSync(a.out, JSON.stringify(data));
fs.rmSync(next, { force: true });
