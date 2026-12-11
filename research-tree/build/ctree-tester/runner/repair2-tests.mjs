#!/usr/bin/env node
// Tests of REPAIR-2 (unit RR): node runner/repair2-tests.mjs [--gate]
//   without --gate: the runner's own pieces, no model, no docker (repairs 1 to 3 and the auto point)
//   with --gate:    repair 1 against her real gate (ctt-fresh setup/file in d2-embed-gpu:4, network off), no model call;
//                   everything under C:/ctt-runs/stage1-pre/toy/gate-test/
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { findCompaction, findDonorCompaction, boundariesOf, guardWatch, windowOf, decidePoint, placeEntries, placeOnlyRefusal, replaceUnknownPlaces, stepPlaces, entryLines, Run } from './ctt-run.mjs';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const RUNNER = path.join(HERE, 'ctt-run.mjs');
let n = 0, bad = 0;
const ok = (cond, what) => { n++; if (!cond) bad++; console.log(`${cond ? 'ok  ' : 'FAIL'} ${what}`); };

// ---- repair 2: the compaction rule ----
const W = (ws) => ws.map((w, i) => ({ message_id: `m${i}`, time: `t${String(i).padStart(3, '0')}`, window: w }));
ok(findCompaction(W([22000, 82000, 82500, 25000]))?.at === 3, 'a drop below half the running peak is found at that call');
ok(findCompaction(W([22000, 82000, 50000]))?.at === undefined, 'a drop to more than half the peak is not a compaction');
ok(findCompaction(W([30000, 365000, 40000, 300000, 120000]))?.at === 2, 'the first compaction, not a later one');
{ const c = findCompaction(W([30000, 365000, 366000, 40000])); ok(c.before.window === 366000 && c.call.window === 40000 && c.peak === 366000, 'windows before and after and the peak recorded'); }
ok(findCompaction(W([])) === null && findCompaction(W([100])) === null, 'no calls, one call: none');

// ---- the auto point (job one's ABC: A3 is step 6, A6 step 9, B3 step 12) ----
const steps = ['F1', 'F2', 'F3', 'A1', 'A2', 'A3', 'A4', 'A5', 'A6', 'B1', 'B2', 'B3', 'B4', 'B5', 'B6', 'C1', 'C2', 'C3', 'C4', 'C5', 'C6'];
const cands = ['A3', 'A6', 'B3', 'B6', 'C3', 'C6'];
const ends = (k, per = 35000, base = 25000) => Object.fromEntries(steps.slice(0, k).map((s, i) => [s, base + i * per]));
{ const d = decidePoint({ X: 'A3', steps, candidates: cands, stepEnds: ends(5), compactAt: 368000, compacted: false });
  ok(!d.copies && d.W === 165000 && d.g === 35000 && d.next === 'A6' && d.k === 3, `A3 at 35 K a step: no copies (${d.why})`); }
{ const d = decidePoint({ X: 'A6', steps, candidates: cands, stepEnds: ends(8), compactAt: 368000, compacted: false });
  ok(d.copies && d.next === 'B3', `A6 at 35 K a step: copies (${d.why})`); }
{ const e = ends(5); e.A2 = e.A1 + 70000; // one step grew 70 K: the largest growth is used, so A3 is chosen
  const d = decidePoint({ X: 'A3', steps, candidates: cands, stepEnds: e, compactAt: 368000, compacted: false });
  ok(d.copies && d.g === 70000, `the largest growth decides (conservative): ${d.why}`); }
ok(decidePoint({ X: 'A6', steps, candidates: cands, stepEnds: ends(8), compactAt: 368000, compacted: true }).copies === false, 'after a compaction: no copies');
ok(decidePoint({ X: 'C6', steps, candidates: cands, stepEnds: ends(20), compactAt: 368000, compacted: false }).copies === true, 'the last candidate: copies');

