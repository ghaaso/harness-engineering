import { spawnSync } from 'node:child_process';
import { fileClass, filePlaces, applyRenames, isTestPath } from './places.mjs';

export function git(repo, args, opts = {}) {
  const r = spawnSync('git', ['-c', 'core.quotepath=false', '-c', 'core.longpaths=true', '-C', repo, ...args], { encoding: opts.buffer ? 'buffer' : 'utf8', maxBuffer: 2 ** 31 - 1, input: opts.input === undefined ? undefined : Buffer.from(opts.input, "utf8") });
  if (r.status !== 0 && !opts.ok) throw new Error(`git ${args.join(' ')} failed: ${String(r.stderr).slice(0, 300)}`);
  return r.stdout;
}

// Many blobs in one call. specs: ['<rev>:<path>', ...] -> Map(spec -> string | null)
export function catBatch(repo, specs) {
  const out = new Map();
  if (!specs.length) return out;
  const buf = git(repo, ['cat-file', '--batch'], { input: specs.join('\n') + '\n', buffer: true });
  let pos = 0;
  for (const spec of specs) {
    const nl = buf.indexOf(10, pos);
    const header = buf.toString('utf8', pos, nl);
    pos = nl + 1;
    if (header.endsWith(' missing')) { out.set(spec, null); continue; }
    const size = parseInt(header.split(' ')[2], 10);
    out.set(spec, buf.toString('utf8', pos, pos + size));
    pos += size + 1;
  }
  return out;
}

// Parse the output of `git log -p -U0 -M --format=...` into commits with their files and hunk headers.
export function parseLog(raw) {
  const commits = [];
  const parts = raw.split('\x01COMMIT\x00');
  for (const part of parts.slice(1)) {
    const nl = part.indexOf('\n');
    const head = part.slice(0, nl < 0 ? part.length : nl).split('\x00');
    const [sha, parents, date, subject] = head;
    const c = { sha, parent: (parents || '').split(' ')[0] || null, nparents: (parents || '').split(' ').filter(Boolean).length, date, subject, files: [] };
    const body = nl < 0 ? '' : part.slice(nl + 1);
    let cur = null;
    for (const line of body.split('\n')) {
      if (line.startsWith('diff --git ')) {
        cur = { status: 'M', old: null, new: null, hunks: [], binary: false };
        const m = /^diff --git a\/(.+) b\/(.+)$/.exec(line);
        if (m) { cur.old = m[1]; cur.new = m[2]; } else { cur.skip = true; }
        c.files.push(cur);
      } else if (!cur) continue;
      else if (line.startsWith('new file mode')) cur.status = 'A';
      else if (line.startsWith('deleted file mode')) cur.status = 'D';
      else if (line.startsWith('rename from ')) { cur.status = 'R'; cur.old = line.slice(12); }
      else if (line.startsWith('rename to ')) cur.new = line.slice(10);
      else if (line.startsWith('Binary files') || line.startsWith('GIT binary patch')) cur.binary = true;
      else if (line.startsWith('@@ ')) {
        const m = /^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@/.exec(line);
        if (m) cur.hunks.push({ os: +m[1], oc: m[2] === undefined ? 1 : +m[2], ns: +m[3], nc: m[4] === undefined ? 1 : +m[4] });
      }
    }
    commits.push(c);
  }
  return commits;
}

// The places of one change, plus the parsed files (kept for the links stage).
export function computeChange(repo, c, opts = {}) {
  const files = c.files.filter(f => !f.skip && !f.binary && f.hunks.length > 0 && (fileClass(f.new) || fileClass(f.old)));
  const specs = [];
  for (const f of files) {
    f.cls = fileClass(f.new) || fileClass(f.old);
    if (f.status !== 'A') specs.push(`${c.parent}:${f.old}`);
    if (f.status !== 'D') specs.push(`${c.sha}:${f.new}`);
  }
  const txt = catBatch(repo, specs);
  const places = [], parsed = [];
  let errors = 0, bigSkipped = 0;
  for (const f of files) {
    const oldText = f.status === 'A' ? null : txt.get(`${c.parent}:${f.old}`);
    const newText = f.status === 'D' ? null : txt.get(`${c.sha}:${f.new}`);
    if ((oldText && oldText.length > 600000) || (newText && newText.length > 600000)) { bigSkipped++; continue; }
    const file = f.status === 'D' ? f.old : f.new;
    const res = filePlaces(file, f.old, oldText ?? null, newText ?? null, f.hunks, f.cls);
    if (res.error) { errors++; continue; }
    for (const p of res.places) { p.isTest = isTestPath(file); p.cls = f.cls; places.push(p); }
    parsed.push({ file, oldFile: f.old, status: f.status, cls: f.cls, oldP: res.oldP, newP: res.newP });
  }
  const r = applyRenames(places);
  return { places: r.places, mapping: r.mapping, parsed, errors, bigSkipped, nFiles: files.length };
}

export function classify(ch) {
  const real = ch.places.filter(p => p.kind !== 'adapt' || true);
  if (!ch.places.length) return { pure: ch.nFiles ? 'format' : 'none' };
  if (ch.places.every(p => p.kind === 'rename' || p.kind === 'adapt')) return { pure: 'rename' };
  return { pure: null };
}
var DONE
DONE
