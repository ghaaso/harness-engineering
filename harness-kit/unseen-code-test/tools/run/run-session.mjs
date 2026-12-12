// run-session.mjs: one unattended plain Claude Code session on a prepared run folder.
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { usage, fail, claudeConfigDir } from './lib.mjs';

usage(`usage: node run-session.mjs <label> <run folder> <request file> [timeout minutes] [session id to resume] [--model <id>]
  Runs one session: claude -p --model <id> --output-format stream-json --verbose --strict-mcp-config
  --setting-sources project --settings <generated: WebFetch and WebSearch denied> --permission-mode acceptEdits
  --allowedTools Bash Edit Write, in <run folder>, the request file on standard input (a long request is over the
  command-line limit). Environment variables starting CLAUDE, ANTHROPIC_ or AI_AGENT are removed, except
  CLAUDE_CONFIG_DIR; then CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS=0 is set, so that non-interactive mode does not stop
  background helpers 10 minutes after the main session's last turn (FAULTS.md, entry 34). The model id defaults to claude-opus-5-5. The timeout defaults to 240 minutes.
  The program is "claude" on the PATH, or the file named by CLAUDE_BIN.
  Writes beside the run folder (in its parent folder): <label>.stream.jsonl, <label>.err, session-settings.json, and
  appends one line of record to sessions.jsonl: label, work, session id, spawned and ended (UTC), wall ms, exit,
  transcript path, result, turns. Prints that line. A resumed session adds its own line.`);

const raw = process.argv.slice(2); const pos = []; let model = 'claude-opus-5-5';
for (let i = 0; i < raw.length; i++) { if (raw[i] === '--model') model = raw[++i]; else pos.push(raw[i]); }
const [label, workArg, requestFile, tmin = '240', resumeId] = pos;
if (!label || !workArg || !requestFile) fail('usage: node run-session.mjs <label> <run folder> <request file> [timeout minutes] [session id to resume] [--model <id>]');
const work = path.resolve(workArg);
if (!fs.existsSync(work)) fail(`${work} does not exist`);
const prompt = fs.readFileSync(requestFile, 'utf8');
const logs = path.dirname(work);
const settings = path.join(logs, 'session-settings.json');
fs.writeFileSync(settings, JSON.stringify({ permissions: { deny: ['WebFetch', 'WebSearch'] } }));
const env = {};
for (const [k, v] of Object.entries(process.env)) if (k === 'CLAUDE_CONFIG_DIR' || !/^(CLAUDE|ANTHROPIC_|AI_AGENT)/i.test(k)) env[k] = v;
const args = ['-p', '--model', model, '--output-format', 'stream-json', '--verbose', '--strict-mcp-config',
  '--setting-sources', 'project', '--settings', settings, '--permission-mode', 'acceptEdits', '--allowedTools', 'Bash', 'Edit', 'Write'];
// A plain session's helpers go on running while someone watches; non-interactive mode stops them 10 minutes after the main
// session's last turn unless this ceiling is lifted (the variable the tool's own message names). FAULTS.md, entry 34.
env.CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS = '0';
if (resumeId) args.push('--resume', resumeId);
const out = fs.openSync(path.join(logs, `${label}.stream.jsonl`), 'w');
let err = '', buf = '', sid = null, result = null;
const t0 = Date.now(), spawned = new Date(t0).toISOString();
const ch = spawn(process.env.CLAUDE_BIN || 'claude', args, { cwd: work, env, stdio: ['pipe', 'pipe', 'pipe'], windowsHide: true, shell: process.platform === 'win32' && !process.env.CLAUDE_BIN });
ch.on('error', (e) => { console.error('could not start the Claude program: ' + e.message + ' (put it on the PATH or set CLAUDE_BIN)'); process.exit(1); });
ch.stdin.end(prompt, 'utf8');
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
  const projects = path.join(claudeConfigDir(), 'projects');
  const names = new Set([path.resolve(work)]); try { names.add(fs.realpathSync(work)); } catch {}
  let tr = null;
  if (sid) {
    for (const n of names) { const c = path.join(projects, n.replace(/[^a-zA-Z0-9]/g, '-'), `${sid}.jsonl`); if (fs.existsSync(c)) { tr = c; break; } }
    if (!tr && fs.existsSync(projects)) for (const d of fs.readdirSync(projects)) { const c = path.join(projects, d, `${sid}.jsonl`); if (fs.existsSync(c)) { tr = c; break; } }
  }
  const rec = { label, work, session_id: sid, spawned, ended: new Date().toISOString(), wall_ms: Date.now() - t0, exit: code,
    transcript: tr, result: result?.subtype ?? null, turns: result?.num_turns ?? null, is_error: result?.is_error ?? null };
  fs.appendFileSync(path.join(logs, 'sessions.jsonl'), JSON.stringify(rec) + '\n');
  console.log(JSON.stringify(rec));
});

var DONE
DONE
