// Break-it tests of the check bodies, written by RCHK3 (brief CHECKS-FINISH step 3): each feeds a made-up failing case to a
// body's judging part and wants a failure; and a made-up good case where a body could pass by mistake.
//   node --test docs/program/monitor/round9/migration/checks/bodies.test.mjs
// Not covered here (listed in README.md, "Written by RCHK3"): the page bodies' judging inside the page, which needs a broken
// page served to headless Edge.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { HERE } from './lib.mjs';
import { crossings } from './page.mjs';
import { searchBytes, wasmHasNames, decisionOf, median, p95 } from './misc.mjs';
import { countCases } from './cases.mjs';
import { makeSample, makeEmpty, makeMain, lastLine } from './make-fixture.mjs';

import { FM16_METADATA_ARGS, unlistedDeps, nodeStarts } from './fm.mjs';
import { mainCheckout } from './fm-more.mjs';
import { RW } from './lib.mjs';

// l2-fix-fm-scans (owner r58-0054): FM-09.grep counts process starts of node, not .mjs names; FM-05/06/07/27 read the main checkout.
test('FM-09.grep: node started by a literal, a bound name or a wrapper is found; names in text, other programs and tests are not', () => {
  const f = (p, text) => ({ path: p, text });
  const r = nodeStarts([
    f('crates/a/src/lit.rs', 'fn a() { let _ = Command::new("node").arg(&run); }\n'),
    f('crates/a/src/exe.rs', 'fn b() {\n    Command::new(r"C:\\Program Files\\nodejs\\node.exe");\n}\n'),
    f('crates/a/src/bound.rs', 'const NODE: &str = "node";\nfn c() { Command::new(NODE).status(); }\n'),
    f('crates/a/src/wrap.rs', 'pub fn run(program: &str, args: &[String]) -> u8 {\n    let mut c = Command::new(program);\n    0\n}\nfn d() { run("git", &[]); run("node", &[]); }\n'),
    f('crates/a/src/text.rs', '/// the port of tier-hook.mjs; node.exe is not started\nconst WORDS: [&str; 2] = ["node", "x.mjs"];\nfn e() { Command::new("git"); Command::new(&exe); }\n'),
    f('crates/a/src/inline.rs', 'fn g() {}\n#[cfg(test)]\nmod tests {\n    fn t() { Command::new("node"); }\n}\n'),
    f('glue/tests/planview.rs', 'fn h() { Command::new("node").output(); }\n'),
  ]);
  assert.deepEqual(r.hits.map((h) => h.file + ':' + h.line).sort(), ['crates/a/src/bound.rs:2', 'crates/a/src/exe.rs:2', 'crates/a/src/lit.rs:1', 'crates/a/src/wrap.rs:5']);
  assert.deepEqual(r.tests.map((h) => h.file + ':' + h.line).sort(), ['crates/a/src/inline.rs:4', 'glue/tests/planview.rs:1']);
});
test('FM-05/06/07/27: the main checkout is found from a worktree of it, and is itself from the main checkout', () => {
  const d = tmp(), m = path.join(d, 'main'), w = path.join(d, 'copy'), g = (a, cwd = m) => spawnSync('git', a, { cwd, encoding: 'utf8' });
  fs.mkdirSync(m); g(['init', '-q']); g(['config', 'user.email', 'x@x']); g(['config', 'user.name', 'x']); fs.writeFileSync(path.join(m, 'a'), 'a'); g(['add', '.']); g(['commit', '-q', '-m', 'a']);
  g(['worktree', 'add', '-q', w]);
  const same = (a, b) => assert.equal(fs.realpathSync(a).toLowerCase(), fs.realpathSync(b).toLowerCase());
  same(mainCheckout(w), m); same(mainCheckout(m), m);
  fs.rmSync(d, { recursive: true, force: true });
});

const tmp = () => fs.mkdtempSync(path.join(os.tmpdir(), 'checks-break-'));

