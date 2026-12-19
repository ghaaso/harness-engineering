// mb-lander.mjs: the model build's lander and landing check (mb-G0; research-tree/build/model-build/LANDING-NOTES.md).
// The model build lands in a repository of its own, a local sparse clone (default C:/model-build/repo, the "project"),
// so that its kit.json, landing line, lane, record and lock are not those of the other build in the main checkout:
// kit-unit resolves --project to the main checkout of the repository a folder belongs to (kit-queue kit.rs 317-356).
//   node mb-lander.mjs [run] [--project DIR] [--log FILE] [--poll S] [--once]   the loop, until <copies>/_stop exists
//   node mb-lander.mjs check                                                    the landing check (the clone's check_all)
//   node mb-lander.mjs refuse-files <file>                                      the clone's check_one: always fails
// run: a builder writes <copies>/_ready/<unit> (empty). One at a time, in the order they finish, the loop runs
//   kit-unit land <unit> --project <project>: exit 0 -> <copies>/_landed/<unit>; other -> <copies>/_failed/<unit> with
//   the exit and the last 40 lines. A marker that names files is not landed (_failed, exit 64): this build lands only
//   with its row's tests. One JSON line a result in <copies>/_mb-lander.jsonl. copies_dir is read from the clone's kit.json.
// check (run by kit-unit in the landing copy, inside one slot of the clone's lane, 4 slots): the unit is the merge's
//   Land-Unit trailer; its row is research-tree/build/model-plan/<unit>.json of the main checkout; every command of its
//   "tests" must be `docker run ... --network none ... <image> ...` with the image d2-embed-gpu:<n>, no other network
//   option, no --privileged, no shell operators; they run one after another, cwd the landing copy, with MB_COPY = the
//   landing copy's path (for -v "$MB_COPY":/w) and MSYS_NO_PATHCONV=1. Exit 0 all pass; 1 a refusal or a failing test;
//   75 the Docker engine does not answer (kit-unit counts it as no result and undoes the merge, exit 5). The engine probe
//   runs through bash as the row tests do, so both reach the same docker (mb-lander.test.mjs puts a stand-in first on PATH).
import fs from 'node:fs'; import path from 'node:path'; import { spawnSync, spawn } from 'node:child_process'; import { fileURLToPath } from 'node:url';
const HERE = path.dirname(fileURLToPath(import.meta.url)), ROOT = path.resolve(HERE, '../../../..').replace(/\\/g, '/');
const K = process.env.KIT_BIN || `${ROOT}/harness-kit/rust/target/release`, exe = n => `${K}/${n}${process.platform === 'win32' ? '.exe' : ''}`;
import { refusal } from './mb-rules.mjs';
const argv = process.argv.slice(2), mode = argv[0] && !argv[0].startsWith('--') ? argv.shift() : 'run';
const opt = (k, d) => { const i = argv.indexOf('--' + k); return i < 0 ? d : (argv[i + 1] && !argv[i + 1].startsWith('--') ? argv[i + 1] : true); };
const sh = (cmd, args, o = {}) => spawnSync(cmd, args, { encoding: 'utf8', maxBuffer: 1 << 26, ...o });
const tail = (s, n) => s.split(/\r?\n/).filter(l => l.length).slice(-n).join('\n');

if (mode === 'check') process.exit(check());
else if (mode === 'refuse-files') { console.log(`# refused: this build lands only with its row's tests (no test files in the marker): ${argv.join(' ')}`); process.exit(1); }
else if (mode === 'run') await loop();
else { console.error('usage: mb-lander.mjs [run|check] [--project DIR] [--log FILE] [--poll S] [--once]'); process.exit(64); }