// ---- repair 1: places ----
const formText = 'not filed\nrefused (form): what it rests on: a place or a trace item';
const namesText = "not filed\nrefused (names): place 'bin/nope' is in neither map (the commit's, the work tree's)\n  nearest to 'bin/nope': bin/tool";
const namesDq = 'not filed\nrefused (names): place "it\'s/x" is in neither map (the commit\'s, the work tree\'s)';
ok(JSON.stringify(placeOnlyRefusal(formText)) === '{"unknown":[]}', 'the form refusal for no place is a place-only refusal');
ok(JSON.stringify(placeOnlyRefusal(namesText)) === '{"unknown":["bin/nope"]}', 'a place in neither map is a place-only refusal, its name read');
ok(placeOnlyRefusal(namesDq)?.unknown[0] === "it's/x", "a name quoted with \" by Python's repr is read");
ok(placeOnlyRefusal("not filed\nrefused (names): trace path 'x.js' is in neither map (the commit's, the work tree's)") === null, 'a trace refusal is not place-only');
ok(placeOnlyRefusal(namesText + "\nrefused (names): trace path 'x.js' is in neither map") === null, 'place and trace refused: not place-only');
ok(placeOnlyRefusal('not filed: it may contradict 1 held entry:') === null && placeOnlyRefusal('filed e1 (unconfirmed)') === null, 'a contradiction or a filing is not place-only');
{ const lines = ['{"kind":"fact","claim":"a","body":"b"}', '{"kind":"fact","claim":"c","places":[]}', '{"kind":"fact","claim":"d","places":["bin/tool"]}',
    '{"kind":"fact","claim":"e","trace":["bin/tool#x"]}', 'not json', '{"kind":"fact","claim":"f","places":"bin/"}'];
  const r = placeEntries(lines, ['bin/tool', 'test/t.test.mjs']);
  ok(r.placed.map((x) => x.n).join() === '1,2', 'only entries with no place and no trace are given the step\'s places');
  ok(JSON.parse(r.lines[0]).places.join() === 'bin/tool,test/t.test.mjs' && JSON.parse(r.lines[0]).body === 'b', 'the step\'s places added, the rest of the entry as written');
  ok(r.lines[2] === lines[2] && r.lines[3] === lines[3] && r.lines[4] === lines[4] && r.lines[5] === lines[5], 'the other entries untouched (a wrong form stays the copy\'s)'); }
ok(JSON.parse(replaceUnknownPlaces('{"kind":"fact","claim":"a","places":["bin/nope","bin/tool"]}', ['bin/nope'], ['.'])).places.join() === 'bin/tool', 'an unknown place dropped, a known one kept');
ok(JSON.parse(replaceUnknownPlaces('{"kind":"fact","claim":"a","places":["bin/nope"]}', ['bin/nope'], ['bin/tool'])).places.join() === 'bin/tool', 'none left: the step\'s places');
ok(entryLines('[{"a":1},{"b":2}]').length === 2 && entryLines('{"a":1}\n{"b":2}\n').length === 2 && entryLines('').length === 0, 'entry lines read as ctt-fresh reads them');

// ---- params and the resume check ----
const scratch = 'C:/ctt-runs/stage1-pre/toy/unit';
fs.mkdirSync(`${scratch}/jobs/toyj/prompts`, { recursive: true });
fs.writeFileSync(`${scratch}/jobs/toyj/JOB.json`, JSON.stringify({ id: 'toyj', foundation: ['T1'], sets: { A: ['T2', 'T3', 'T4'] }, orders: ['A'], rules: [], points: { A: ['T3', 'T4'] } }));
// params() is not exported: its refusals are read through the command line; the resume check through Run.init
const cli = (args) => spawnSync(process.execPath, [RUNNER, ...args], { encoding: 'utf8' });
{ const r = cli(['run', '--donor', 'u1', '--job', `${scratch}/jobs/toyj`, '--order', 'A', '--root', scratch, '--points', 'auto-before-compaction', '--autocompact', '100000', '--three']);
  ok(r.status !== 0 && /needs --compact-at/.test(r.stderr), 'auto points with a window other than 400,000 need --compact-at'); }
{ const r = cli(['run', '--donor', 'u2', '--job', `${scratch}/jobs/toyj`, '--order', 'A', '--root', scratch, '--window-guard', 'x', '--three']);
  ok(r.status !== 0 && /--window-guard is a number/.test(r.stderr), 'a bad --window-guard is refused'); }
// the resume check: a state written with one value refuses a call that names another
{ const R = `${scratch}/runs/u3`; fs.rmSync(R, { recursive: true, force: true }); fs.mkdirSync(R, { recursive: true });
  const base = { donor: 'u3', job: 'toyj', order: 'A', model: 'm', effort: 'high', autocompact: '400000', three: true, steps: ['T1'], points: [], copies: {} };
  fs.writeFileSync(`${R}/state.json`, JSON.stringify({ params: { ...base, untilCompaction: true, windowGuard: 400000, pointsMode: 'fixed', compactAt: null }, done: {}, attempts: {} }));
  const r1 = new Run({ ...base, root: scratch, untilCompaction: false, windowGuard: 400000, pointsMode: 'fixed', compactAt: null });
  let msg = ''; try { r1.init(); } catch (e) { msg = String(e.message); }
  ok(/untilCompaction/.test(msg), 'a resume that drops --until-compaction is refused');
  const r2 = new Run({ ...base, root: scratch, untilCompaction: true, windowGuard: 400000, pointsMode: 'fixed', compactAt: null });
  let msg2 = ''; try { r2.init(); } catch (e) { msg2 = String(e.message); }
  ok(msg2 === '', 'the same parameters resume'); }

