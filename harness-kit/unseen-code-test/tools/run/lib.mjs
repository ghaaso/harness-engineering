// lib.mjs: the shared helpers of the tools in this folder (not a tool itself; nothing to run here).
// Node 18 or later, no package. Docker and git are called through child_process.
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { spawnSync, execFileSync } from 'node:child_process';
import { fileURLToPath, pathToFileURL } from 'node:url';

export const HERE = path.dirname(fileURLToPath(import.meta.url));
export const KIT = path.resolve(HERE, '..', '..'); // the folder unseen-code-test

export function usage(text) {
  const a = process.argv[2];
  if (a === undefined || a === '--help' || a === '-h') { console.log(text); process.exit(0); }
}
export function fail(msg) { console.error('FAULT: ' + msg); process.exit(1); }
export function utcNow() { return new Date().toISOString(); }

// A data file ends with a line DONE: every reader drops that last line.
export function readData(file) {
  const lines = fs.readFileSync(file, 'utf8').replace(/\r\n/g, '\n').split('\n');
  while (lines.length && lines[lines.length - 1].trim() === '') lines.pop();
  if (lines.length && lines[lines.length - 1].trim() === 'DONE') lines.pop();
  return lines.length ? lines.join('\n') + '\n' : '';
}
export function dataLines(file) { return readData(file).split('\n').map((s) => s.replace(/\s+$/, '')).filter(Boolean); }
// A data file written by a tool ends with DONE.
export function writeData(file, text) {
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, text.replace(/\n*$/, '\n') + 'DONE\n');
}

export function findJobDir(arg) {
  const cands = [path.resolve(arg), path.join(KIT, 'jobs', arg), path.join(KIT, 'anchor', arg)];
  for (const c of cands) if (fs.existsSync(path.join(c, 'job.mjs'))) return c;
  fail(`no job.mjs for "${arg}" (looked in the path itself, jobs/${arg} and anchor/${arg} of this folder)`);
}
export async function loadJob(arg) {
  const dir = findJobDir(arg);
  const mod = await import(pathToFileURL(path.join(dir, 'job.mjs')).href);
  const job = mod.default;
  for (const k of ['id', 'repoUrlOrPath', 'base', 'end', 'given', 'removed', 'image', 'test'])
    if (!job || job[k] === undefined) fail(`${dir}/job.mjs: field "${k}" is missing`);
  if (!job.image.tag || !job.image.recipe) fail('job.image needs recipe and tag');
  if (!job.test.command || !['jest-json', 'junit-xml', 'lines'].includes(job.test.results))
    fail('job.test needs command and results: jest-json, junit-xml or lines');
  return { dir, job };
}

export function git(repo, args, opts = {}) {
  return execFileSync('git', ['-C', repo, ...args], { encoding: opts.buffer ? undefined : 'utf8', maxBuffer: 1 << 30, stdio: ['ignore', 'pipe', 'pipe'] });
}
// A local folder is used as it is. A web address is cloned once (bare) into a cache folder outside any work root.
export function repoPath(job) {
  const r = job.repoUrlOrPath;
  let repo;
  if (fs.existsSync(r) && fs.statSync(r).isDirectory()) repo = path.resolve(r);
  else {
    const base = process.env.UNSEEN_CACHE || path.join(os.tmpdir(), 'unseen-code-test-cache');
    fs.mkdirSync(base, { recursive: true });
    repo = path.join(base, r.replace(/[^a-zA-Z0-9]+/g, '-') + '.git');
    if (!fs.existsSync(repo)) {
      console.error(`cloning ${r} (bare) into ${repo}`);
      const x = spawnSync('git', ['clone', '--bare', r, repo], { stdio: 'inherit' });
      if (x.status !== 0) fail('git clone failed');
    }
  }
  for (const c of [job.base, job.end]) {
    try { git(repo, ['cat-file', '-e', c + '^{commit}']); } catch {
      if (repo.endsWith('.git') && !fs.existsSync(path.join(repo, '.git'))) {
        try { git(repo, ['fetch', 'origin', c]); git(repo, ['cat-file', '-e', c + '^{commit}']); continue; } catch {}
      }
      fail(`commit ${c} is not in ${repo}`);
    }
  }
  return repo;
}
// Writes the tree of a commit (or only the named paths of it) into dest.
export function archiveTo(repo, commit, dest, paths = []) {
  fs.mkdirSync(dest, { recursive: true });
  // the archive goes to tar on standard input, in the destination as the current folder: no drive-letter path for tar
  const data = git(repo, ['archive', '--format=tar', commit, ...(paths.length ? ['--', ...paths] : [])], { buffer: true });
  const x = spawnSync('tar', ['-xf', '-'], { cwd: dest, input: data, stdio: ['pipe', 'ignore', 'pipe'], maxBuffer: 1 << 28 });
  if (x.status !== 0) console.error('tar reported errors: ' + String(x.stderr).slice(0, 300));
}

