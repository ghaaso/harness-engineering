// unseen-token-watch.mjs (12 Dec 2026): the token stop of the B-W2 run. Each INTERVAL seconds it sums the tokens of every
// .jsonl under <transcript folder> (subagent transcripts included) once per message id (input + cache creation + cache read +
// output, as c2-tokens.mjs does), appends "<utc> <total>" to <log>, and when the total reaches <limit> it stops the process
// tree of the pid in <pid file> (taskkill /T /F) and writes <log>.stopped. It exits when that pid is gone or after the stop.
// usage: node unseen-token-watch.mjs <transcript folder> <pid file> <limit tokens> <interval seconds> <log file>
import { readdirSync, readFileSync, statSync, existsSync, appendFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
const [root, pidFile, limit, interval, log] = process.argv.slice(2);
if (!log) { console.error('usage: node unseen-token-watch.mjs <folder> <pid file> <limit> <interval s> <log>'); process.exit(2); }
const files = (d) => { let o = []; if (!existsSync(d)) return o; for (const n of readdirSync(d)) { const p = join(d, n); const s = statSync(p); if (s.isDirectory()) o = o.concat(files(p)); else if (n.endsWith('.jsonl')) o.push(p); } return o; };
const total = () => {
  const seen = new Map();
  for (const f of files(root)) for (const line of readFileSync(f, 'utf8').split('\n')) {
    if (!line.trim()) continue; let o; try { o = JSON.parse(line); } catch { continue; }
    const m = o.message; if (!m || !m.usage || m.role !== 'assistant') continue;
    const k = m.id || o.uuid; const p = seen.get(k);
    if (!p || (m.usage.output_tokens || 0) >= (p.output_tokens || 0)) seen.set(k, m.usage);
  }
  let t = 0; for (const u of seen.values()) t += (u.input_tokens || 0) + (u.cache_creation_input_tokens || 0) + (u.cache_read_input_tokens || 0) + (u.output_tokens || 0);
  return t;
};
const alive = (pid) => { const r = spawnSync('tasklist', ['/FI', `PID eq ${pid}`, '/NH'], { encoding: 'utf8', windowsHide: true }); return new RegExp(`\\b${pid}\\b`).test(r.stdout || ''); };
const tick = () => {
  const pid = existsSync(pidFile) ? readFileSync(pidFile, 'utf8').trim() : null;
  const t = total(); appendFileSync(log, `${new Date().toISOString()} ${t}\n`);
  if (t >= Number(limit)) {
    if (pid) spawnSync('taskkill', ['/PID', pid, '/T', '/F'], { windowsHide: true });
    writeFileSync(log + '.stopped', `${new Date().toISOString()} total ${t} limit ${limit} pid ${pid}\n`); process.exit(0);
  }
  if (pid && !alive(pid)) { appendFileSync(log, `${new Date().toISOString()} pid ${pid} gone\n`); process.exit(0); }
};
tick(); setInterval(tick, Number(interval) * 1000);
