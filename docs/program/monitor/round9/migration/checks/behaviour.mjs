// The behaviour checks C-001 to C-004 (the `fix` group of the checks' own driver checks/work/src/shoot.mjs, today's
// tool/src/shoot.mjs as fp-M3 repaired it under fp1-0011, so its shots land in checks/work/shots), and C-020 (the layouts
// of tool/src/build.mjs, copied as checks/layouts.mjs).
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { HERE, TOOL, ROUND9, run, sleep, cannot, targets } from './lib.mjs';
import { sides, sweepsFloor } from './floors.mjs';

const WORK = path.join(HERE, 'work');

// Starts the target and returns { url, stop }. Today: node tool/server.mjs (the replay). Build: its program, at targets.json build.pageUrl.
async function startTarget(ctx) {
  const t = targets();
  if (ctx.target === 'today') {
    const port = Number((t.today || {}).port) || 7419, url = 'http://127.0.0.1:' + port + '/';
    const p = spawn(process.execPath, [path.join(TOOL, 'server.mjs')], { env: { ...process.env, PORT: String(port) }, stdio: 'ignore', windowsHide: true });
    for (let i = 0; i < 60; i++) { try { if ((await fetch(url)).ok) return { url, stop: () => p.kill() }; } catch { /* not up yet */ } await sleep(500); }
    p.kill(); cannot("today's server did not answer on port " + port);
  }
  const b = t.build || {};
  if (!b.exe) cannot('not built: the Rust program is not built (targets.json build.exe is empty)');
  if (!fs.existsSync(b.exe)) cannot('not built: ' + b.exe + ' does not exist');
  if (!b.pageUrl) cannot('not built: targets.json build.pageUrl (how the checks reach the program page) is empty');
  const p = spawn(b.exe, b.args || [], { stdio: 'ignore', windowsHide: true, env: { ...process.env, ...ENV } });
  for (let i = 0; i < 60; i++) { try { if ((await fetch(b.pageUrl)).ok) return { url: b.pageUrl, stop: () => p.kill() }; } catch { /* not up yet */ } await sleep(500); }
  p.kill(); cannot('the Rust program did not answer at ' + b.pageUrl);
}