const COPY_SKIP = new Set(['node_modules', '.venv', '__pycache__', '.git']);
export function copyFolder(src, dest) {
  fs.cpSync(src, dest, { recursive: true, filter: (s) => !COPY_SKIP.has(path.basename(s)) });
}

// The shell script run in the container: copy the folder to /t, link the installed packages, run the command.
export const COPY_IN = [
  'mkdir -p /t && cd /src && tar --exclude=./node_modules --exclude="./*/node_modules" --exclude="./*/*/node_modules" --exclude=./.venv --exclude=__pycache__ --exclude=./.git -cf - . | tar -xf - -C /t',
  'if [ -d /work/node_modules ] && [ ! -e /t/node_modules ]; then ln -s /work/node_modules /t/node_modules; fi',
  'if [ -d /work/.venv ] && [ ! -e /t/.venv ]; then ln -s /work/.venv /t/.venv; fi',
  'cd /t && ',
].join('\n');
export function runInImage(job, folder, command, { out, stdio } = {}) {
  const args = ['run', '--rm', '--network', 'none', '-v', `${path.resolve(folder)}:/src:ro`];
  if (out) args.push('-v', `${path.resolve(out)}:/out`);
  args.push(job.image.tag, 'sh', '-c', COPY_IN + command);
  return spawnSync('docker', args, { stdio: stdio || 'inherit' });
}
// The job's build (if any) then its tests, results into /out (the host folder mounted there).
export function testCommand(job) {
  const cmd = job.test.command.split('{OUT}').join('/out');
  const pre = job.build ? `${job.build} >/tmp/build.txt 2>&1 || { echo "BUILD FAILED" >&2; tail -20 /tmp/build.txt >&2; }; ` : '';
  const run = job.test.results === 'lines' ? `( ${cmd} ) >/out/result.txt 2>/out/log.txt` : `( ${cmd} ) >/out/log.txt 2>&1`;
  return pre + run + '; true';
}
function attr(a, n) { const m = new RegExp(`(?:^|\\s)${n}="([^"]*)"`).exec(a); return m ? m[1].replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&apos;/g, "'").replace(/&amp;/g, '&') : ''; }
// Runs the tests of a folder in the image and returns { ok, failing: [names], note }.
export function runTests(job, folder, logPrefix) {
  const out = fs.mkdtempSync(path.join(os.tmpdir(), 'ut-out-'));
  try {
    const x = runInImage(job, folder, testCommand(job), { out, stdio: ['ignore', 'ignore', 'pipe'] });
    const err = String(x.stderr || '');
    if (logPrefix) {
      fs.writeFileSync(logPrefix + '.stderr.txt', err);
      if (fs.existsSync(path.join(out, 'log.txt'))) fs.copyFileSync(path.join(out, 'log.txt'), logPrefix + '.testlog.txt');
    }
    if (x.error || (x.status !== 0 && x.status !== null && !fs.existsSync(path.join(out, 'log.txt'))))
      return { ok: false, failing: [], note: 'docker did not run the command: ' + (x.error ? x.error.message : err.slice(0, 400)) };
    const f = { 'jest-json': 'result.json', 'junit-xml': 'result.xml', lines: 'result.txt' }[job.test.results];
    const file = path.join(out, f);
    if (!fs.existsSync(file)) return { ok: false, failing: [], note: 'the test command produced no result file' + (err ? ': ' + err.slice(-300) : '') };
    const text = fs.readFileSync(file, 'utf8');
    let failing = [];
    if (job.test.results === 'jest-json') {
      const r = JSON.parse(text); const nm = (s) => s.replace(/\\/g, '/').replace(/^\/t\//, '');
      for (const s of r.testResults) {
        const a = s.assertionResults || [];
        for (const t of a) if (t.status === 'failed') failing.push(nm(s.name) + ' :: ' + t.fullName);
        if (s.status === 'failed' && !a.some((t) => t.status === 'failed')) failing.push(nm(s.name) + ' :: SUITE FAILED TO RUN');
      }
    } else if (job.test.results === 'junit-xml') {
      const re = /<testcase\b([^>]*?)(\/>|>([\s\S]*?)<\/testcase>)/g; let m;
      while ((m = re.exec(text))) if (/<(failure|error)\b/.test(m[3] || '')) failing.push(attr(m[1], 'classname') + '::' + attr(m[1], 'name'));
    } else failing = text.split('\n').map((s) => s.replace(/\s+$/, '')).filter(Boolean);
    failing.sort();
    return { ok: true, failing, note: err.includes('BUILD FAILED') ? 'BUILD FAILED (see the stderr log)' : '' };
  } finally { fs.rmSync(out, { recursive: true, force: true }); }
}

// Tokens by kind, once per message id (the last record of each id), the subagents folder included.
export function countTokens(p) {
  const files = [];
  const walk = (d) => { for (const e of fs.readdirSync(d, { withFileTypes: true })) { const q = path.join(d, e.name); if (e.isDirectory()) walk(q); else if (e.name.endsWith('.jsonl')) files.push(q); } };
  const st = fs.statSync(p);
  if (st.isDirectory()) walk(p);
  else { files.push(p); const sub = p.replace(/\.jsonl$/, '') + path.sep + 'subagents'; if (fs.existsSync(sub)) walk(sub); }
  const byId = new Map();
  for (const f of files) for (const l of fs.readFileSync(f, 'utf8').split('\n')) {
    if (!l) continue; let o; try { o = JSON.parse(l); } catch { continue; }
    const m = o.message; if (m && m.usage && m.id) byId.set(m.id, m.usage);
  }
  const t = { input: 0, cache_creation: 0, cache_read: 0, output: 0 };
  for (const u of byId.values()) {
    t.input += u.input_tokens || 0; t.cache_creation += u.cache_creation_input_tokens || 0;
    t.cache_read += u.cache_read_input_tokens || 0; t.output += u.output_tokens || 0;
  }
  return { ...t, total: t.input + t.cache_creation + t.cache_read + t.output, messages: byId.size, files: files.length };
}

// The transcript lines of a file (or of the .jsonl files directly in a folder), parsed, in time order.
export function transcriptLines(p) {
  const files = fs.statSync(p).isDirectory() ? fs.readdirSync(p).filter((x) => x.endsWith('.jsonl')).map((x) => path.join(p, x)) : [p];
  const rows = [];
  for (const f of files) for (const l of fs.readFileSync(f, 'utf8').split('\n')) { if (!l) continue; try { rows.push(JSON.parse(l)); } catch {} }
  return rows.filter((o) => o.timestamp).sort((a, b) => (a.timestamp < b.timestamp ? -1 : 1));
}
export function claudeConfigDir() { return process.env.CLAUDE_CONFIG_DIR || path.join(os.homedir(), '.claude'); }

var DONE
DONE
