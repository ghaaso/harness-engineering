// unseen-run-session.mjs (12 Dec 2026): the runner of 11 December (run-session-resume.mjs: the same binary, model, settings,
// tools, request on standard input) with three changes: the run root is kit-plain-unseen; at the cut the whole process tree
// is stopped (taskkill /T), not only claude.exe, and the record says whether the cut ended it; the program and its
// arguments can be replaced by UNSEEN_TEST_PROGRAM / UNSEEN_TEST_ARGS (a JSON array) to try the cut on a dummy command.
// usage: node unseen-run-session.mjs <label> <work folder> <prompt file> <timeout minutes>
// Writes <runs>/logs/<label>.stream.jsonl, .err and one line to <runs>/logs/sessions.jsonl.
import { spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';

const PROGRAM = process.env.UNSEEN_TEST_PROGRAM || 'C:/Users/User/AppData/Local/Claude-Data/claude_pzs8sxrjxfjjc/claude-code/2.1.337/898e4a1935ae/claude.exe';
const MODEL = 'claude-opus-5-5';
const RUNS = 'C:/Users/User/Documents/projects/research-runs/kit-plain-unseen';
const [label, work, promptFile, tmin] = process.argv.slice(2);
if (!label || !work || !promptFile || !tmin) { console.error('usage: node unseen-run-session.mjs <label> <work> <prompt file> <timeout min>'); process.exit(2); }
const prompt = fs.readFileSync(promptFile, 'utf8');
const settings = path.join(RUNS, 'tools', 'session-settings.json');
const logs = path.join(RUNS, 'logs'); fs.mkdirSync(logs, { recursive: true });
const env = {};
for (const [k, v] of Object.entries(process.env)) if (!/^(CLAUDE|ANTHROPIC_|AI_AGENT)/i.test(k)) env[k] = v;
env.MSYS_NO_PATHCONV = '1';
// 13 Dec 2026: non-interactive mode stops background helpers 10 minutes after the main session's last turn (run 02-B-W2 was spoiled
// by it: helpers stopped at 16.6 min, main session never woken). The subject is plain Claude Code as someone watching it would get
// it, so the wait ceiling is lifted (the variable the tool's own message names); every other CLAUDE variable is still stripped.
env.CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS = '0';
let args = ['-p', '--model', MODEL, '--output-format', 'stream-json', '--verbose', '--strict-mcp-config',
  '--setting-sources', 'project', '--settings', settings,
  '--permission-mode', 'acceptEdits', '--allowedTools', 'Bash', 'PowerShell', 'Edit', 'Write'];
if (process.env.UNSEEN_TEST_ARGS) args = JSON.parse(process.env.UNSEEN_TEST_ARGS);
const out = fs.openSync(path.join(logs, `${label}.stream.jsonl`), 'w');
let err = ''; let buf = ''; let sid = null; let result = null; let cut = false;
const t0 = Date.now(); const spawned = new Date(t0).toISOString();
const ch = spawn(PROGRAM, args, { cwd: work, env, stdio: ['pipe', 'pipe', 'pipe'], windowsHide: true });
ch.stdin.end(prompt, 'utf8');
fs.writeFileSync(path.join(logs, `${label}.pid`), String(ch.pid));
const timer = setTimeout(() => { cut = true; spawnSync('taskkill', ['/PID', String(ch.pid), '/T', '/F'], { windowsHide: true }); }, Number(tmin) * 60_000);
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
  const rec = { label, work, session_id: sid, spawned, ended: new Date().toISOString(), wall_ms: Date.now() - t0, exit: code, cut,
    transcript: tr && fs.existsSync(tr) ? tr : null, result: result?.subtype ?? null, turns: result?.num_turns ?? null,
    is_error: result?.is_error ?? null };
  fs.appendFileSync(path.join(logs, 'sessions.jsonl'), JSON.stringify(rec) + '\n');
  console.log(JSON.stringify(rec));
});