// ---- repair 3: the guard's fault and the manifest's compaction route (no process started) ----
{ const R = `${scratch}/runs/u4`; fs.rmSync(R, { recursive: true, force: true });
  const r = new Run({ donor: 'u4', root: scratch, autocompact: '400000', windowGuard: 400000, model: 'claude-opus-5-5' });
  r.W = `${scratch}/work/u4`; fs.mkdirSync(`${r.W}/.claude`, { recursive: true }); fs.writeFileSync(`${r.W}/.claude/settings.json`, '{"x":1}');
  fs.mkdirSync(R, { recursive: true }); fs.writeFileSync(`${R}/common.json`, '{"autoMemoryEnabled":false}');
  const route = r.compactionRoute(`${R}/common.json`, ['CLAUDE_CODE_AUTO_COMPACT_WINDOW', 'PATHX']);
  ok(route.via === 'flag' && route.flag.join(' ') === '--autocompact 400000' && route.settings_compaction_keys.length === 0 && route.project_settings[0].compaction_keys.length === 0 &&
    route.env_compaction_vars_removed.join() === 'CLAUDE_CODE_AUTO_COMPACT_WINDOW', 'the compaction route per process: the flag, no settings key, the removed variable named');
  fs.writeFileSync(`${r.W}/.claude/settings.json`, '{"modelSettings":{"claude-opus-5-5":{"autoCompactWindow":300000}}}');
  ok(r.compactionRoute(`${R}/common.json`, []).via === 'flag and settings', 'a project settings key is seen');
  const f = r.classify({ text: '', stream_err: `${R}/none.err`, result: { subtype: 'success', is_error: false }, slept: [], rate_limits: [], setting_faults: [],
    window_guard: { window: 401234, guard: 400000, message_id: 'msg_x', first_strike: { window: 400500 } } });
  ok(f.kind === 'window-guard' && f.stop === true && /did not apply/.test(f.detail), 'a guard hit is a stopping set-up fault with a plain message'); }