const fixOnce = new Map(); let ENV = {};   // step 0.4: one fix run per target (C-004 also runs today's tool with the build)
// The fix group once more, the program started with env added (FM-09.nonode: a PATH without node). Not kept.
export function fixRunWith(ctx, env) { ENV = env; return fixRunRaw(ctx).finally(() => { ENV = {}; }); }
// Runs the `fix` group once per run and target and keeps its text. { text }
export function fixRun(ctx) { const k = ctx.target === 'today' ? 'today' : 'build'; if (!fixOnce.has(k)) fixOnce.set(k, fixRunRaw(ctx)); return fixOnce.get(k); }
function fixRunRaw(ctx) {
  return (async () => {
    if (!fs.existsSync('C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe')) cannot('not installed: Microsoft Edge (the page checks drive headless Edge)');
    // step 0.4 (folded): shoot.mjs (unchanged) waits on animation frames with no time limit; with the session locked headless Edge
    // draws none and the group ran into the 900 s limit twice on 24 Nov. A locked session (the lock screen's LogonUI running) fails at once
    const lock = run('tasklist', ['/FI', 'IMAGENAME eq LogonUI.exe', '/NH'], { timeout: 20e3 });
    if (/LogonUI\.exe/i.test(lock.out)) cannot('the Windows session is locked (LogonUI.exe runs): headless Edge draws no frames, the fix group would hang');
    const target = await startTarget(ctx);
    try {
      // fp-M3b (fp1-0011): the page run uses the checks' own driver where the checks hold one. The copy brings today's
      // tool/src/shoot.mjs into checks/work/src so its shots go to checks/work/shots; the checks keep their own version of it
      // in the repository, repaired by fp-M3 under R-002 as approved (part 2, the step buttons #l2 and #l3, retired; each part
      // in its own guard), and copying today's file over it before every run threw that repair away. Today's file is copied,
      // unchanged, only where the checks hold none.
      fs.mkdirSync(path.join(WORK, 'src'), { recursive: true });
      const driver = path.join(WORK, 'src', 'shoot.mjs');
      if (!fs.existsSync(driver)) fs.copyFileSync(path.join(TOOL, 'src', 'shoot.mjs'), driver);
      const profile = fs.mkdtempSync(path.join(os.tmpdir(), 'checks-edge-'));
      const text = await new Promise((resolve) => {
        const c = spawn(process.execPath, [driver, profile, 'fix', target.url], { stdio: ['ignore', 'pipe', 'pipe'], windowsHide: true });
        let out = '', last = Date.now();
        c.stdout.on('data', (d) => { out += d; if (Date.now() - last > 60e3) { last = Date.now(); console.log('  ... page checks still running'); } });
        c.stderr.on('data', (d) => { out += d; });
        // step 0.4 (folded): the timeout names the last line shoot.mjs printed (where it hung), and the text is kept in work/
        const kill = setTimeout(() => { c.kill(); const ls = out.trim().split('\n'); out += '\nFAILED timed out after 900 s; last line: ' + (ls[ls.length - 1] || '(none)').slice(0, 160); }, 900e3);
        c.on('close', () => { clearTimeout(kill); try { fs.writeFileSync(path.join(WORK, 'fix-last-' + (ctx.target === 'today' ? 'today' : 'build') + '.txt'), out); } catch { /* kept only to read */ } resolve(out); });
      });
      if (/^FAILED /m.test(text)) cannot('the page run stopped: ' + /^FAILED (.*)$/m.exec(text)[1]);
      return { text };
    } finally { target.stop(); }
  })();
}
// Splits the text of the fix group into its parts and judges them.
export function judgeFix(text) {
  const parts = text.split(/^--- (\d)\./m);                              // [pre, '1', body, '2', body, '3', body]
  const body = {}; for (let i = 1; i < parts.length; i += 2) body[parts[i]] = parts[i + 1];
  const lines = (b) => (b || '').split('\n');
  const judged = (b) => lines(b).filter((l) => /^(ok   |WRONG)/.test(l));
  const errors = (b) => lines(b).filter((l) => /PAGE ERROR/.test(l)).length;
  const p1 = judged(body[1]), p2 = judged(body[2]);
  const p3 = lines(body[3]).filter((l) => /^(ok   |WRONG)/.test(l));
  const walks = p3.filter((l) => l.includes('| hook rows up to')), sweeps = p3.filter((l) => l.includes('| samples'));
  // step 0.4 (folded): the first WRONG line is in the value, so a failure says what was wrong
  const sum = (ls, want, e) => { const ok = ls.filter((l) => l.startsWith('ok')).length, w = ls.find((l) => l.startsWith('WRONG')); return { value: ok + ' of ' + want + ' as wanted, ' + e + ' page errors' + (ls.length < want ? ' (only ' + ls.length + ' ran)' : '') + (w ? ' (' + w.replace(/\s+/g, ' ').slice(0, 200) + ')' : ''), pass: ok === want && ls.length === want && e === 0 }; };
  // fp-B4: run.mjs's C-002 is now the remade steps of fp-page.mjs; 'C-002' here stays part 2 of today's fix group (the old
  // step buttons #l2 and #l3, which R-002 as approved removes), as fm-more.mjs's FM-01.picture and FM-09.nonode still read it
  return {
    'C-001': sum(p1, 11, errors(body[1])), 'C-002': sum(p2, 12, errors(body[2])),
    'C-003': sum(walks, 10, errors(body[3])), 'C-004': { ...sum(sweeps, 3, 0), sweeps: sweeps.map((l) => { try { return JSON.parse(/\| frames (\{.*\})\s*$/.exec(l)[1]); } catch { return null; } }).filter(Boolean) },
  };
}
// step 0.4 (r57-0083): C-004's frames against today's tool in the same run (its fix group run too); with --target today, against
// itself. The sweeps give no elapsed time, so missed refreshes are judged by C-006 and C-011 only.
export async function fixCheck(ctx, id) {
  const j = judgeFix((await fixRun(ctx)).text)[id]; if (id !== 'C-004') return j;
  const { same, ref } = sides(ctx), r = same ? j : judgeFix((await fixRun(ref)).text)['C-004'], f = sweepsFloor(j.sweeps, r.sweeps);
  return { value: j.value + '; ' + f.text + (same ? " (today's tool against itself)" : ''), pass: j.pass && j.sweeps.length === 3 && f.pass };
}

// C-020: the 88 layouts of build.mjs, copied (checks/layouts.mjs). Runs in a child so a throw cannot stop the runner.
export function layoutsCheck() {
  const r = run(process.execPath, [path.join(HERE, 'layouts.mjs')], { timeout: 140e3 });
  const m = /^(\d+) of (\d+) layouts ran clean/m.exec(r.out);
  if (!m) cannot('the layout run printed no result: ' + (r.err || r.out).trim().split('\n').slice(-1)[0]);
  return { value: m[1] + ' of ' + m[2] + ' layouts clean', pass: m[1] === m[2] && Number(m[2]) === 88 };
}
void ROUND9;
