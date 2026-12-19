// lander.mjs: lands units in the order they finish, one at a time (RUST-RUN.md sections 2 and 4; RUST-PHASE-A.md A-tools).
//   node lander.mjs [run]  [--copies C:/rust-work/units] [--log FILE] [--poll S] [--once]   the loop, until <copies>/_stop exists
//   node lander.mjs check                                                                   the landing check (kit.json check_all)
// A unit's builder writes <copies>/_ready/<unit>: one test file a line (may be empty). The lander runs
//   kit-unit land <unit> [test files]     exit 0 -> <copies>/_landed/<unit>; any other exit (1 undone, 2 conflict, ...) ->
//   <copies>/_failed/<unit> holding the exit code and the last 40 lines. One JSON line a result in the log
//   (default <copies>/_lander.jsonl). The marker leaves _ready in every case. --once: one pass over what is ready, then stop.
// check (run by kit-unit in the landing copy): the crates the merge touched (git diff HEAD^1 HEAD) get cargo clippy -D warnings
// and cargo test; unit `base` gets cargo check --workspace; then the `tests` commands of the unit's row file
// (research-tree/build/rust-plan/<unit>.json in the main checkout). Cargo goes through kit-queue lane-cargo, target folder
// C:/rust-work/target-landing, 4 jobs, offline. Exit 0 only if all pass. When the marker names test files, kit-unit runs
// only those (kit.json check_one) and this check is not called: a Rust unit leaves its marker empty.
import fs from 'node:fs'; import path from 'node:path'; import { spawnSync, spawn } from 'node:child_process'; import { fileURLToPath } from 'node:url';
const HERE = path.dirname(fileURLToPath(import.meta.url)), ROOT = path.resolve(HERE, '../../..').replace(/\\/g, '/');
const K = process.env.KIT_BIN || `${ROOT}/harness-kit/rust/target/release`, exe = n => `${K}/${n}${process.platform === 'win32' ? '.exe' : ''}`;
const argv = process.argv.slice(2), mode = argv[0] && !argv[0].startsWith('--') ? argv.shift() : 'run';
const opt = (k, d) => { const i = argv.indexOf('--' + k); return i < 0 ? d : (argv[i + 1] && !argv[i + 1].startsWith('--') ? argv[i + 1] : true); };
const sh = (cmd, args, o = {}) => spawnSync(cmd, args, { encoding: 'utf8', maxBuffer: 1 << 26, ...o });
const tail = (s, n) => s.split(/\r?\n/).filter(l => l.length).slice(-n).join('\n');

if (mode === 'check') process.exit(check());
else if (mode === 'run') await loop();
else { console.error('usage: lander.mjs [run|check] [--copies DIR] [--log FILE] [--poll S] [--once]'); process.exit(64); }