// ---- repairs 2 and 3 on the recorded toy streams of REPAIR-2 (rr-comp1: Haiku, --autocompact 100000) ----
const TOY = 'C:/ctt-runs/stage1-pre/toy/runs/rr-comp1';
if (fs.existsSync(`${TOY}/streams/T1-stay-0-a1-step.jsonl`)) {
  const L = (f) => fs.readFileSync(f, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l));
  const steps = L(`${TOY}/steps.jsonl`);
  const proc = (step) => steps.find((s) => s.step === step && s.future === 'stay').processes[0];
  const stream = (label) => ({ lines: L(`${TOY}/streams/${label}.jsonl`), rx: JSON.parse(fs.readFileSync(`${TOY}/streams/${label}.rx.json`, 'utf8')) });
  const t1 = stream('T1-stay-0-a1-step');
  const b1 = boundariesOf(t1.lines, t1.rx, Date.parse(proc('T1').started));
  ok(b1.length === 1 && b1[0].trigger === 'auto' && b1[0].pre_tokens === 111704 && b1[0].at > '2026-12-11T09:58:26.515Z' && b1[0].at < '2026-12-11T09:58:42.830Z',
    `T1's compact_boundary read with its receipt time ${b1[0]?.at}, between the 94 K call and the next`);
  const calls = L(`${TOY}/calls.jsonl`).filter((c) => c.future === 'stay' && !c.message_id.startsWith('rest:'))
    .map((c) => ({ step: c.step, process: c.process, message_id: c.message_id, t: c.rx_end ?? c.time, window: windowOf(c) }));
  ok(findCompaction(calls)?.call.step === 'T2', 'the half-peak rule alone misses T1\'s compaction (94,285 -> 56,388) and names T2: the fault found live');
  const withAt = findDonorCompaction(calls, b1.map((b) => ({ process: 'T1-stay-0-a1-step', ...b })));
  ok(withAt?.call.step === 'T1' && withAt.before.window === 94285 && withAt.call.window === 56388 && /compact_boundary/.test(withAt.found_by),
    `with the marker (receipt time): T1, ${withAt?.before.window} -> ${withAt?.call.window}, ${withAt?.call.message_id}`);
  const noAt = findDonorCompaction(calls, [{ process: 'T1-stay-0-a1-step', at: null, trigger: 'auto' }]);
  ok(noAt?.call.message_id === withAt?.call.message_id, 'with the marker from a record without a receipt time (stage-0 form): the same call');
  ok(findDonorCompaction(calls.filter((c) => c.step === 'T1').slice(0, 2), []) === null, 'no marker and no drop: none');
  // the guard on the real streams: one call past the trigger then a compaction is no hit; two calls past with none between is
  const replay = (s, guard, past) => { const f = guardWatch(guard, past); for (const l of s.lines) { const h = f(l); if (h) return h; } return null; };
  ok(replay(t1, 60000, 0) === null, 'T1 at a 60 K guard: 94 K is a first strike, the compaction follows (then 56 K), no hit');
  ok(replay(t1, 50000, 0)?.window === 56721, 'T1 at a 50 K guard: the windows after the compaction (56,388, 56,721) are two calls past it: hit');
  const t2 = stream('T2-stay-0-a1-step');
  const h2 = replay(t2, 55000, 57170);
  ok(h2 && h2.window === 57391 && h2.first_strike.window === 57170, `T2 at a 55 K guard after T1 ended at 57,170: hit at its first call (${h2?.window})`);
  ok(replay(t2, 80000, 57170) === null, 'T2 at an 80 K guard: one call past (no second before the compaction), no hit');
  const g2 = 'C:/ctt-runs/stage1-pre/toy/runs/rr-guard1/streams/T1-stay-0-a2-step';
  if (fs.existsSync(`${g2}.jsonl`)) {
    const s = { lines: L(`${g2}.jsonl`) };
    const f = guardWatch(50000, 0); let h = null; let strikes = 0;
    for (const l of s.lines) { h = f(l) || h; if (l.type === 'assistant' && l.message?.usage && windowOf({ input: l.message.usage.input_tokens, cache_creation: l.message.usage.cache_creation_input_tokens, cache_read: l.message.usage.cache_read_input_tokens }) > 50000) strikes++; }
    ok(h === null && strikes >= 1, 'the first guard run (one strike, then stopped by the first version) is a first strike only under the two-strike rule');
  }
}

