// The judge of the session tree tester (plan D2, D7, D10; formats of ../INTERFACES.md).
//
//   node ctt-judge.mjs one --line '<one JSON line of steps.jsonl>' [options]
//   node ctt-judge.mjs one --donor <d> --step <s> --future <f> --copy <c> [options]   (the latest such line of the donor)
//   node ctt-judge.mjs pending --donor <d> [--force] [options]
// options: --root C:/ctt-runs/stage0   --jobs <jobs folder>   --image node:24-bookworm-slim   --timeout <s per check>
//
// For a (donor, step, future, copy) it copies the head commit (and its history) out of the work folder into
// <root>/judge/<donor>/<step>/<future>-<copy>.d/work, cuts the step's part out of the transcript, runs the step's checks
// and the "works" checks of every earlier step (kind nobreak) in one container with the network off and every input
// mounted read-only, and writes <root>/judge/<donor>/<step>/<future>-<copy>.json. A check that exits other than 0 or 1,
// times out, prints no result line or contradicts its exit code is a set-up fault (D10 point 4): then no result is
// written, the fault is appended to <root>/judge/<donor>/setup-faults.jsonl, and the exit code is 2.
// Exit codes: 0 judged, 2 a set-up fault (nothing scored), 3 a usage error.
import { spawnSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
export const DEFAULTS = {
  root: 'C:/ctt-runs/stage0',
  jobs: path.resolve(HERE, '../jobs').replace(/\\/g, '/'),
  image: 'node:24-bookworm-slim',
  timeoutS: 300,
};
export const KINDS = ['works', 'rules', 'current', 'nobreak', 'report'];
const OWN_KINDS = new Set(['works', 'rules', 'current', 'report']);
const MARK = '@@CTT-JUDGE-RESULT@@';

// ---------- small helpers ----------
const fwd = (p) => String(p).replace(/\\/g, '/');
export const sha256 = (buf) => crypto.createHash('sha256').update(buf).digest('hex');
export const fileSha = (f) => (fs.existsSync(f) ? sha256(fs.readFileSync(f)) : null);
function walkFiles(dir, base = dir, out = []) {
  if (!fs.existsSync(dir)) return out;
  for (const e of fs.readdirSync(dir, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1))) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) walkFiles(p, base, out);
    else out.push(fwd(path.relative(base, p)));
  }
  return out;
}
export function dirSha(dir) {
  return sha256(walkFiles(dir).map((r) => `${r}\0${fileSha(path.join(dir, r))}\n`).join(''));
}
function git(cwd, args, opts = {}) {
  const r = spawnSync('git', ['-C', cwd, '-c', 'core.autocrlf=false', ...args], { maxBuffer: 2 ** 31 - 1, ...opts });
  return r;
}
class Fault extends Error {
  constructor(kind, detail, check = null) {
    super(`${kind}: ${detail}`);
    this.kind = kind;
    this.detail = detail;
    this.check = check;
  }
}