test('FM-16.allow: a direct dependency missing from the allow list is found; path, non-member and listed ones are not', () => {
  const meta = { workspace_members: ['a 0.1.0', 'b 0.1.0'], packages: [
    { id: 'a 0.1.0', dependencies: [{ name: 'serde' }, { name: 'b', path: '../b' }, { name: 'gtk' }] },
    { id: 'b 0.1.0', dependencies: [{ name: 'tokio' }] },
    { id: 'outside 1.0.0', dependencies: [{ name: 'evil' }] }] };
  assert.deepEqual(unlistedDeps(meta, '# comment line\nserde  why\ntokio\ngtk\n'), []);
  assert.deepEqual(unlistedDeps(meta, '# comment line\nserde\ngtk\n'), ['tokio']);
  assert.deepEqual(unlistedDeps(meta, '').sort(), ['gtk', 'serde', 'tokio']);
});

test('FM-16.allow: the offline metadata of the real workspace carries the direct dependencies, and dropping one from the list fails', () => {
  assert.ok(FM16_METADATA_ARGS.includes('--offline'), 'the check must not download');
  const r = spawnSync('cargo', FM16_METADATA_ARGS, { cwd: RW, encoding: 'utf8', env: { ...process.env, CARGO_NET_OFFLINE: 'true' }, maxBuffer: 64 * 1024 * 1024, windowsHide: true });
  assert.equal(r.status, 0, 'cargo metadata offline: ' + (r.stderr || '').trim().split('\n').slice(-1)[0]);
  const meta = JSON.parse(r.stdout), allowText = fs.readFileSync(path.join(HERE, 'crates-allow.txt'), 'utf8');
  const direct = [...new Set(meta.packages.filter((p) => meta.workspace_members.includes(p.id)).flatMap((p) => p.dependencies.filter((d) => !d.path).map((d) => d.name)))];
  assert.ok(direct.length > 0, 'no direct dependencies seen: the check would pass blind');
  assert.deepEqual(unlistedDeps(meta, allowText), []);
  const gone = direct[0], cut = allowText.split('\n').filter((l) => l.trim().split(/\s+/)[0] !== gone).join('\n');
  assert.deepEqual(unlistedDeps(meta, cut), [gone]);
});
const run = (args) => spawnSync(process.execPath, [path.join(HERE, 'run.mjs'), ...args], { encoding: 'utf8', timeout: 60e3 });

// step 0.4 (folded): FM-33.port on a made-up program that serves the page on 7419 but opens no window (no debugging port lists
// a page): it fails. Uses 7419 for about 10 s. A program that does not fall back is not made up here (it needs a debugging
// port of its own); the real build's pass is the proof of that side (README, "folded after it ended").
test('FM-33.port: a program whose window lists no page fails', () => {
  const dir = tmp(), fake = path.join(dir, 'fake.mjs'), tf = path.join(dir, 'targets.json');
  fs.writeFileSync(fake, "import http from 'node:http'; http.createServer((q, r) => { r.end('<p>page</p>'); }).listen(7419, '127.0.0.1');");
  fs.writeFileSync(tf, JSON.stringify({ today: { port: 7419 }, build: { exe: process.execPath, args: [fake], pageUrl: 'http://127.0.0.1:7419/', debugPort: 9349 } }));
  const r = spawnSync(process.execPath, [path.join(HERE, 'run.mjs'), '--only', 'FM-33.port', '--targets', tf], { encoding: 'utf8', timeout: 120e3 });
  assert.equal(r.status, 1, r.stdout + r.stderr); assert.match(r.stdout, /FAIL FM-33\.port .*(could not be written|could not be reached)/);
});

test('C-018: a link line over a file box and two crossing lines are found; clean lines are not', () => {
  // lines as the page gives them: points sampled along the path every few pixels (GEO), ends at their two files
  const seg = (a, b, n = 30) => [...Array(n + 1).keys()].map((i) => [a[0] + (b[0] - a[0]) * i / n, a[1] + (b[1] - a[1]) * i / n]);
  const files = [{ k: 'p:a', r: [0, 0, 20, 20] }, { k: 'p:b', r: [200, 0, 220, 20] }, { k: 'p:c', r: [100, 40, 120, 60] }];
  const clean = crossings({ files, lines: [seg([20, 10], [200, 10])] });
  assert.deepEqual(clean, { box: [], line: 0 });
  const over = crossings({ files, lines: [seg([20, 15], [200, 15]).map((p, i, a) => (i === 15 ? [110, 50] : p))] });   // bent through p:c
  assert.equal(over.box.length, 1);
  const two = crossings({ files: [], lines: [seg([0, 0], [100, 100], 31), seg([0, 100], [100, 0], 29)] });   // no shared sample point at the crossing
  assert.equal(two.line, 1);
});