function cargo(args, cwd, label) {
  const env = { ...process.env, CARGO_TARGET_DIR: process.env.LAND_TARGET || 'C:/rust-work/target-landing', CARGO_BUILD_JOBS: '4', CARGO_NET_OFFLINE: 'true' };
  const r = sh(exe('kit-queue'), ['--dir', `${ROOT}/.harness/lane-cargo`, '--capacity', '6', '--timeout-s', '900', '--', 'cargo', ...args], { cwd, env });
  console.log(`# ${label}: cargo ${args.join(' ')} -> ${r.status}`); if (r.status !== 0) console.log(tail((r.stdout || '') + (r.stderr || ''), 40));
  return r.status === 0;
}
function check() {
  const cwd = process.cwd(), g = a => sh('git', a, { cwd }).stdout.trim();
  const files = g(['diff', '--name-only', 'HEAD^1', 'HEAD']).split('\n').filter(Boolean);
  const unit = (/u\/([\w.-]+)/.exec(g(['log', '-1', '--format=%s', 'HEAD'])) || [])[1] || process.env.LAND_UNIT || '';
  const rustRel = 'docs/program/monitor/round9/rust', work = path.join(cwd, rustRel);
  let ok = true; const names = new Set();
  if (fs.existsSync(path.join(work, 'Cargo.toml'))) {
    const crates = new Set();
    for (const f of files) { const m = new RegExp(`^${rustRel}/(crates/[^/]+|glue)/`).exec(f); if (m) crates.add(m[1]); else if (f.startsWith(rustRel + '/Cargo.')) crates.add('*'); }
    if (unit === 'base' || crates.has('*')) ok = cargo(['check', '--workspace'], work, 'workspace');
    else for (const c of crates) {
      const toml = fs.readFileSync(path.join(work, c, 'Cargo.toml'), 'utf8'), name = (/^\s*name\s*=\s*"([^"]+)"/m.exec(toml) || [])[1];
      if (!name) { console.log(`# no package name in ${c}`); ok = false; continue; }
      // the whole crate's tests hold other units' oracle tests, which fail on the skeleton's empty bodies by design:
      // lint the crate here; tests are this unit's row tests plus those of the crate's landed units (below)
      names.add(name); ok = cargo(['clippy', '-p', name, '--all-targets', '--', '-D', 'warnings'], work, c) && ok;
    }
  } else console.log('# no rust workspace in this copy: no crate check');
  const rowFile = `${ROOT}/research-tree/build/rust-plan/${unit}.json`;
  const rowTests = u => { try { return JSON.parse(fs.readFileSync(`${ROOT}/research-tree/build/rust-plan/${u}.json`, 'utf8')).tests || []; } catch { return []; } };
  const landedUnits = new Set(); try { for (const l of fs.readFileSync(`${ROOT}/.harness/landings.jsonl`, 'utf8').split(/\r?\n/)) { try { const r = JSON.parse(l); if (r.result === 'pass' && !r.undone) landedUnits.add(r.unit); } catch {} } } catch {}
  const tests = unit && fs.existsSync(rowFile) ? [...rowTests(unit)] : [];
  // LAND_ROW_ONLY=1: the row's own tests only (the tool repair of 2026-12-08: the frozen data the older rows' whole-crate
  // tests need is missing from the disk; those tests are owed to the closing run, TOOL-REPAIR-STATE.md)
  if (!process.env.LAND_ROW_ONLY) for (const u of landedUnits) if (u !== unit) for (const c of rowTests(u)) if (/^(cd \S+ && )?cargo test /.test(c) && [...names].some(n => c.includes(`-p ${n} `) || c.endsWith(`-p ${n}`)) && !tests.includes(c)) tests.push(c);
  // the hooks' oracle runs the built program: build it first (cargo test does not build the binary)
  if (tests.some(c => c.includes('crates/hooks/oracle/')) && fs.existsSync(path.join(work, 'Cargo.toml'))) ok = cargo(['build', '-p', 'harness-hooks', '--locked'], work, 'hooks binary') && ok;
  for (const c of tests) {
    // a bare cargo command runs in the workspace (rows name it without "cd"); others from the copy's root
    const r = sh('bash', ['-c', c], { cwd: /^cargo\s/.test(c) && fs.existsSync(path.join(work, 'Cargo.toml')) ? work : cwd, env: { ...process.env, CARGO_TARGET_DIR: 'C:/rust-work/target-landing', CARGO_BUILD_JOBS: '4', CARGO_NET_OFFLINE: 'true' } });
    console.log(`# row test: ${c} -> ${r.status}`); if (r.status !== 0) { console.log(tail((r.stdout || '') + (r.stderr || ''), 40)); ok = false; }
  }
  console.log(ok ? '# landing check: pass' : '# landing check: FAIL'); return ok ? 0 : 1;
}
async function loop() {
  const copies = String(opt('copies', 'C:/rust-work/units')), log = String(opt('log', `${copies}/_lander.jsonl`)), poll = Number(opt('poll', 5)) * 1000, once = !!opt('once', false);
  for (const d of ['_ready', '_landed', '_failed']) fs.mkdirSync(`${copies}/${d}`, { recursive: true });
  const kit = process.env.KIT_UNIT || exe('kit-unit');
  const emit = o => fs.appendFileSync(log, JSON.stringify({ t: new Date().toISOString(), ...o }) + '\n');
  emit({ ev: 'start', copies });
  for (;;) {
    const ready = fs.readdirSync(`${copies}/_ready`).map(n => ({ n, m: fs.statSync(`${copies}/_ready/${n}`).mtimeMs })).sort((a, b) => a.m - b.m);
    for (const { n: unit, m } of ready) {
      const mk = `${copies}/_ready/${unit}`, tests = fs.readFileSync(mk, 'utf8').split(/\r?\n/).map(s => s.trim()).filter(Boolean);
      const t0 = Date.now(), r = await new Promise(res => { let out = ''; const p = spawn(kit, ['land', unit, ...tests, '--project', ROOT], { cwd: ROOT }); p.stdout.on('data', d => out += d); p.stderr.on('data', d => out += d); p.on('close', c => res({ code: c, out })); p.on('error', e => res({ code: 70, out: String(e) })); });
      const result = r.code === 0 ? 'landed' : r.code === 1 ? 'undone' : r.code === 2 ? 'conflict' : 'failed';
      fs.writeFileSync(`${copies}/${r.code === 0 ? '_landed' : '_failed'}/${unit}`, r.code === 0 ? tail(r.out, 5) + '\n' : `exit ${r.code} (${result})\n${tail(r.out, 40)}\n`);
      const gaps = r.code === 0 ? (() => { const x = sh(process.execPath, [`${ROOT}/tools/record-gaps.mjs`, 'landing', unit, '--repo', ROOT, '--json'], { cwd: ROOT, timeout: 120000 }); try { const o = JSON.parse(x.stdout); return { handbacks: o.handbacks, unrecorded: o.unrecorded }; } catch { return { record_check: 'no-result' }; } })() : {};
      fs.rmSync(mk); emit({ ev: 'land', unit, exit: r.code, result, tests, ...gaps, waited_s: Math.round((t0 - m) / 1000), ran_s: Math.round((Date.now() - t0) / 1000) });
    }
    if (once || fs.existsSync(`${copies}/_stop`)) break;
    await new Promise(r => setTimeout(r, poll));
  }
  emit({ ev: 'stop' });
}