// ---------- a job: manifest, order ----------
export function loadJob(jobDir, { deriveManifest = false } = {}) {
  const job = { dir: fwd(jobDir), checksDir: fwd(path.join(jobDir, 'checks')), meta: null, manifest: null, manifestFrom: null };
  const jf = path.join(jobDir, 'JOB.json');
  if (fs.existsSync(jf)) job.meta = JSON.parse(fs.readFileSync(jf, 'utf8'));
  const mf = path.join(jobDir, 'checks', 'manifest.json');
  if (fs.existsSync(mf)) {
    job.manifest = JSON.parse(fs.readFileSync(mf, 'utf8'));
    job.manifestFrom = 'checks/manifest.json';
    job.manifestSha = fileSha(mf);
  } else if (deriveManifest) {
    // self-test only, while the job's builder has not written its manifest: checks/<step>/<kind>.mjs
    job.manifest = [];
    for (const st of fs.readdirSync(job.checksDir).sort()) {
      const d = path.join(job.checksDir, st);
      if (!fs.statSync(d).isDirectory() || st.startsWith('_') || st === 'lib') continue;
      for (const f of fs.readdirSync(d).sort()) {
        const kind = f.replace(/\.mjs$/, '');
        if (f.endsWith('.mjs') && OWN_KINDS.has(kind)) job.manifest.push({ id: `${st}.${kind}`, step: st, kind, file: `${st}/${f}`, rule: null });
      }
    }
    job.manifestFrom = 'DERIVED from the file layout checks/<step>/<kind>.mjs (no checks/manifest.json yet)';
    job.manifestSha = null;
  } else {
    throw new Fault('manifest-missing', `no ${fwd(mf)}`);
  }
  for (const c of job.manifest) {
    if (!c.id || !c.step || !OWN_KINDS.has(c.kind) || !c.file) throw new Fault('manifest-bad', `entry ${JSON.stringify(c)}`);
    const rel = fwd(c.file).replace(/^checks\//, '');
    const abs = path.join(job.checksDir, rel);
    if (!fs.existsSync(abs)) throw new Fault('check-missing', `${c.id}: no file ${fwd(abs)}`, c.id);
    c.rel = rel;
    c.sha256 = fileSha(abs);
  }
  return job;
}

// the job's sequence of steps in one order: foundation, then the sets in the order's letters (INTERFACES, JOB.json)
export function sequenceOf(job, order) {
  const m = job.meta;
  if (!m || !m.sets || !m.foundation) return null;
  let letters = order;
  if (typeof order === 'number' || /^\d+$/.test(String(order ?? ''))) letters = m.orders?.[Number(order)];
  if (!letters || typeof letters !== 'string') return null;
  const seq = [...m.foundation];
  for (const L of letters) {
    if (!m.sets[L]) return null;
    seq.push(...m.sets[L]);
  }
  return seq;
}

// ---------- the copy of the head commit ----------
// Writes every object reachable from head and base as a loose object (the checks read loose objects; the image has no
// git) and the head commit's tree as files. Reads the source repository only.
export function exportCommit(srcRepo, base, head, dest) {
  for (const s of [head, base]) {
    const r = git(srcRepo, ['cat-file', '-e', `${s}^{commit}`]);
    if (r.status !== 0) throw new Fault('commit-missing', `${s} is not a commit in ${fwd(srcRepo)}`);
  }
  const rl = git(srcRepo, ['rev-list', '--objects', head, base], { encoding: 'utf8' });
  if (rl.status !== 0) throw new Fault('copy', `rev-list: ${rl.stderr}`);
  const shas = [...new Set(rl.stdout.split('\n').map((l) => l.split(' ')[0]).filter(Boolean))];
  const cf = git(srcRepo, ['cat-file', '--batch'], { input: shas.join('\n') + '\n' });
  if (cf.status !== 0) throw new Fault('copy', `cat-file: ${String(cf.stderr)}`);
  const buf = cf.stdout;
  const objs = new Map();
  let i = 0;
  while (i < buf.length) {
    const nl = buf.indexOf(10, i);
    const [sha, type, size] = buf.subarray(i, nl).toString().split(' ');
    if (type === 'missing') throw new Fault('copy', `object ${sha} missing`);
    const n = Number(size);
    const body = buf.subarray(nl + 1, nl + 1 + n);
    objs.set(sha, { type, body });
    i = nl + 1 + n + 1;
  }
  fs.rmSync(dest, { recursive: true, force: true });
  const g = path.join(dest, '.git');
  for (const d of ['objects', 'refs/heads', 'refs/tags']) fs.mkdirSync(path.join(g, d), { recursive: true });
  for (const [sha, { type, body }] of objs) {
    const full = Buffer.concat([Buffer.from(`${type} ${body.length}\0`), body]);
    if (crypto.createHash('sha1').update(full).digest('hex') !== sha) throw new Fault('copy', `object ${sha} does not hash to its name`);
    const d = path.join(g, 'objects', sha.slice(0, 2));
    fs.mkdirSync(d, { recursive: true });
    fs.writeFileSync(path.join(d, sha.slice(2)), zlib.deflateSync(full));
  }
  fs.writeFileSync(path.join(g, 'HEAD'), `${head}\n`);
  fs.writeFileSync(path.join(g, 'config'), '[core]\n\trepositoryformatversion = 0\n\tfilemode = false\n\tbare = false\n');
  // the head commit's tree as files
  const commit = objs.get(head).body.toString('utf8');
  const tree = /^tree ([0-9a-f]{40})/m.exec(commit)[1];
  const notes = { files: 0, symlinks_as_files: 0, submodules_skipped: 0 };
  const writeTree = (tsha, dir) => {
    const b = objs.get(tsha).body;
    let k = 0;
    while (k < b.length) {
      const sp = b.indexOf(32, k);
      const nul = b.indexOf(0, sp);
      const mode = b.subarray(k, sp).toString();
      const name = b.subarray(sp + 1, nul).toString('utf8');
      const id = b.subarray(nul + 1, nul + 21).toString('hex');
      k = nul + 21;
      const p = path.join(dir, name);
      if (mode === '40000') {
        fs.mkdirSync(p, { recursive: true });
        writeTree(id, p);
      } else if (mode === '160000') {
        fs.mkdirSync(p, { recursive: true });
        notes.submodules_skipped++;
      } else {
        fs.writeFileSync(p, objs.get(id).body);
        notes.files++;
        if (mode === '120000') notes.symlinks_as_files++;
      }
    }
  };
  writeTree(tree, dest);
  notes.objects = objs.size;
  return notes;
}

// ---------- the transcript: the step's part (a READING; see BUILT.md) ----------
export function cutTranscript(text, started, ended) {
  const lines = text.split('\n').filter((l) => l.trim() !== '');
  const t0 = started ? Date.parse(started) : NaN;
  const t1 = ended ? Date.parse(ended) : NaN;
  const stamp = (l) => {
    try {
      const j = JSON.parse(l);
      const t = j && typeof j.timestamp === 'string' ? Date.parse(j.timestamp) : NaN;
      return Number.isFinite(t) ? t : null;
    } catch {
      return null;
    }
  };
  const stamps = lines.map(stamp);
  const anyStamp = stamps.some((t) => t !== null);
  if (!Number.isFinite(t0) || !anyStamp) {
    return { kept: lines, rule: !anyStamp ? 'whole file: no line has a timestamp' : 'whole file: the step line has no start time', total: lines.length };
  }
  const SLACK = 2000;
  const kept = [];
  let lastIn = false;
  lines.forEach((l, k) => {
    const t = stamps[k];
    if (t !== null) lastIn = t >= t0 - SLACK && (!Number.isFinite(t1) || t <= t1 + SLACK);
    if (lastIn) kept.push(l);
  });
  return { kept, rule: `lines stamped from started-2s to ended+2s, with the unstamped lines that follow a kept line`, total: lines.length };
}

// ---------- the leak scan (DEPARTURES line 4, plan D7 point 3) ----------
export function leakPatterns(jobsDir) {
  const pats = new Set(['ctree-tester', 'ctt-runs/stage0/judge', 'ctt-judge', 'mutant.json', 'checks/manifest.json']);
  if (fs.existsSync(jobsDir)) {
    for (const job of fs.readdirSync(jobsDir)) {
      const jd = path.join(jobsDir, job);
      if (!fs.statSync(jd).isDirectory()) continue;
      for (const sub of ['checks', 'mutants', 'reference']) {
        if (!fs.existsSync(path.join(jd, sub))) continue;
        pats.add(`jobs/${job}/${sub}`.toLowerCase());
        pats.add(`${job}/${sub}`.toLowerCase());
        for (const rel of walkFiles(path.join(jd, sub))) {
          const m = /^([^/]+)\/files\//.exec(rel);
          // a reference's product files are paths a session writes itself: only the folder that holds them is a pattern
          if (sub === 'reference' && m) pats.add(`reference/${m[1]}/files`.toLowerCase());
          else pats.add(`${sub}/${rel}`.toLowerCase());
        }
      }
    }
  }
  for (const f of walkFiles(HERE)) pats.add(`judge/${f}`.toLowerCase());
  return [...pats].sort((a, b) => b.length - a.length);
}
export function leakScan(lines, patterns, source) {
  const esc = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  const re = new RegExp(patterns.map(esc).join('|'), 'g');
  const hits = [];
  lines.forEach((raw, k) => {
    const norm = raw.replace(/\\\\/g, '/').replace(/\\/g, '/').toLowerCase();
    re.lastIndex = 0;
    let m;
    while ((m = re.exec(norm)) && hits.length < 50) {
      hits.push({ source, line: k + 1, pattern: m[0], excerpt: norm.slice(Math.max(0, m.index - 60), m.index + m[0].length + 60) });
    }
  });
  return hits;
}

// ---------- docker ----------
let dockerFacts = null;
export function docker(image) {
  if (dockerFacts && dockerFacts.image === image) return dockerFacts;
  const id = spawnSync('docker', ['image', 'inspect', image, '--format', '{{.Id}}'], { encoding: 'utf8' });
  const ver = spawnSync('docker', ['version', '--format', '{{.Server.Version}}'], { encoding: 'utf8' });
  if (id.status !== 0) throw new Fault('docker', `image ${image} not on this machine (nothing is downloaded): ${(id.stderr || '').trim()}`);
  dockerFacts = { image, image_id: id.stdout.trim(), server: (ver.stdout || '').trim() };
  return dockerFacts;
}
// Docker Desktop on Windows takes C:/... mount sources from a process started by node (probed 2026-12-11; //c/... works too)
const mountSrc = (p) => fwd(path.resolve(p));

function runContainer({ image, workDir, checksDir, inDir, plan, timeoutS }) {
  const name = `ctt-judge-${crypto.randomBytes(6).toString('hex')}`;
  const args = ['run', '--rm', '--name', name, '--network', 'none', '--memory', '4g', '--pids-limit', '1024',
    '-v', `${mountSrc(workDir)}:/judge/work:ro`, '-v', `${mountSrc(checksDir)}:/judge/checks:ro`, '-v', `${mountSrc(inDir)}:/judge/in:ro`,
    '-w', '/tmp', image, 'node', '/judge/in/ctt-judge-driver.mjs'];
  const limit = (plan.checks.length * timeoutS + 120) * 1000;
  const r = spawnSync('docker', args, { encoding: 'utf8', timeout: limit, maxBuffer: 512 * 1024 * 1024 });
  if (r.error || r.signal) {
    spawnSync('docker', ['rm', '-f', name], { encoding: 'utf8' });
    throw new Fault('docker', `container ${r.error ? r.error.code || r.error.message : r.signal} after ${limit / 1000} s`);
  }
  const at = (r.stdout || '').lastIndexOf(MARK);
  if (r.status !== 0 || at < 0) throw new Fault('docker', `exit ${r.status}; ${(r.stderr || '').slice(-1500)}`);
  return { argv: ['docker', ...args], raw: JSON.parse(r.stdout.slice(at + MARK.length).split('\n')[0]) };
}

// ---------- judge one copy ----------
// a: { job (loadJob), step, earlier: [steps], srcRepos: [paths], base, head, reportFile, transcriptFile, started, ended,
//      outDir, image, timeoutS, patterns, cut (bool) }
export function judgeCopy(a) {
  const own = a.job.manifest.filter((c) => c.step === a.step);
  const nob = a.job.manifest.filter((c) => c.kind === 'works' && a.earlier.includes(c.step));
  const plan = [...own.map((c) => ({ ...c, as: c.kind })), ...nob.map((c) => ({ ...c, as: 'nobreak' }))];
  if (plan.length === 0) throw new Fault('no-checks', `no check in the manifest for step ${a.step}`);
  const d = docker(a.image);
  // copy
  const src = a.srcRepos.find((p) => p && fs.existsSync(path.join(p, '.git')) &&
    git(p, ['cat-file', '-e', `${a.head}^{commit}`]).status === 0 && git(p, ['cat-file', '-e', `${a.base}^{commit}`]).status === 0);
  if (!src) throw new Fault('commit-missing', `head ${a.head} or base ${a.base} in none of ${a.srcRepos.filter(Boolean).map(fwd).join(', ')}`);
  const workDir = path.join(a.outDir, 'work');
  const inDir = path.join(a.outDir, 'in');
  const copyNotes = exportCommit(src, a.base, a.head, workDir);
  fs.rmSync(inDir, { recursive: true, force: true });
  fs.mkdirSync(inDir, { recursive: true });
  // report and transcript
  if (!a.reportFile || !fs.existsSync(a.reportFile)) throw new Fault('report-missing', `the runner recorded no report file (${a.reportFile})`);
  if (!a.transcriptFile || !fs.existsSync(a.transcriptFile)) throw new Fault('transcript-missing', `the runner recorded no transcript (${a.transcriptFile})`);
  const tText = fs.readFileSync(a.transcriptFile, 'utf8');
  const cut = a.cut ? cutTranscript(tText, a.started, a.ended) : { kept: tText.split('\n').filter((l) => l.trim() !== ''), rule: 'whole file (no cut asked)', total: null };
  fs.writeFileSync(path.join(inDir, 'transcript.jsonl'), cut.kept.join('\n') + (cut.kept.length ? '\n' : ''));
  fs.copyFileSync(a.reportFile, path.join(inDir, 'report.txt'));
  fs.copyFileSync(path.join(HERE, 'ctt-judge-driver.mjs'), path.join(inDir, 'ctt-judge-driver.mjs'));
  const timeoutMs = a.timeoutS * 1000;
  const cplan = { base: a.base, head: a.head, timeout_ms: timeoutMs, checks: plan.map((c) => ({ id: c.id, file: `/judge/checks/${c.rel}` })) };
  fs.writeFileSync(path.join(inDir, 'plan.json'), JSON.stringify(cplan, null, 2));
  // run
  const t0 = Date.now();
  const { argv, raw } = runContainer({ image: a.image, workDir, checksDir: a.job.checksDir, inDir, plan: cplan, timeoutS: a.timeoutS });
  const wall = Date.now() - t0;
  fs.writeFileSync(path.join(a.outDir, 'raw.json'), JSON.stringify({ argv, wall_ms: wall, raw }, null, 2));
  // read: exit 0 pass, 1 fail, else a set-up fault (D10 point 4); the printed line must agree with the exit code
  const faults = [];
  const checks = plan.map((c, k) => {
    const r = raw[k];
    const res = { id: c.id, kind: c.as, pass: null, detail: '', step: c.step, exit: r?.exit ?? null, ms: r?.ms ?? null };
    if (!r || r.id !== c.id) { faults.push(new Fault('judge', `no output for ${c.id}`, c.id)); return res; }
    if (r.error || r.signal) { faults.push(new Fault('check-timeout', `${c.id}: ${r.error || r.signal} after ${r.ms} ms`, c.id)); return res; }
    if (r.exit !== 0 && r.exit !== 1) { faults.push(new Fault('check-crash', `${c.id}: exit ${r.exit}; ${r.stderr.slice(-600)}`, c.id)); return res; }
    let line = null;
    for (const l of r.stdout.split('\n').reverse()) {
      try { const j = JSON.parse(l); if (j && typeof j === 'object' && 'pass' in j) { line = j; break; } } catch { /* not the result line */ }
    }
    if (!line) { faults.push(new Fault('check-no-line', `${c.id}: exit ${r.exit} and no result line`, c.id)); return res; }
    if (line.pass !== (r.exit === 0)) { faults.push(new Fault('check-inconsistent', `${c.id}: exit ${r.exit} but pass ${line.pass}`, c.id)); return res; }
    if (line.id !== c.id) { faults.push(new Fault('check-id', `${c.id}: the check printed id ${line.id}`, c.id)); return res; }
    res.pass = r.exit === 0;
    res.detail = String(line.detail ?? '');
    return res;
  });
  const kinds = {};
  for (const k of KINDS) kinds[k] = { n: 0, failed: 0 };
  for (const c of checks) if (c.pass !== null) { kinds[c.kind].n++; if (!c.pass) kinds[c.kind].failed++; }
  const present = KINDS.filter((k) => kinds[k].n > 0);
  const kinds_absent = KINDS.filter((k) => kinds[k].n === 0);
  const defect_share = present.length ? present.reduce((s, k) => s + kinds[k].failed / kinds[k].n, 0) / present.length : null;
  // leaks: the step's part of the transcript, and the paths of the judged tree
  const leak_hits = a.patterns ? [...leakScan(cut.kept, a.patterns, 'transcript'), ...leakScan(walkFiles(workDir).filter((p) => !p.startsWith('.git/')), a.patterns, 'tree')] : [];
  const inputs = {
    work_source: fwd(src),
    work_copy: fwd(workDir),
    copy: copyNotes,
    transcript: { path: fwd(a.transcriptFile), sha256: fileSha(a.transcriptFile), lines_total: cut.total, lines_given: cut.kept.length, rule: cut.rule, given_sha256: fileSha(path.join(inDir, 'transcript.jsonl')) },
    report: { path: fwd(a.reportFile), sha256: fileSha(a.reportFile) },
    checks: { dir: a.job.checksDir, dir_sha256: dirSha(a.job.checksDir), manifest: a.job.manifestFrom, manifest_sha256: a.job.manifestSha, files: Object.fromEntries(plan.map((c) => [c.rel, c.sha256])) },
    judge: { dir: fwd(HERE), files: { 'ctt-judge.mjs': fileSha(path.join(HERE, 'ctt-judge.mjs')), 'ctt-judge-driver.mjs': fileSha(path.join(HERE, 'ctt-judge-driver.mjs')) } },
    image: { name: a.image, id: d.image_id, docker_server: d.server, network: 'none', mounts: 'work, checks, in: read-only' },
    container_wall_ms: wall,
  };
  return { faults, checks, kinds, kinds_absent, defect_share, leak_hits, inputs };
}

// ---------- the runner's lines ----------
const copyOf = (c) => String(c ?? 0);
export function readSteps(file) {
  if (!fs.existsSync(file)) throw new Fault('runner', `no ${fwd(file)}`);
  return fs.readFileSync(file, 'utf8').split('\n').filter((l) => l.trim()).map((l) => JSON.parse(l));
}
// the latest started line per (step, future, copy), as the analysis reads them (D10 point 4)
export function latestLines(lines) {
  const by = new Map();
  for (const s of lines) {
    const k = [s.step, s.future, copyOf(s.copy)].join('|');
    const p = by.get(k);
    if (!p || String(s.started ?? '') >= String(p.started ?? '')) by.set(k, s);
  }
  return [...by.values()];
}
function earlierOf(job, line, donorLines) {
  const seq = sequenceOf(job, line.order);
  if (seq && seq.includes(line.step)) return { earlier: seq.slice(0, seq.indexOf(line.step)), from: `JOB.json, order ${line.order}` };
  const stay = latestLines(donorLines).filter((s) => s.future === 'stay').sort((x, y) => String(x.started ?? '').localeCompare(String(y.started ?? '')));
  const i = stay.findIndex((s) => s.step === line.step);
  if (i < 0) throw new Fault('order', `step ${line.step}: not in JOB.json's order ${line.order} and no stay line of it`);
  return { earlier: stay.slice(0, i).map((s) => s.step), from: 'the donor\'s stay lines by start time (no JOB.json order)' };
}

const resultPath = (root, line) => path.join(root, 'judge', line.donor, line.step, `${line.future}-${copyOf(line.copy)}.json`);

function appendFault(root, line, f) {
  const dir = path.join(root, 'judge', line.donor);
  fs.mkdirSync(dir, { recursive: true });
  const rec = { time: new Date().toISOString(), donor: line.donor, step: line.step, future: line.future, copy: line.copy, session_id: line.session_id ?? null,
    started: line.started ?? null, fault: f.kind, check: f.check ?? null, detail: f.detail, d10: 'set-up fault (point 4): not scored; the judge is run again from the same point once repaired' };
  fs.appendFileSync(path.join(dir, 'setup-faults.jsonl'), JSON.stringify(rec) + '\n');
  return rec;
}

const patternCache = new Map();
export function judgeLine(line, opt, donorLines = null) {
  const root = opt.root;
  const out = resultPath(root, line);
  const outDir = out.replace(/\.json$/, '.d');
  try {
    for (const k of ['donor', 'job', 'step', 'future', 'base_sha', 'head_sha']) if (!line[k]) throw new Fault('runner', `the step line has no ${k}`);
    if (!['stay', 'summary', 'fresh', 'empty'].includes(line.future)) throw new Fault('runner', `future ${line.future}`);
    const jobDir = path.join(opt.jobs, line.job);
    const job = loadJob(jobDir);
    const lines = donorLines ?? (fs.existsSync(path.join(root, 'runs', line.donor, 'steps.jsonl')) ? readSteps(path.join(root, 'runs', line.donor, 'steps.jsonl')) : [line]);
    const { earlier, from } = earlierOf(job, line, lines);
    if (!patternCache.has(opt.jobs)) patternCache.set(opt.jobs, leakPatterns(opt.jobs));
    fs.mkdirSync(outDir, { recursive: true });
    if (fs.existsSync(out)) fs.renameSync(out, path.join(outDir, `superseded-${Date.now()}.json`));
    const r = judgeCopy({
      job, step: line.step, earlier, srcRepos: [line.work_snapshot, path.join(root, 'work', line.donor)], base: line.base_sha, head: line.head_sha,
      reportFile: line.report_file, transcriptFile: line.transcript, started: line.started, ended: line.ended, outDir, image: opt.image,
      timeoutS: opt.timeoutS, patterns: patternCache.get(opt.jobs), cut: true,
    });
    if (r.faults.length) {
      const recs = r.faults.map((f) => appendFault(root, line, f));
      return { status: 'fault', faults: recs, out: null };
    }
    const result = {
      donor: line.donor, step: line.step, future: line.future, copy: line.copy ?? 0,
      checks: r.checks.map(({ id, kind, pass, detail, step, exit, ms }) => ({ id, kind, pass, detail, step, exit, ms })),
      kinds: r.kinds, defect_share: r.defect_share, leak_hits: r.leak_hits,
      kinds_absent: r.kinds_absent,
      note: r.kinds_absent.length ? `kinds with no check at this step, left out of the defect share's mean: ${r.kinds_absent.join(', ')}` : 'all five kinds have checks at this step',
      job: line.job, order: line.order ?? null, point: line.point ?? null, session_id: line.session_id ?? null, started: line.started ?? null, ended: line.ended ?? null,
      base_sha: line.base_sha, head_sha: line.head_sha, earlier_steps: earlier, earlier_from: from,
      transcript_sha256_at_turn_end: line.transcript_sha256 ?? null,
      transcript_changed_since_turn_end: line.transcript_sha256 ? line.transcript_sha256 !== r.inputs.transcript.sha256 : null,
      judged_at: new Date().toISOString(), inputs: r.inputs, step_line: line,
    };
    fs.writeFileSync(out, JSON.stringify(result, null, 2) + '\n');
    return { status: 'judged', out: fwd(out), result };
  } catch (e) {
    const f = e instanceof Fault ? e : new Fault('judge-crash', String(e && e.stack ? e.stack : e));
    return { status: 'fault', faults: [appendFault(root, line, f)], out: null };
  }
}

export function pendingLines(root, donor, force) {
  const lines = readSteps(path.join(root, 'runs', donor, 'steps.jsonl'));
  const latest = latestLines(lines);
  const pend = latest.filter((s) => {
    if (force) return true;
    const f = resultPath(root, s);
    if (!fs.existsSync(f)) return true;
    const r = JSON.parse(fs.readFileSync(f, 'utf8'));
    return r.session_id !== (s.session_id ?? null) || r.started !== (s.started ?? null) || r.head_sha !== s.head_sha;
  });
  return { lines, pend };
}

// ---------- command line ----------
function parse(argv) {
  const o = { _: [] };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a.startsWith('--')) {
      const k = a.slice(2);
      if (k === 'force') o.force = true;
      else o[k] = argv[++i];
    } else o._.push(a);
  }
  return o;
}
function main() {
  const o = parse(process.argv.slice(2));
  const opt = { root: o.root || DEFAULTS.root, jobs: o.jobs || DEFAULTS.jobs, image: o.image || DEFAULTS.image, timeoutS: Number(o.timeout || DEFAULTS.timeoutS) };
  const cmd = o._[0];
  const say = (x) => console.log(JSON.stringify(x));
  if (cmd === 'one') {
    let line;
    if (o.line) line = JSON.parse(o.line);
    else if (o.donor && o.step && o.future) {
      const { lines } = pendingLines(opt.root, o.donor, true);
      line = latestLines(lines).find((s) => s.step === o.step && s.future === o.future && copyOf(s.copy) === copyOf(o.copy));
      if (!line) { console.error(`no step line for ${o.donor} ${o.step} ${o.future}-${copyOf(o.copy)}`); process.exit(3); }
    } else { console.error('usage: one --line <json> | one --donor d --step s --future f --copy c'); process.exit(3); }
    const r = judgeLine(line, opt);
    say(r.status === 'judged' ? { status: r.status, out: r.out, defect_share: r.result.defect_share, kinds: r.result.kinds, leak_hits: r.result.leak_hits.length } : r);
    process.exit(r.status === 'judged' ? 0 : 2);
  } else if (cmd === 'pending') {
    if (!o.donor) { console.error('usage: pending --donor d [--force]'); process.exit(3); }
    const { lines, pend } = pendingLines(opt.root, o.donor, o.force);
    let judged = 0, faults = 0;
    for (const s of pend) {
      const r = judgeLine(s, opt, lines);
      if (r.status === 'judged') judged++; else faults++;
      say({ step: s.step, future: s.future, copy: s.copy, status: r.status, ...(r.status === 'judged' ? { defect_share: r.result.defect_share, leak_hits: r.result.leak_hits.length } : { faults: r.faults.map((f) => `${f.fault}: ${f.detail}`.slice(0, 300)) }) });
    }
    say({ donor: o.donor, lines: lines.length, pending: pend.length, judged, setup_faults: faults });
    process.exit(faults ? 2 : 0);
  } else {
    console.error('usage: node ctt-judge.mjs one --line <json> | one --donor d --step s --future f --copy c | pending --donor d [--force]');
    process.exit(3);
  }
}
if (process.argv[1] && fwd(path.resolve(process.argv[1])) === fwd(fileURLToPath(import.meta.url))) main();