test('C-047: an identifier in a given-out file is found, in UTF-8 and UTF-16; a wasm name section is seen', () => {
  const d = tmp(), a = path.join(d, 'a.bin'), b = path.join(d, 'b.bin'), c = path.join(d, 'c.bin');
  fs.writeFileSync(a, 'xx readTranscript yy'); fs.writeFileSync(b, Buffer.from('zz toToolData', 'utf16le')); fs.writeFileSync(c, 'nothing here');
  assert.deepEqual(searchBytes([a, b, c], ['readTranscript', 'toToolData']).length, 2);
  const leb = (n) => [n];                                                       // small sizes fit one byte
  const name = Buffer.from('name'), sec = Buffer.from([0, ...leb(1 + name.length + 1), name.length, ...name, 0]);
  const wasm = Buffer.concat([Buffer.from([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0]), sec]);
  assert.equal(wasmHasNames(wasm), true);
  assert.equal(wasmHasNames(Buffer.from([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0])), false);
});

test('C-051: exit 2 is a refusal, a JSON deny is a refusal, a quiet exit 0 lets through', () => {
  assert.equal(decisionOf({ code: 2, out: '', err: 'no' }).decision, 'deny');
  assert.equal(decisionOf({ code: 0, out: JSON.stringify({ hookSpecificOutput: { permissionDecision: 'deny', permissionDecisionReason: 'r' } }), err: '' }).decision, 'deny');
  assert.equal(decisionOf({ code: 0, out: '', err: '' }).decision, 'allow');
});

test('C-040, C-043, C-052: median and p95 of made-up times', () => {
  assert.equal(median([5, 1, 3]), 3); assert.equal(median([1, 2, 3, 10]), 2.5); assert.equal(p95([...Array(100).keys()].map((x) => x + 1)), 95);
});

test('FM-04.cases: the awkward values are counted, none in plain data', () => {
  const d = tmp(); fs.writeFileSync(path.join(d, 'a.jsonl'), JSON.stringify({ a: -2.5, b: '', c: 'é', d: 'NaN' }) + '\n'); const e = tmp(); fs.writeFileSync(path.join(e, 'b.jsonl'), JSON.stringify({ a: 1, b: 'x' }) + '\n');
  const c = countCases([d]); assert.ok(c.negativeHalf >= 1 && c.emptyString >= 1 && c.nonAscii >= 1 && c.NaN >= 1, JSON.stringify(c));
  const z = countCases([e]); assert.equal(Object.values(z).reduce((x, y) => x + y, 0), 0, JSON.stringify(z));
});

test('make-fixture: refuses a folder inside the repository and a folder not empty; sample, hostile, empty and main copy', () => {
  const root = tmp();
  assert.throws(() => makeSample({ out: path.join(HERE, 'work', 'no-fixture-here') }), /outside the repository/);
  const s = makeSample({ out: path.join(root, 's') });
  assert.throws(() => makeSample({ out: path.join(root, 's') }), /not empty/);
  assert.equal(s.kind, 'sample'); assert.ok(s.files.some((f) => /tier-hook\.jsonl$/.test(f.path)) && s.files.some((f) => /subagents/.test(f.path)));
  const h = makeSample({ out: path.join(root, 'h'), hostile: true });
  const bad = fs.readFileSync(path.join(root, 'h', h.badLine.file)); assert.equal(bad[0], 0xef);              // the byte-order mark
  const lines = bad.toString('latin1').split('\r\n'); assert.throws(() => JSON.parse(lines[h.badLine.line - 1]));  // the named line is the broken one
  const hc = countCases([path.join(root, 'h')]); assert.equal(hc.negativeHalf, 1, JSON.stringify(hc));                 // FM-04: the hostile fixture holds a negative half
  const e = makeEmpty({ from: path.join(root, 's'), out: path.join(root, 'e') }); assert.equal(e.now, lastLine(path.join(root, 's')) + 2 * 86400e3);
  const m = makeMain({ out: path.join(root, 'm'), home: path.join(root, 's', 'home'), repo: path.join(root, 's', 'repo'), now: 1 });  // a made-up source, never the real one
  assert.equal(m.kind, 'main'); assert.equal(m.files.filter((f) => /\.jsonl$/.test(f.path)).length, s.files.filter((f) => /\.jsonl$/.test(f.path)).length);
  for (const f of m.files) assert.equal(f.sha256.length, 64);
});