function check() {
  const cwd = process.cwd().replace(/\\/g, '/');
  const body = sh('git', ['log', '-1', '--format=%B', 'HEAD'], { cwd }).stdout || '';
  const unit = (/^Land-Unit:\s*([\w.-]+)\s*$/m.exec(body) || [])[1];
  if (!unit) { console.log('# no Land-Unit trailer on HEAD: not a kit-unit landing; FAIL'); return 1; }
  const rowFile = `${ROOT}/research-tree/build/model-plan/${unit}.json`;
  let row; try { row = JSON.parse(fs.readFileSync(rowFile, 'utf8')); } catch (e) { console.log(`# no readable row ${rowFile}: ${e.message}; FAIL`); return 1; }
  const tests = Array.isArray(row.tests) ? row.tests : null;
  if (!tests || !tests.length) { console.log(`# row ${unit} has no tests: a unit lands only through its tests; FAIL`); return 1; }
  for (const c of tests) { const why = refusal(c); if (why) { console.log(`# refused row test: ${c}\n#   ${why}; FAIL`); return 1; } }
  const d = sh('bash', ['-c', "docker info --format '{{.ServerVersion}}'"], { env: { ...process.env, MSYS_NO_PATHCONV: '1' } });
  if (d.status !== 0) { console.log(`# the Docker engine does not answer (docker info exit ${d.status}): no result\n${tail((d.stdout || '') + (d.stderr || ''), 5)}`); return 75; }
  console.log(`# unit ${unit}; engine ${d.stdout.trim()}; copy ${cwd}; ${tests.length} row test(s)`);
  const env = { ...process.env, MB_COPY: cwd, MSYS_NO_PATHCONV: '1' };
  let ok = true;
  for (const c of tests) {
    console.log(`# run: ${c}   [MB_COPY=${cwd}]`);
    const r = sh('bash', ['-c', c], { cwd, env });
    console.log(tail((r.stdout || '') + (r.stderr || ''), 40));
    console.log(`# row test exit ${r.status}: ${c}`); if (r.status !== 0) ok = false;
  }
  console.log(ok ? '# landing check: pass' : '# landing check: FAIL'); return ok ? 0 : 1;
}

async function loop() {
  const project = String(opt('project', 'C:/model-build/repo')).replace(/\\/g, '/');
  const kitFile = `${project}/.harness/kit.json`;
  const kit = JSON.parse(fs.readFileSync(kitFile, 'utf8'));
  if (!kit.copies_dir) throw new Error(`${kitFile}: no copies_dir`);
  const copies = path.resolve(project, kit.copies_dir).replace(/\\/g, '/');
  const log = String(opt('log', `${copies}/_mb-lander.jsonl`)), poll = Number(opt('poll', 5)) * 1000, once = !!opt('once', false);
  for (const d of ['_ready', '_landed', '_failed']) fs.mkdirSync(`${copies}/${d}`, { recursive: true });
  const bin = process.env.KIT_UNIT || exe('kit-unit');
  const emit = o => fs.appendFileSync(log, JSON.stringify({ t: new Date().toISOString(), ...o }) + '\n');
  emit({ ev: 'start', project, copies });
  for (;;) {
    const ready = fs.readdirSync(`${copies}/_ready`).map(n => ({ n, m: fs.statSync(`${copies}/_ready/${n}`).mtimeMs })).sort((a, b) => a.m - b.m);
    for (const { n: unit, m } of ready) {
      const mk = `${copies}/_ready/${unit}`, named = fs.readFileSync(mk, 'utf8').trim();
      if (named) {
        fs.writeFileSync(`${copies}/_failed/${unit}`, 'exit 64 (refused)\nthe marker names test files; this build lands only with its row tests: leave the marker empty\n');
        fs.rmSync(mk); emit({ ev: 'land', unit, exit: 64, result: 'refused', named }); console.log(`${unit}: refused (marker names files)`); continue;
      }
      const t0 = Date.now(), r = await new Promise(res => { let out = ''; const p = spawn(bin, ['land', unit, '--project', project], { cwd: project }); p.stdout.on('data', d => out += d); p.stderr.on('data', d => out += d); p.on('close', c => res({ code: c, out })); p.on('error', e => res({ code: 70, out: String(e) })); });
      const result = r.code === 0 ? 'landed' : r.code === 1 ? 'undone' : r.code === 2 ? 'conflict' : r.code === 5 ? 'no result, undone' : 'failed';
      fs.writeFileSync(`${copies}/${r.code === 0 ? '_landed' : '_failed'}/${unit}`, r.code === 0 ? tail(r.out, 5) + '\n' : `exit ${r.code} (${result})\n${tail(r.out, 40)}\n`);
      const gaps = r.code === 0 ? (() => { const x = sh(process.execPath, [`${ROOT}/tools/record-gaps.mjs`, 'landing', unit, '--repo', ROOT, '--json'], { cwd: ROOT, timeout: 120000 }); try { const o = JSON.parse(x.stdout); return { handbacks: o.handbacks, unrecorded: o.unrecorded }; } catch { return { record_check: 'no-result' }; } })() : {};
      fs.rmSync(mk); emit({ ev: 'land', unit, exit: r.code, result, ...gaps, waited_s: Math.round((t0 - m) / 1000), ran_s: Math.round((Date.now() - t0) / 1000) });
      console.log(`${unit}: exit ${r.code} (${result})\n${tail(r.out, 8)}`);
    }
    if (once || fs.existsSync(`${copies}/_stop`)) break;
    await new Promise(r => setTimeout(r, poll));
  }
  emit({ ev: 'stop' });
}
