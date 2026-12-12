// a-to-b.mjs: the "A to B" row of RUST-RUN.md section 2. One script, from the end of phase A to the units' copies.
//   node a-to-b.mjs [--dry-run] [--units a,b,c] [--copies C:/rust-work/units] [--skeleton C:/rust-work/target] [--disk full|sparse|auto] [--targets link|copy]
// Steps (a dry run prints them and runs nothing but the read-only disk count):
//   1 refuse while C:/rust-work/QUIET exists
//   2 disk count (RUST-RUN.md section 3, A-tools row): a full copy is the tracked size of the repository; if full copies of
//     every unit plus base and the landing copy pass 60 % of the free disk, copies are sparse (docs/program/monitor, .claude,
//     tools, harness-kit, research-tree/build/tools, git sparse-checkout in each copy)
//   3 kit-unit start base; copy the untracked round9/rust and round9/migration of the main checkout in (no target folders,
//     no node_modules); commit in the copy
//   4 kit-unit land base, timed: S, written to .harness/land-S.json with the workers it can feed, (S + Z)/S, Z = 25 min
//   5 for every unit (phase B row files of research-tree/build/rust-plan, or --units): kit-unit start, sparse set, and its own
//     build folder C:/rust-work/target-<unit> from the skeleton's. `link` makes the copy with hard links (cp -al: the disk
//     holds one copy of the files; not yet proven for cargo's in-place writes, a copy of a 3 GB target a unit does not fit
//     the disk); `copy` is a full copy. Also target-landing for the landing check.
import fs from 'node:fs'; import path from 'node:path'; import { spawnSync } from 'node:child_process'; import { fileURLToPath } from 'node:url';
const HERE = path.dirname(fileURLToPath(import.meta.url)), ROOT = path.resolve(HERE, '../../..').replace(/\\/g, '/');
const argv = process.argv.slice(2), has = k => argv.includes('--' + k), opt = (k, d) => { const i = argv.indexOf('--' + k); return i < 0 ? d : argv[i + 1]; };
const DRY = has('dry-run'), COPIES = opt('copies', 'C:/rust-work/units'), SKEL = opt('skeleton', 'C:/rust-work/target'), TMODE = opt('targets', 'empty'), DISKMODE = opt('disk', 'auto');
const KIT = `${ROOT}/harness-kit/rust/target/release/kit-unit.exe`, Z_MIN = 25, FULL_MB = 644;
const say = s => console.log(s), sh = (c, a, o = {}) => spawnSync(c, a, { encoding: 'utf8', maxBuffer: 1 << 26, ...o });
const run = (label, c, a, o = {}) => { say(`${DRY ? 'DRY ' : 'RUN '}${label}: ${[c, ...a].join(' ')}`); if (DRY) return { status: 0, stdout: '' }; const r = sh(c, a, o); if (r.status !== 0) { say(`FAILED (${r.status}): ${(r.stdout || '') + (r.stderr || '')}`.slice(-1500)); process.exit(r.status || 1); } return r; };

if (fs.existsSync('C:/rust-work/QUIET')) { say('QUIET exists: nothing starts (step 1)'); if (!DRY) process.exit(3); }
let units = opt('units', '') ? opt('units').split(',') : [];
const planDir = `${ROOT}/research-tree/build/rust-plan`;
if (!units.length && fs.existsSync(planDir)) units = fs.readdirSync(planDir).filter(f => f.endsWith('.json') && !f.startsWith('_')).map(f => [f, JSON.parse(fs.readFileSync(`${planDir}/${f}`, 'utf8'))]).filter(([, r]) => r.phase === 'B').map(([f]) => f.replace(/\.json$/, ''));
say(`units: ${units.length ? units.join(' ') : '(no phase B row files yet; pass --units a,b to see the steps)'}`);