test('--baseline: refuses a check that is not a baseline check, and an --out made from other files', () => {
  const r1 = run(['--baseline', '--only', 'C-001', '--out', path.join(tmp(), 'b.json')]);
  assert.equal(r1.status, 1); assert.match(r1.stdout, /not baseline checks: C-001/);
  const f = path.join(tmp(), 'b.json'); fs.writeFileSync(f, JSON.stringify({ files: { 'x': 'other' }, fixture: null, values: {} }));
  const r2 = run(['--baseline', '--only', 'C-026', '--out', f]);
  assert.equal(r2.status, 1); assert.match(r2.stdout, /was made from others/);
});

test('a baseline check without a baseline fails "no baseline", it does not pass', () => {
  const r = run(['--target', 'today', '--only', 'C-040', '--baseline-file', path.join(tmp(), 'none.json'), '--fixture', path.join(tmp(), 'nofx')]);
  assert.equal(r.status, 1); assert.match(r.stdout, /FAIL C-040 .*(no baseline|no fixture)/);
});

// step 0.4 (second helper), owner: r57-0086: C-047 a allows one relay mod script in the plugin folder
import { MISC, identifiers } from './misc.mjs';
test('C-047 a (owner: r57-0086): one relay mod passes; a mod holding one of today\'s identifiers fails, and so do another host, another call and a second script', () => {
  const t = tmp(), inst = path.join(t, 'installed'), plug = path.join(t, 'plugin'); fs.mkdirSync(inst); fs.mkdirSync(path.join(plug, 'mods'), { recursive: true });
  fs.writeFileSync(path.join(inst, 'session-tool.exe'), 'MZ'); fs.writeFileSync(path.join(plug, 'plugin.json'), JSON.stringify({ name: 'session-tool' }));
  const MOD = `// relays his answers and stops from the program's local server
const U = 'http://127.0.0.1:7419/relay';
$.clock.every(1000, async () => { const r = await $.http.fetch(U); const j = await r.json(); if (j.answer) await $.prompt.submit({ text: j.answer, asUser: true }); if (j.stop) await $.turn.abort(); });
`;
  const partA = (mod, second) => {
    fs.writeFileSync(path.join(plug, 'mods', 'relay.js'), mod); const two = path.join(plug, 'start.mjs'); if (second) fs.writeFileSync(two, second); else fs.rmSync(two, { force: true });
    const r = MISC['C-047']({ level: 1, targets: { build: { installedDir: inst, pluginDir: plug } } }); return String(r.value).split('; ').filter((x) => x.startsWith('a: ')).join('; ');
  };
  assert.equal(partA(MOD), '');
  const id = identifiers().find((x) => x.length >= 8); assert.ok(id);
  assert.match(partA(MOD + `function ${id}() { return 1; }
`), new RegExp('a: 1 hits .*' + id));
  assert.match(partA(MOD + `const j = { tokensTotal: 1 };
`), /a: 1 hits .*tokensTotal/);
  assert.match(partA(MOD.replace('127.0.0.1:7419', 'example.com')), /talks to http:..example.com/);
  assert.match(partA(MOD + `$.process.run(['git', 'status']);
`), /calls .[.]process[.]run/);
  assert.match(partA(MOD, `$.clock.after(5, () => 1);
`), /2 scripts in the plugin/);
  fs.rmSync(t, { recursive: true, force: true });
});
