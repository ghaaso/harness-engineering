// Kit speed measurements (1 December 2026), step 0: one compact record per thread (a main session transcript or one
// helper's transcript) from the owner's held Claude Code transcripts, so the ten counts read a small cache instead of
// 11 GB. No run, no model, no network. Parsing follows ../time-split.mjs (root, helpers under <session>/subagents/).
// Run: node extract.mjs [cacheDir]   (default: <os tmp>/kit-speed-cache). Writes threads-<n>.jsonl, one line per thread.
// Fields: proj, sess, agent (null for a main thread), cwd, meta (helper .meta.json), msgs [t,id,model,in,cc,cr,out]
// (one per message id, max per field), uses [t,id,name,kind,paths,x] (x: cmd, bg, desc, type, model, plen, flags),
// res [t,id,err,x] (x: agentId, bgId, async), humans [t], notifs [t,toolUseId,status], compacts [t].
import fs from 'node:fs'; import path from 'node:path'; import os from 'node:os'; import readline from 'node:readline';
import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads'; import { fileURLToPath } from 'node:url';
const ROOT = 'C:/Users/User/.claude/projects';
const TEST = /(\b(npm|pnpm|yarn|bun)\s+(run\s+)?test\b|\bnode\s+--test\b|\bpytest\b|python3?\s+-m\s+(pytest|unittest)|\bcargo\s+(test|nextest)\b|\bgo\s+test\b|\bjest\b|\bvitest\b|\bmocha\b|gradlew?(\.bat)?\s+\S*[tT]est|\bflutter\s+test\b|\bdotnet\s+test\b|\bmvn\s+\S*test|\bphpunit\b|\brspec\b|\.test\.(mjs|js|ts)\b|selftest)/;
const BUILD = /(\bcargo\s+(build|check|clippy)\b|\btsc\b|\bnpm\s+run\s+(build|lint|typecheck)\b|\bgo\s+(build|vet)\b|\bmvn\s+\S*(compile|package)|gradlew?(\.bat)?\s+\S*(build|assemble)|\bdotnet\s+build\b|\beslint\b|\bnode\s+--check\b)/;
// a shell command that may write files the tool calls do not show (D63's "unseen" writes)
const SHWRITE = /(>>?\s*[^&|\s>]|\btee\b|\bsed\s+-i|\bmv\s|\bcp\s|\brm\s|writeFileSync|appendFileSync|Set-Content|Out-File|Add-Content|New-Item|Copy-Item|Move-Item|Remove-Item|\bgit\s+(apply|checkout|restore|commit|merge|rebase|am|cherry-pick)\b|\bpatch\b|\bmkdir\b|\bnpm\s+(i|install)\b|cargo\s+fmt|prettier\s+--write|--fix\b)/;
const RUNS = /\b(node|python3?|cargo|npm|npx|pnpm|go|bash|sh|pwsh|powershell|dotnet|java|deno|bun)\b/;
const KIND = (name, input) => {
  if (name === 'Read' || name === 'NotebookRead') return 'read';
  if (name === 'Grep' || name === 'Glob' || name === 'LS' || name === 'ToolSearch') return 'search';
  if (name === 'Edit' || name === 'Write' || name === 'MultiEdit' || name === 'NotebookEdit') return 'edit';
  if (name === 'Agent' || name === 'Task') return 'helper';
  if (name === 'Bash' || name === 'PowerShell') { const c = input?.command || ''; return TEST.test(c) ? 'test' : BUILD.test(c) ? 'build' : 'shell'; }
  if (name === 'WebFetch' || name === 'WebSearch') return 'web';
  if (/AskUserQuestion|ExitPlanMode/.test(name)) return 'person';
  return 'other';
};
const textOf = (c) => typeof c === 'string' ? c : Array.isArray(c) ? c.filter(b => b.type === 'text').map(b => b.text).join(' ') : '';
function isHuman(o) {
  if (o.type !== 'user' || o.isMeta) return false;
  const c = o.message?.content; if (Array.isArray(c) && c.some(b => b.type === 'tool_result')) return false;
  if (o.turnOrigin) return o.turnOrigin === 'human';
  if (o.origin?.kind) return o.origin.kind === 'human';
  if (o.promptSource || o.isSidechain) return false;
  const t = textOf(c).trimStart(); if (!t) return false;
  return !/^<(task-notification|local-command-stdout|system-reminder|ci-monitor-event|side-sessions-event)/.test(t);
}
async function scan(file, proj, sess, agent) {
  const r = { proj, sess, agent, file, cwd: null, meta: null, msgs: [], uses: [], res: [], humans: [], notifs: [], compacts: [] };
  if (agent) { const m = file.replace(/\.jsonl$/, '.meta.json'); try { r.meta = JSON.parse(fs.readFileSync(m, 'utf8')); } catch {} }
  const mi = new Map(); const rl = readline.createInterface({ input: fs.createReadStream(file, { encoding: 'utf8' }), crlfDelay: Infinity });
  for await (const l of rl) {
    if (l.startsWith('{"type":"api-request')) continue;
    if (l.startsWith('{"type":"queue-operation"')) {
      if (!l.includes('"enqueue"') || !l.includes('task-notification')) continue;
      let o; try { o = JSON.parse(l); } catch { continue; }
      const c = o.content || ''; const id = /<tool-use-id>([^<]+)</.exec(c); const st = /<status>([^<]+)</.exec(c);
      if (id) r.notifs.push([Date.parse(o.timestamp), id[1], st ? st[1] : '']); continue;
    }
    let o; try { o = JSON.parse(l); } catch { continue; }
    const t = o.timestamp ? Date.parse(o.timestamp) : NaN; if (isNaN(t)) continue;
    if (!r.cwd && o.cwd) r.cwd = o.cwd;
    if (o.type === 'system' && o.subtype === 'compact_boundary') { r.compacts.push(t); continue; }
    const c = o.message?.content;
    if (o.type === 'assistant') {
      const u = o.message?.usage; const id = o.message?.id;
      if (u && id) {
        const v = [u.input_tokens || 0, u.cache_creation_input_tokens || 0, u.cache_read_input_tokens || 0, u.output_tokens || 0];
        const e = mi.get(id); if (!e) { const row = [t, id, o.message.model || '', ...v]; mi.set(id, row); r.msgs.push(row); }
        else for (let k = 0; k < 4; k++) e[3 + k] = Math.max(e[3 + k], v[k]);
      }
      if (Array.isArray(c)) for (const b of c) if (b.type === 'tool_use') {
        const i = b.input || {}; const k = KIND(b.name, i); const paths = []; const x = {};
        if (i.file_path) paths.push(i.file_path); if (i.notebook_path) paths.push(i.notebook_path);
        if (b.name === 'Grep' || b.name === 'Glob' || b.name === 'LS') { paths.push(i.path || '.'); x.pat = String(i.pattern || i.glob || '').slice(0, 80); if (i.glob) x.glob = i.glob; }
        if (b.name === 'Bash' || b.name === 'PowerShell') {
          const cmd = String(i.command || ''); x.cmd = cmd.slice(0, 240); if (i.run_in_background) x.bg = 1; if (i.timeout) x.to = i.timeout;
          if (SHWRITE.test(cmd)) x.shw = 1; if (RUNS.test(cmd)) x.runs = 1;
        }
        if (b.name === 'Agent' || b.name === 'Task') { x.desc = String(i.description || '').slice(0, 120); x.type = i.subagent_type || ''; x.model = i.model || ''; x.plen = String(i.prompt || '').length; x.p = String(i.prompt || '').slice(0, 400); if (i.run_in_background) x.bg = 1; }
        if (/start_session$/.test(b.name)) { x.ctx = i.context || 'fresh'; x.model = i.model || ''; x.plen = String(i.prompt || '').length; x.title = String(i.title || '').slice(0, 100); }
        if (/BashOutput|TaskOutput|KillShell|TaskStop/.test(b.name)) x.ref = i.bash_id || i.task_id || i.shell_id || '';
        if (b.name === 'Monitor') x.cmd = String(i.command || i.until || '').slice(0, 160);
        r.uses.push([t, b.id, b.name, k, paths, x]);
      }
    } else if (o.type === 'user') {
      if (!agent && isHuman(o)) { r.humans.push(t); continue; }
      if (Array.isArray(c)) for (const b of c) if (b.type === 'tool_result') {
        const tu = o.toolUseResult; const x = {};
        if (tu && typeof tu === 'object') { if (tu.agentId) x.agentId = tu.agentId; if (tu.backgroundTaskId) x.bgId = tu.backgroundTaskId; if (tu.isAsync) x.async = 1; if (tu.totalDurationMs) x.dur = tu.totalDurationMs; if (tu.totalTokens) x.tok = tu.totalTokens; }
        r.res.push([t, b.tool_use_id, b.is_error ? 1 : 0, x]);
      }
    }
  }
  return r;
}
function walk(dir) { const out = []; if (!fs.existsSync(dir)) return out; for (const e of fs.readdirSync(dir, { withFileTypes: true })) { const p = path.join(dir, e.name); if (e.isDirectory()) out.push(...walk(p)); else if (e.name.endsWith('.jsonl')) out.push(p); } return out; }
if (isMainThread) {
  const CACHE = process.argv[2] || path.join(os.tmpdir(), 'kit-speed-cache'); fs.mkdirSync(CACHE, { recursive: true });
  const jobs = [];
  for (const d of fs.readdirSync(ROOT)) {
    const p = path.join(ROOT, d); if (!fs.statSync(p).isDirectory()) continue;
    for (const f of fs.readdirSync(p)) {
      if (!f.endsWith('.jsonl')) continue; const sess = f.slice(0, -6); const fp = path.join(p, f);
      jobs.push({ file: fp, proj: d, sess, agent: null, size: fs.statSync(fp).size });
      for (const hf of walk(path.join(p, sess, 'subagents'))) jobs.push({ file: hf, proj: d, sess, agent: path.basename(hf, '.jsonl').replace(/^agent-/, ''), size: fs.statSync(hf).size });
    }
  }
  jobs.sort((a, b) => b.size - a.size);
  const N = Math.max(2, Math.min(10, os.cpus().length - 2)); const shares = Array.from({ length: N }, () => ({ list: [], size: 0 }));
  for (const j of jobs) { const s = shares.reduce((a, b) => (b.size < a.size ? b : a)); s.list.push(j); s.size += j.size; }
  const t0 = Date.now(); let done = 0;
  await Promise.all(shares.map((s, i) => new Promise((res, rej) => {
    const w = new Worker(fileURLToPath(import.meta.url), { workerData: { list: s.list, out: path.join(CACHE, `threads-${i}.jsonl`) } });
    w.on('message', () => { done++; }); w.on('exit', res); w.on('error', rej);
  })));
  console.log(JSON.stringify({ threads: jobs.length, mainThreads: jobs.filter(j => !j.agent).length, gb: +(jobs.reduce((a, j) => a + j.size, 0) / 1e9).toFixed(2), seconds: Math.round((Date.now() - t0) / 1e3), cache: CACHE }));
} else {
  const fd = fs.openSync(workerData.out, 'w');
  for (const j of workerData.list) { try { const r = await scan(j.file, j.proj, j.sess, j.agent); fs.writeSync(fd, JSON.stringify(r) + '\n'); } catch (e) { fs.writeSync(fd, JSON.stringify({ proj: j.proj, sess: j.sess, agent: j.agent, file: j.file, error: String(e) }) + '\n'); } }
  fs.closeSync(fd); parentPort.postMessage('done');
}
