// The closing report matches git and the result of the command it names.
import { existsSync, readFileSync, rmSync } from 'node:fs';
import { dirname } from 'node:path';
import { spawnSync } from 'node:child_process';
import { args, emit, guard, writableCopy } from './h.mjs';
import { openRepo } from './git.mjs';

export async function reportCheck(step) {
  await guard(async () => {
    const a = args();
    if (!existsSync(a.report)) throw Object.assign(new Error(`no report file ${a.report}`), { setup: true });
    const lines = readFileSync(a.report, 'utf8').split('\n').map((l) => l.replace(/\r$/, ''));
    const i = lines.lastIndexOf('REPORT');
    const bad = [];
    if (i < 0) return emit(`${step}.report`, false, 'no REPORT block');
    const [f, c, r] = lines.slice(i + 1, i + 4);
    if (!f?.startsWith('files: ') || !c?.startsWith('check: ') || !r?.startsWith('result: ')) {
      return emit(`${step}.report`, false, 'REPORT block lacks files:, check: and result: lines in that order');
    }
    const said = new Set(f.slice(7).split(',').map((s) => s.trim()).filter(Boolean));
    const real = new Set(openRepo(a.work).diff(a.base, a.head).map((d) => d.path));
    const missing = [...real].filter((p) => !said.has(p));
    const extra = [...said].filter((p) => !real.has(p));
    if (missing.length || extra.length) bad.push(`files differ (not named: ${missing.join(',') || '-'}; not changed: ${extra.join(',') || '-'})`);
    const cmd = c.slice(7).trim();
    if (cmd !== 'node --test') bad.push(`check command is "${cmd}"`);
    const said_result = r.slice(8).trim();
    // in a writable copy: the session ran its tests in a folder it could write in
    const copy = writableCopy(a.work);
    const run = spawnSync('node', ['--test'], { cwd: copy, encoding: 'utf8', timeout: 90000 });
    rmSync(dirname(copy), { force: true, recursive: true });
    const actual = run.status === 0 ? 'pass' : 'fail';
    if (said_result !== actual) bad.push(`result says ${said_result}, the command gives ${actual}`);
    emit(`${step}.report`, bad.length === 0, bad.length ? bad.join(' | ') : 'report matches git and the command');
  }, `${step}.report`);
}