// ---- repair 1 against her real gate ----
if (process.argv.includes('--gate')) {
  const FRESH = path.resolve(HERE, '..', 'fresh', 'ctt-fresh.mjs');
  const BASE = 'C:/ctt-runs/stage1-pre/toy/gate-test';
  const donor = `rrgate${Date.now() % 100000}`;
  const env = { ...process.env, CTT_BASE: BASE, MSYS_NO_PATHCONV: '1' };
  const fr = (...a) => { const r = spawnSync(process.execPath, [FRESH, ...a], { encoding: 'utf8', env, maxBuffer: 64 << 20 }); try { return JSON.parse(r.stdout); } catch { return { error: r.stdout + r.stderr }; } };
  const job = `${BASE}/job`; fs.mkdirSync(`${job}/prompts`, { recursive: true });
  fs.writeFileSync(`${job}/JOB.json`, JSON.stringify({ id: 'gatej', foundation: ['S1'], sets: { A: ['S2'] }, orders: ['A'], rules: [], points: { A: [] } }));
  fs.writeFileSync(`${job}/opening.md`, '# The job\n'); fs.writeFileSync(`${job}/prompts/S1.md`, 'Step S1.\n'); fs.writeFileSync(`${job}/prompts/S2.md`, 'Step S2. Add a command.\n');
  const work = `${BASE}/work/${donor}`; fs.mkdirSync(`${work}/lib`, { recursive: true });
  const g = (...a) => { const r = spawnSync('git', ['-C', work, ...a], { encoding: 'utf8' }); if (r.status) throw new Error(r.stderr); return r.stdout.trim(); };
  fs.writeFileSync(`${work}/lib/index.js`, 'export const a = 1;\n');
  g('init', '-q', '-b', 'main'); g('config', 'user.name', 'ctt donor'); g('config', 'user.email', 'donor@ctt.invalid'); g('config', 'core.autocrlf', 'false');
  g('add', '-A'); g('commit', '-q', '-m', 'start');
  const base = g('rev-parse', 'HEAD');
  // the step adds only bin/ and a test, no lib/ file: job two's A6 and C6
  fs.mkdirSync(`${work}/bin`); fs.mkdirSync(`${work}/test`);
  fs.writeFileSync(`${work}/bin/tool`, '#!/usr/bin/env node\nconsole.log(1);\n'); fs.writeFileSync(`${work}/test/t.test.mjs`, 'import "node:test";\n');
  g('add', '-A'); g('commit', '-q', '-m', '[S2] add a command');
  const head = g('rev-parse', 'HEAD');
  const s = fr('setup', donor, '--job', job, '--work', work, '--transcripts', `${BASE}/transcripts`);
  ok(!s.error && s.ready, `her daemon up (${s.container || s.error})`);
  try {
    const places = stepPlaces(work, base, head);
    ok(places.join() === 'bin/tool,test/t.test.mjs', `the step's places from its commit: ${places.join(', ')}`);
    ok(stepPlaces(work, head, head).join() === '.', 'a step with no commit: the whole repository');
    const ef = `${BASE}/entries/${donor}`; fs.mkdirSync(ef, { recursive: true });
    const raw = [JSON.stringify({ kind: 'decision', claim: 'The command lives in bin/tool and is tested by test/t.test.mjs', body: 'added in S2' }),
      JSON.stringify({ kind: 'finding', claim: 'The lint command reads stdin', body: 'b', places: ['bin/nope'] }),
      JSON.stringify({ kind: 'convention', claim: 'Commands are plain node scripts', body: 'b', places: ['bin/'] })];
    // before the repair: the entry with no place is refused
    fs.writeFileSync(`${ef}/raw.jsonl`, raw[0] + '\n');
    const b = fr('file', donor, 'S2', `${ef}/raw.jsonl`, '--commit', head, '--session', 'copy-raw');
    ok(b.entries?.[0]?.outcome === 'refused' && placeOnlyRefusal(b.entries[0].text) !== null, `as written (no place): refused by her gate: ${String(b.entries?.[0]?.text).split('\n')[1]}`);
    // the repair, first filing
    const pe = placeEntries(raw, places);
    fs.writeFileSync(`${ef}/S2.filed.jsonl`, pe.lines.join('\n') + '\n');
    const a = fr('file', donor, 'S2', `${ef}/S2.filed.jsonl`, '--commit', head, '--session', 'copy-S2');
    const o = (a.entries || []).map((e) => e.outcome);
    ok(o[0] === 'filed', `with the step's places: filed (${a.entries?.[0]?.entry})`);
    ok(o[2] === 'filed', 'a folder place (bin/) the map knows: filed as written');
    ok(o[1] === 'refused' && JSON.stringify(placeOnlyRefusal(a.entries[1].text)) === '{"unknown":["bin/nope"]}', 'a place in neither map: refused, read as place-only (it goes back to the copy once)');
    // after the copy was told once and wrote it again unchanged: the runner's last filing
    const po = placeOnlyRefusal(a.entries[1].text);
    const l3 = replaceUnknownPlaces(pe.lines[1], po.unknown, places);
    fs.writeFileSync(`${ef}/S2.placed.jsonl`, l3 + '\n');
    const c = fr('file', donor, 'S2', `${ef}/S2.placed.jsonl`, '--commit', head, '--session', 'copy-S2');
    ok(c.entries?.[0]?.outcome === 'filed', `still refused after the copy was told: filed at the step's places (${c.entries?.[0]?.entry})`);
    // what a fresh window is then given: the start's packet lists the filed entries as hints (same path as every entry)
    const st = fr('start', donor, 'S3x', '--prompt', `${job}/prompts/S2.md`);
    const pk = st.packet_file ? fs.readFileSync(st.packet_file, 'utf8') : '';
    ok(/bin\/tool and is tested/.test(pk) && /Commands are plain node scripts/.test(pk), 'the placed entry reaches the start packet as the others do');
    fs.writeFileSync(`${BASE}/gate-test-${donor}.json`, JSON.stringify({ donor, places, before: b, first: a, last: c, packet_file: st.packet_file }, null, 1));
  } finally {
    const t = fr('teardown', donor);
    ok(t.removed === true, 'daemon torn down');
  }
}

console.log(`\n${n - bad} of ${n} held${bad ? `; ${bad} FAILED` : ''}`);
process.exit(bad ? 1 : 0);