// 2 disk count
const st = fs.statfsSync('C:/'), freeGB = st.bavail * st.bsize / 1e9, n = units.length + 2, fullGB = n * FULL_MB / 1000;
const sparse = DISKMODE === 'sparse' || (DISKMODE === 'auto' && fullGB > 0.6 * freeGB);
let skelGB = 0; try { const r = sh('du', ['-s', '--block-size=1M', SKEL]); skelGB = Number(r.stdout.split(/\s/)[0]) / 1000; } catch { /* no du */ }
say(`disk: free ${freeGB.toFixed(1)} GB; full copies of ${n} (units + base + landing): ${fullGB.toFixed(1)} GB = ${(100 * fullGB / freeGB).toFixed(0)} % of free; limit 60 % -> ${sparse ? 'SPARSE copies' : 'full copies'}`);
say(`disk: build folders: skeleton's ${skelGB.toFixed(1)} GB x ${units.length + 1} = ${(skelGB * (units.length + 1)).toFixed(1)} GB if copied in full ${TMODE === 'link' ? '(--targets link: hard links, about one copy on disk)' : '(--targets copy: this passes the free disk if over ' + freeGB.toFixed(0) + ' GB)'}`);

const unitStart = u => { const r = run(`start ${u}`, KIT, ['start', u, '--project', ROOT]); return DRY ? `${COPIES}/${u}` : (r.stdout.trim().split(/\r?\n/).pop() || `${COPIES}/${u}`).replace(/\\/g, '/'); };
const sparseSet = dir => { if (sparse) { run('sparse', 'git', ['-C', dir, 'sparse-checkout', 'set', '--cone', 'docs/program/monitor', '.claude', 'tools', 'harness-kit', 'research-tree/build/tools']); } };
const targetCopy = (name) => { const to = `C:/rust-work/target-${name}`; if (!DRY && fs.existsSync(to)) return say(`skip: ${to} exists`); run(`build folder ${name}`, 'bash', ['-c', TMODE === 'empty' ? `mkdir -p "${to}"` : TMODE === 'link' ? `cp -al "${SKEL}" "${to}"` : `cp -r "${SKEL}" "${to}"`]); };
// --targets empty (default since 2026-11-30, top dfb5b020, from A-tools' disk count: 26 GB free, a 3.1 GB copy a unit does not
// fit and hard links are not proven under cargo): each unit's build folder starts empty and builds only its own crate (-p).

// 3 base
targetCopy('landing');
const base = unitStart('base'); sparseSet(base);
for (const d of ['rust', 'migration']) run(`copy ${d} into base`, 'bash', ['-c', `mkdir -p "${base}/docs/program/monitor/round9/${d}" && tar --force-local -C "${ROOT}/docs/program/monitor/round9/${d}" --exclude=target --exclude='target-*' --exclude=node_modules -cf - . | tar --force-local -C "${base}/docs/program/monitor/round9/${d}" -xf -`]);
run('commit base', 'git', ['-C', base, 'add', '-A', 'docs/program/monitor/round9/rust', 'docs/program/monitor/round9/migration']);
run('commit base', 'git', ['-C', base, 'commit', '-q', '-m', 'Rust move: the base, rust and migration folders as of the end of phase A']);
// 4 land base, timed
say(`${DRY ? 'DRY ' : 'RUN '}land base (landing check: cargo check --workspace through lane-cargo); S = its seconds`);
if (!DRY) {
  const t0 = Date.now(), r = sh(KIT, ['land', 'base', '--project', ROOT]), S = (Date.now() - t0) / 1000;
  if (r.status !== 0) { say(`base did not land (exit ${r.status}): ${((r.stdout || '') + (r.stderr || '')).slice(-1500)}`); process.exit(r.status || 1); }
  const workers = (S + Z_MIN * 60) / S; fs.mkdirSync(`${ROOT}/.harness`, { recursive: true });
  fs.writeFileSync(`${ROOT}/.harness/land-S.json`, JSON.stringify({ t: new Date().toISOString(), unit: 'base', S_s: S, Z_min: Z_MIN, workers_fed: Math.round(workers * 10) / 10 }, null, 1) + '\n'); say(`S = ${S.toFixed(0)} s; workers one landing slot can feed: ${workers.toFixed(1)}`);
} else say(`DRY writes .harness/land-S.json {S_s, Z_min: ${Z_MIN}, workers_fed: (S + Z)/S}`);
// 5 units

for (const u of units) { const dir = unitStart(u); sparseSet(dir); targetCopy(u); }
say(DRY ? 'dry run done: nothing changed' : `done: ${units.length} copies in ${COPIES}`);
