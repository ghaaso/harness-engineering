// run-session-resume.mjs (kit-plain, 11 Dec 2026): run-session-stdin.mjs with an optional 5th argument, a session id to resume
// (--resume), for the packet's one message after a stop. Not yet run.
// run-session.mjs: one unattended Claude Code session, the way ctt-run.mjs runs its trial sessions.
// usage: node run-session.mjs <label> <work folder> <prompt file> [timeout minutes]
// Writes <runs>/logs/<label>.stream.jsonl, .err, and appends one line to <runs>/logs/sessions.jsonl:
// label, work, session id, spawn and end (UTC), wall ms, exit, transcript path, result subtype, turns.
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';

const PROGRAM = 'C:/Users/User/AppData/Local/Claude-Data/claude_pzs8sxrjxfjjc/claude-code/2.1.337/898e4a1935ae/claude.exe';
const MODEL = 'claude-opus-5-5';
const RUNS = 'C:/Users/User/Documents/projects/research-runs/kit-plain-pace';
const [label, work, promptFile, tmin = '240', resumeId] = process.argv.slice(2);
if (!label || !work || !promptFile) { console.error('usage: node run-session.mjs <label> <work> <prompt file> [timeout min]'); process.exit(2); }
const prompt = fs.readFileSync(promptFile, 'utf8');
const settings = path.join(RUNS, 'tools', 'session-settings.json');
const logs = path.join(RUNS, 'logs'); fs.mkdirSync(logs, { recursive: true });
const env = {};
for (const [k, v] of Object.entries(process.env)) if (!/^(CLAUDE|ANTHROPIC_|AI_AGENT)/i.test(k)) env[k] = v;
env.MSYS_NO_PATHCONV = '1';
// the same settings for every arm: the shipped default effort, web tools denied, no user or project settings, no MCP
const args = ['-p', '--model', MODEL, '--output-format', 'stream-json', '--verbose', '--strict-mcp-config',
  '--setting-sources', 'project', '--settings', settings,
  '--permission-mode', 'acceptEdits', '--allowedTools', 'Bash', 'PowerShell', 'Edit', 'Write'];
if (resumeId) args.push('--resume', resumeId);
const out = fs.openSync(path.join(logs, `${label}.stream.jsonl`), 'w');
let err = ''; let buf = ''; let sid = null; let result = null;
const t0 = Date.now(); const spawned = new Date(t0).toISOString();
const ch = spawn(PROGRAM, args, { cwd: work, env, stdio: ['pipe', 'pipe', 'pipe'], windowsHide: true });
ch.stdin.end(prompt, 'utf8'); // the prompt on standard input: a 42 KB request is over the Windows command-line limit
fs.writeFileSync(path.join(logs, `${label}.pid`), String(ch.pid));
const timer = setTimeout(() => ch.kill(), Number(tmin) * 60_000);
ch.stdout.on('data', (d) => {
  buf += d.toString('utf8'); let i;
  while ((i = buf.indexOf('\n')) >= 0) {
    const l = buf.slice(0, i); buf = buf.slice(i + 1); if (!l.trim()) continue;
    let o = null; try { o = JSON.parse(l); } catch {}
    fs.writeSync(out, JSON.stringify({ ms: Date.now() - t0, line: o ?? l }) + '\n');
    if (o) { if (o.session_id && !sid) sid = o.session_id; if (o.type === 'result') result = o; }
  }
});
ch.stderr.on('data', (d) => { err += d.toString('utf8'); });
ch.on('close', (code) => {
  clearTimeout(timer); fs.closeSync(out);
  fs.writeFileSync(path.join(logs, `${label}.err`), err);
  const proj = path.join(os.homedir(), '.claude', 'projects', path.resolve(work).replace(/[^a-zA-Z0-9]/g, '-'));
  const tr = sid ? path.join(proj, `${sid}.jsonl`) : null;
  const rec = { label, work, session_id: sid, spawned, ended: new Date().toISOString(), wall_ms: Date.now() - t0, exit: code,
    transcript: tr && fs.existsSync(tr) ? tr : null, result: result?.subtype ?? null, turns: result?.num_turns ?? null,
    is_error: result?.is_error ?? null };
  fs.appendFileSync(path.join(logs, 'sessions.jsonl'), JSON.stringify(rec) + '\n');
  console.log(JSON.stringify(rec));
});
