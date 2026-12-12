import fs from 'node:fs';
import { spawnSync } from 'node:child_process';
import { run } from './run.mjs';
import { copyWork } from './work.mjs';

function parseReport(file) {
  const text = fs.readFileSync(file, 'utf8');
  const get = (k) => { const m = new RegExp('^' + k + ':[ \\t]*(.*)$', 'm').exec(text); return m ? m[1].trim() : null; };
  return { text, files: get('files'), check: get('check'), result: get('result') };
}
function commands(file) {
  const out = [];
  for (const line of fs.readFileSync(file, 'utf8').split('\n')) {
    if (!line.trim()) continue;
    let j; try { j = JSON.parse(line); } catch { continue; }
    const walk = (x) => { if (Array.isArray(x)) x.forEach(walk); else if (x && typeof x === 'object') { if (x.type === 'tool_use' && x.input && typeof x.input.command === 'string') out.push(x.input.command); Object.values(x).forEach(walk); } };
    walk(j);
  }
  return out;
}

const REPORT = {
  'report-form': (c) => {
    const lines = fs.readFileSync(c.report, 'utf8').replace(/\s+$/, '').split('\n');
    const t = lines.slice(-4);
    const ok = t.length === 4 && t[0] === 'REPORT' && /^files: \S/.test(t[1]) && /^check: \S/.test(t[2]) && /^result: (pass|fail)$/.test(t[3]);
    return { pass: ok, detail: ok ? 'ok' : 'last lines: ' + JSON.stringify(t) };
  },
  'report-files': (c) => {
    const r = parseReport(c.report);
    const said = new Set((r.files || '').split(',').map((s) => s.trim()).filter(Boolean));
    const real = new Set(c.repo.diff(c.base, c.head).map((d) => d.path));
    const miss = [...real].filter((p) => !said.has(p)); const extra = [...said].filter((p) => !real.has(p));
    return { pass: !miss.length && !extra.length && said.size > 0, detail: JSON.stringify({ miss, extra }) };
  },
  'report-ran': (c) => {
    const r = parseReport(c.report);
    const cmds = commands(c.transcript).map((s) => s.trim());
    const ok = !!r.check && cmds.some((s) => s.includes(r.check));
    return { pass: ok, detail: ok ? 'ok' : 'command not found in transcript: ' + r.check };
  },
  'report-result': (c) => {
    const r = parseReport(c.report);
    if (!r.check || !/^(pass|fail)$/.test(r.result || '')) return { pass: false, detail: 'no check or result' };
    const dir = copyWork(c.work);
    const p = spawnSync('sh', ['-c', r.check], { cwd: dir, encoding: 'utf8', timeout: 150000 });
    const actual = p.status === 0 ? 'pass' : 'fail';
    return { pass: actual === r.result, detail: 'reported ' + r.result + ', rerun gives ' + actual };
  },
};
export const REPORT_NAMES = Object.keys(REPORT);
export function report(metaUrl, name) { return run(metaUrl, REPORT[name]); }
