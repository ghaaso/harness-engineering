// The rules of a journal record and the journal's seal (unit T8-JOURNAL, top session 8, 2026-11-24; ruling r57-0056).
// One rule set, used by tools/journal.mjs (the only way to add records), tools/check-commit.mjs (git pre-commit) and
// .claude/hooks/journal-watch.mjs (PostToolUse). The record rules are library/README.md, "A record" and "Id ranges by
// kind"; the messages are the commit check's (version 2) so that both say the same thing.
//
// The seal. tools/journal.mjs keeps, in the git common directory of the clone (never committed, shared by every
// worktree), the file journal-seal.json:
//   issued     { prefix: [number, ...] }  every id number the tool ever assigned or adopted: never assigned again,
//              even if its line is later lost (t7-0607: ids were reused when a scan of the files missed them)
//   lines      { sha256 of a line: 1 }     every line the tool appended or adopted, in any checkout: the commit check
//              refuses an added journal line that is not here (it was written by some other route)
//   checkouts  { key of a checkout: { known, files, flagged } }
//     known    { rel: [size, mtimeMs] }  the journal files as last seen consistent (the watch's fast path: one stat each)
//     files    { rel: { sha, size, head, pending: [[lineSha, id], ...], copy } }  the state the tool last wrote: its
//              sha256, the commit HEAD was then, the lines it added since that commit, and a copy of the file
//              (journal-seal.d/<sha>.jsonl) from which a lost line can be read back
//     flagged  { rel: sha }  a foreign state the watch has already reported (reported once)
// A lock file journal-seal.lock in the same folder serialises the tool and the watch.
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync, renameSync, openSync, closeSync, writeSync, unlinkSync, statSync, readdirSync, realpathSync, mkdirSync, existsSync } from 'node:fs';
import { join, resolve, dirname, relative, sep } from 'node:path';
import { execFileSync } from 'node:child_process';

// "closes" (2026-12-04, library audit 2 M06): the ids of open tasks this record finishes, the issue tracker's
// "closes #n". It comes after "supersedes"; no record written before it carries it, so the order of every old line holds.
export const ORDER = ['id', 'kind', 'status', 'claim', 'when', 'quote', 'evidence', 'see', 'note', 'handles', 'footprint', 'supersedes', 'closes', 'date', 'by'];
export const KINDS = new Set(['ruling', 'fact', 'status', 'result', 'hypothesis', 'open', 'mistake', 'pointer', 'adjudication']);
export const STATUS = new Set(['owner', 'measured', 'observed', 'quoted', 'summary', 'textbook', 'reasoned', 'designed-only', 'open']);
// The numbering (version 2, 2026-12-04, library audit L07). An id is <prefix>-<number>; the number is written with four
// digits (0001 to 9999) and, from 10000 on, with as many as it needs and no leading zero, so each number has one spelling.
// Numbers below 1000 carry the kind by library/README.md "Id ranges by kind" (RANGE); 0 of the 4,568 records of
// 2026-12-04 fall outside them (counted by script). A writer takes the next number of its kind's range while the range
// has one; once it is used up (r57's rulings at 0099, r58's near it), the writer's next number from 1000 (SEQ_FROM), one
// sequence for every kind, without end. The kind is always the "kind" field; a number from 1000 on does not tell it.
// Every id of version 1 stays valid and keeps its meaning; numbers 0900 to 0999 belong to no kind and are not assigned.
export const RANGE = { ruling: [1, 99], fact: [100, 199], status: [200, 299], result: [300, 399], hypothesis: [400, 499],
  open: [500, 599], mistake: [600, 699], pointer: [700, 799], adjudication: [800, 899] };
export const SEQ_FROM = 1000;
const STRINGS = ['id', 'kind', 'status', 'claim', 'when', 'quote', 'note', 'date', 'by'];
const LISTS = ['evidence', 'see', 'handles', 'footprint', 'supersedes', 'closes'];
export const ID_RE = /^([a-z0-9]+)-(\d{4}|[1-9]\d{4,})$/;
// A journal file is <prefix>.jsonl, the name compared whole (audit 2 M14: "starts with" let lc1's ids into lc10.jsonl
// and r5's into r57.jsonl). The one file of another name holds r57's records of 2026-11-18 written before the tool
// existed (2026-11-18/r57b.jsonl, 44 lines): r57 with the declared suffix "b". A suffix is never a digit, so it cannot
// make another writer's prefix. A new suffix is declared here, never needed by the tool, which writes <prefix>.jsonl.
export const FILE_SUFFIXES = { r57: ['b'] };
export const fileHolds = (stem, prefix) => stem === prefix || (FILE_SUFFIXES[prefix] || []).some((s) => stem === prefix + s);
// A list field as a list: eight old records carry one as a string (audit 2 M14); a reader guards with this.
export const asList = (v) => (Array.isArray(v) ? v : typeof v === 'string' && v ? [v] : []);
export const isProposal = (o) => !!o && o.kind === 'open' && /^\s*proposed correction of\b/i.test(String(o.claim || ''));
export const JOURNAL = 'library/journal';
export const isJournal = (p) => /^library\/journal\/.+\.jsonl$/i.test(p);

export function parseId(id) { const m = ID_RE.exec(String(id || '')); return m ? { prefix: m[1], n: Number(m[2]) } : null; }
export const formatId = (prefix, n) => `${prefix}-${String(n).padStart(4, '0')}`;
// The number a writer's next record of this kind gets, from the numbers the writer has used or been issued: one above
// the highest in the kind's range while the range has room, else one above the highest from SEQ_FROM on.
export function nextNumber(kind, numbers) {
  const range = RANGE[kind];
  if (!range) return null;
  let hi = range[0] - 1, seq = SEQ_FROM - 1;
  for (const x of numbers) { if (x >= range[0] && x <= range[1] && x > hi) hi = x; if (x >= SEQ_FROM && x > seq) seq = x; }
  return hi < range[1] ? hi + 1 : seq + 1;
}

// The rules of a new record (audit 2 M11): applied by tools/journal.mjs to what it adds, never to lines already in the
// journal (the commit check validates added lines by validateRecord only, so records appended before these rules, by
// other sessions not yet committed, still commit).
// 1. "handles" is required: the words a later session searches for (README "A record"). 90 of the 190 records of
//    sessions from 2026-11-25 had none (audit 2 M11).
// 2. A claim holds at most CLAIM_MAX bytes (UTF-8, as lookup prints it). Computed from what one lookup line costs, so
//    that a broad lookup stays at the size its limits were computed for even when every record shown is at the bound:
//    lookup prints at most 15 session records, 5 extractor records and 8 documents, sized by fix C at 12,404 bytes
//    (about 3 K tokens; research-tree/build/library-fix/C.md, "Why 15, 5 and 8"). Measured on 2026-12-04 for six broad
//    words ("session tool", hook, board, tokens, "context tree", journal), the other parts take at most 1,568 bytes
//    (extractor lines), 1,297 (documents) and 455 (the header and "N more" lines): 9,084 bytes are left for the 15
//    session lines, 605 a line, of which "id | kind | status | " and the line end take at most 41. 605 - 41 = 564.
//    The same words printed 6,465 to 13,685 bytes of session lines that day (431 to 912 a line). Detail goes to "note",
//    which lookup prints only with -f. Of the 171 records of sessions from 2026-11-25 (fixing sessions left out), 69
//    are over 564 (median 479).
export const CLAIM_MAX = 564;
export function newRecordErrors(o, where) {
  const e = [];
  if (!asList(o.handles).length) e.push(`${where}: "handles" is missing: give the words a later session would search for (library/README.md, "A record"; audit 2 M11).`);
  const n = Buffer.byteLength(typeof o.claim === 'string' ? o.claim : '', 'utf8');
  if (n > CLAIM_MAX) e.push(`${where}: the claim is ${n} bytes, over ${CLAIM_MAX}, what one lookup line may cost (tools/journal-rules.mjs, CLAIM_MAX); a claim is one sentence, as short as it can be: move the detail to "note", or to a second record that names this one in "see".`);
  return e;
}

// Open tasks (audit 2 M06). A record of kind "open" is a task. It is closed by a current record (one no record
// supersedes) that names it in "closes"; by a record that supersedes it; and, for a proposed correction (README rule
// 3), by a current adjudication that names it in "see". A correction of the closing record that no longer names it in
// "closes" opens it again: "supersedes" replaces the whole record. Any writer may close any task (the issue tracker's
// form), except a proposed correction, which only an adjudication closes (rule 3). tools/board.mjs and library/lookup.sh
// read the same field; this is the rule in code. recs: parsed records (objects); returns
// { byId, superseded: Map id -> [ids], closers(id) -> [ids], isOpen(id), openIds() }.
export function taskState(recs) {
  const byId = new Map();
  for (const o of recs) if (o && typeof o === 'object' && typeof o.id === 'string') byId.set(o.id, o);
  const push = (m, k, v) => { if (!m.has(k)) m.set(k, []); m.get(k).push(v); };
  const superseded = new Map();
  for (const o of byId.values()) for (const s of asList(o.supersedes)) push(superseded, s, o.id);
  const closedBy = new Map();
  for (const o of byId.values()) {
    if (superseded.has(o.id)) continue;
    for (const c of asList(o.closes)) push(closedBy, c, o.id);
    if (o.kind === 'adjudication') for (const s of asList(o.see)) if (isProposal(byId.get(s))) push(closedBy, s, o.id);
  }
  const closers = (id) => [...(superseded.get(id) || []), ...(closedBy.get(id) || [])];
  const isOpen = (id) => { const o = byId.get(id); return !!o && o.kind === 'open' && !closers(id).length; };
  return { byId, superseded, closers, isOpen, openIds: () => [...byId.keys()].filter(isOpen) };
}

// Warnings (library audit L08, L09; audit 2 M06): printed by tools/journal.mjs, never a refusal.
// A line longer than 1,500 characters: the README's own bound ("one line of 300 to 1,500 characters"). The claim's
// warning at 869 characters is replaced by the refusal at CLAIM_MAX above.
export const LINE_WARN = 1500;
// Words by which a claim says it replaces or withdraws something. They match all 21 records of the audit's list
// (docs/program/library-coverage-2026-12-04/unmarked-replacements.txt) and 31 of the 305 session records since
// 2026-11-21 without "supersedes"; the other 10 mostly replace part of a record on purpose, which the warning asks
// the writer to say.
export const REPLACES_RE = /\breplac(?:e|es|ed|ing)\b|\bwithdr[ae]wn?\b|\bwithdraws?\b|\boverrid(?:e|es|den)\b|\boverrode\b|\boverrul(?:e|es|ed)\b|\boverturn(?:s|ed)?\b|\bsupersed(?:e|es|ed)\b|\bretract(?:s|ed)?\b|\brevok(?:e|es|ed)\b|\brescind(?:s|ed)?\b|\binstead of\b|\bno longer\b/i;
// tasks (optional): taskState of the journal before this record, so a "see" naming a task still open is told about.
export function warnRecord(o, line, where, tasks) {
  const w = [];
  const claim = typeof o.claim === 'string' ? o.claim : '';
  if (line != null && line.length > LINE_WARN) w.push(`${where}: the record is ${line.length} characters, over the README's ${LINE_WARN}; long lines cost tokens at every lookup.`);
  const proposal = isProposal(o);
  const m = REPLACES_RE.exec(claim);
  if (m && !proposal && !(Array.isArray(o.supersedes) && o.supersedes.length)) w.push(`${where}: the claim says "${m[0]}" and names no "supersedes". If it replaces a whole record, name that id in "supersedes" (README rule 2; another writer's record: an "open" record "proposed correction of <id>", rule 3); if it replaces only part, say which part stands.`);
  if (tasks) {
    const closes = new Set(asList(o.closes)), sup = new Set(asList(o.supersedes));
    for (const s of asList(o.see)) {
      if (closes.has(s) || sup.has(s) || !tasks.isOpen(s)) continue;
      if (isProposal(tasks.byId.get(s)) && o.kind !== 'adjudication') continue; // only an adjudication closes it (rule 3)
      w.push(`${where}: "see" names the open task ${s} ("${String(tasks.byId.get(s).claim || '').slice(0, 80)}") and does not close it. If this record finishes that task, name it in "closes" too; if not, leave it.`);
    }
    for (const c of closes) { const by = tasks.closers(c); if (by.length) w.push(`${where}: "closes" names ${c}, which ${by.join(', ')} already closed.`); }
  }
  return w;
}

// The lines of a journal text, without their line ends; the empty piece after the last newline is dropped.
export function linesOf(text) { const xs = String(text).split(/\r?\n/); if (xs.length && xs[xs.length - 1] === '') xs.pop(); return xs; }
// The id of a line: by JSON, else by the first "id" field the text holds (a broken line still names its id).
export function idOfLine(line) {
  try { const o = JSON.parse(line); if (o && typeof o === 'object' && typeof o.id === 'string') return o.id; } catch {}
  const m = /"id"\s*:\s*"([^"]+)"/.exec(line);
  return m ? m[1] : null;
}
export function parseLine(line, where) {
  let o;
  try { o = JSON.parse(line); } catch { return { error: `${where}: not one JSON object on one line.` }; }
  if (!o || typeof o !== 'object' || Array.isArray(o)) return { error: `${where}: not a JSON object.` };
  return { o };
}

// The checks of one record. ctx: where (for messages), stem (the file name without .jsonl), uses(id) -> the places the
// id is used in the journal (this line included), exists(id) -> whether a record with that id is in the journal,
// recordOf(id) (optional) -> the parsed record with that id, for the rules of "closes".
export function validateRecord(o, ctx) {
  const { where } = ctx;
  const errors = [];
  if (!o || typeof o !== 'object' || Array.isArray(o)) return [`${where}: not a JSON object.`];
  for (const f of ['id', 'kind', 'status', 'claim']) if (!o[f]) errors.push(`${where}: field "${f}" is missing.`);
  if (o.kind && !KINDS.has(o.kind)) errors.push(`${where}: kind "${o.kind}" is not one of ${[...KINDS].join(', ')}.`);
  if (o.status && !STATUS.has(o.status)) errors.push(`${where}: status "${o.status}" is not one of ${[...STATUS].join(', ')}.`);
  let last = -1;
  for (const key of Object.keys(o)) {
    const at = ORDER.indexOf(key);
    if (at < 0) { errors.push(`${where}: field "${key}" is not a record field (library/README.md, "A record").`); continue; }
    if (at < last) { errors.push(`${where}: field "${key}" is out of the README's order (${ORDER.join(', ')}).`); break; }
    last = at;
  }
  for (const k of STRINGS) if (k in o && typeof o[k] !== 'string') errors.push(`${where}: field "${k}" must be a string.`);
  for (const k of LISTS) if (k in o && !(Array.isArray(o[k]) && o[k].every((x) => typeof x === 'string' && x))) errors.push(`${where}: field "${k}" must be a list of strings.`);
  const id = String(o.id || '');
  const p = parseId(id);
  if (!p) errors.push(`${where}: id "${id}" is not <prefix>-<number> (four digits, 0001 to 9999, or from 10000 as many digits as needed with no leading zero).`);
  else if (ctx.stem != null && !fileHolds(ctx.stem, p.prefix)) errors.push(`${where}: id "${id}" belongs to writer "${p.prefix}", not to the file "${ctx.stem}.jsonl" (one file per writer, named <prefix>.jsonl).`);
  if (p && p.n < SEQ_FROM && RANGE[o.kind] && (p.n < RANGE[o.kind][0] || p.n > RANGE[o.kind][1])) errors.push(`${where}: id "${id}" is below ${SEQ_FROM} and outside the ${o.kind} range ${RANGE[o.kind][0]}-${RANGE[o.kind][1]}; a number below ${SEQ_FROM} carries its kind (library/README.md, "Id ranges by kind").`);
  if (p && ctx.uses) {
    const places = ctx.uses(id) || [];
    if (places.length > 1) errors.push(`${where}: id "${id}" is used more than once in the journal (${[...new Set(places)].join(', ')}); an id is never reused.`);
  }
  if (ctx.exists) {
    for (const s of Array.isArray(o.supersedes) ? o.supersedes : []) {
      if (typeof s === 'string' && !ctx.exists(s)) errors.push(`${where}: "supersedes" names "${s}", which is no record in the journal; a correction names the record it corrects.`);
    }
    for (const s of Array.isArray(o.see) ? o.see : []) {
      if (typeof s === 'string' && ID_RE.test(s) && !ctx.exists(s)) errors.push(`${where}: "see" names "${s}", which is no record in the journal.`);
    }
  }
  // "closes" (audit 2 M06): ids of records of kind "open"; a proposed correction only by an adjudication (rule 3)
  for (const c of Array.isArray(o.closes) ? o.closes : []) {
    if (typeof c !== 'string') continue;
    if (!ID_RE.test(c)) { errors.push(`${where}: "closes" holds "${c}", which is not a record id.`); continue; }
    if (c === id) { errors.push(`${where}: "closes" names the record itself.`); continue; }
    if (ctx.exists && !ctx.exists(c)) { errors.push(`${where}: "closes" names "${c}", which is no record in the journal.`); continue; }
    const t = ctx.recordOf ? ctx.recordOf(c) : null;
    if (!t) continue;
    if (t.kind !== 'open') errors.push(`${where}: "closes" names "${c}", a record of kind "${t.kind}"; only an open task is closed (a correction of another kind of record names it in "supersedes").`);
    else if (isProposal(t) && o.kind !== 'adjudication') errors.push(`${where}: "closes" names "${c}", a proposed correction; only the top session's adjudication closes it (library/README.md rule 3).`);
  }
  return errors;
}

// ---- hashing ----
export const sha256 = (x) => createHash('sha256').update(x).digest('hex');
export const lineSha = (line) => sha256(Buffer.from(String(line), 'utf8'));
export const blobSha = (buf) => createHash('sha1').update(`blob ${buf.length}\0`).update(buf).digest('hex'); // git's blob id (the repository keeps bytes as they are: .gitattributes "* -text")

// ---- checkouts (no git process: the watch runs after every shell call) ----
// The checkout that holds dir: { top, key, gitdir, common }, or null.
export function findCheckout(dir) {
  let d = resolve(dir);
  for (let i = 0; i < 256; i++) {
    const g = join(d, '.git');
    let st = null;
    try { st = statSync(g); } catch {}
    if (st && st.isDirectory()) return info(d, g, g);
    if (st && st.isFile()) {
      try {
        const m = /^gitdir:\s*(.+?)\s*$/m.exec(readFileSync(g, 'utf8'));
        if (m) {
          const gitdir = resolve(d, m[1]);
          let common = gitdir;
          try { common = resolve(gitdir, readFileSync(join(gitdir, 'commondir'), 'utf8').trim()); } catch {}
          return info(d, gitdir, common);
        }
      } catch {}
    }
    const up = dirname(d);
    if (up === d) return null;
    d = up;
  }
  return null;
}
function realOr(p) { try { return realpathSync.native(p); } catch { return p; } }
function info(top, gitdir, common) {
  top = realOr(top);
  return { top, key: top.replace(/\\/g, '/').toLowerCase(), gitdir: realOr(gitdir), common: realOr(common) };
}

// Every file under library/journal of a checkout: Map rel -> { size, mtimeMs } (rel with forward slashes).
export function listJournal(top) {
  const out = new Map();
  const root = join(top, ...JOURNAL.split('/'));
  const walk = (d, depth) => {
    let names = [];
    try { names = readdirSync(d, { withFileTypes: true }); } catch { return; }
    for (const e of names) {
      const p = join(d, e.name);
      if (e.isDirectory()) { if (depth < 8) walk(p, depth + 1); continue; }
      try { const st = statSync(p); out.set(relative(top, p).split(sep).join('/'), { size: st.size, mtimeMs: st.mtimeMs }); } catch {}
    }
  };
  walk(root, 0);
  return out;
}

const git = (top, ...a) => execFileSync('git', ['-C', top, ...a], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'], windowsHide: true, maxBuffer: 1 << 28, timeout: 30000 });
export const gitBuf = (top, ...a) => execFileSync('git', ['-C', top, ...a], { stdio: ['ignore', 'pipe', 'ignore'], windowsHide: true, maxBuffer: 1 << 28, timeout: 30000 });
// HEAD's commit and the blob ids of its journal files: { head, blobs: Map rel -> blob id }
export function headState(top) {
  let head = null;
  try { head = git(top, 'rev-parse', '-q', '--verify', 'HEAD').trim() || null; } catch {}
  const blobs = new Map();
  if (head) {
    try {
      for (const ln of git(top, 'ls-tree', '-r', '-z', 'HEAD', '--', JOURNAL).split('\0')) {
        const m = /^\d+ blob ([0-9a-f]+)\t(.+)$/.exec(ln);
        if (m) blobs.set(m[2], m[1]);
      }
    } catch {}
  }
  return { head, blobs };
}
export function headText(top, rel) { try { return gitBuf(top, 'show', 'HEAD:' + rel); } catch { return null; } }

// ---- the seal ----
export const sealFile = (common) => join(common, 'journal-seal.json');
export const copyDir = (common) => join(common, 'journal-seal.d');
export function readSeal(common) {
  let s = null;
  try { s = JSON.parse(readFileSync(sealFile(common), 'utf8')); } catch {}
  if (!s || typeof s !== 'object') s = {};
  s.version = 1; s.issued ||= {}; s.lines ||= {}; s.checkouts ||= {};
  return s;
}
export function checkoutOf(seal, key) {
  const c = (seal.checkouts[key] ||= {});
  c.known ||= {}; c.files ||= {}; c.flagged ||= {};
  return c;
}
const sleep = (ms) => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
export function writeSeal(common, seal) {
  const f = sealFile(common), tmp = `${f}.${process.pid}.tmp`;
  writeFileSync(tmp, JSON.stringify(seal));
  for (let i = 0; ; i++) {
    try { renameSync(tmp, f); return; } catch (e) { if (i >= 20) { try { unlinkSync(tmp); } catch {} throw e; } sleep(50); }
  }
}
export function saveCopy(common, buf, sha) {
  mkdirSync(copyDir(common), { recursive: true });
  const p = join(copyDir(common), sha + '.jsonl');
  if (!existsSync(p)) writeFileSync(p, buf);
  return p;
}
export function readCopy(common, sha) { try { return readFileSync(join(copyDir(common), sha + '.jsonl')); } catch { return null; } }
export function dropCopy(common, sha) { try { unlinkSync(join(copyDir(common), sha + '.jsonl')); } catch {} }

// The lock: a file made with exclusive create. The tool holds it for its whole run, at most 281 ms here (t8-0104: its
// dry run on the real journal, node start included). At most 21 processes of one session take it at once (the app's
// 20 helpers, t7-0603, and the session), so a lock older than 21 holds is a crashed holder and is taken over, and a
// waiter (the tool, the journal watch) outlasts one crashed holder plus a full queue.
const HOLD_MAX_MS = 281; // t8-0104
const STALE_MS = 21 * HOLD_MAX_MS; // 5.9 s (t8-0104, t7-0603)
export const LOCK_WAIT_MS = 2 * STALE_MS; // 11.8 s
const LOCK = 'journal-seal.lock';
export function lockHeld(common) {
  try { return Date.now() - statSync(join(common, LOCK)).mtimeMs < STALE_MS; } catch { return false; }
}
export function lock(common, waitMs) {
  const p = join(common, LOCK);
  const end = Date.now() + waitMs;
  for (;;) {
    try {
      const fd = openSync(p, 'wx');
      writeSync(fd, `${process.pid} ${new Date().toISOString()}\n`);
      closeSync(fd);
      return () => { try { unlinkSync(p); } catch {} };
    } catch (e) {
      if (e && e.code !== 'EEXIST') throw e;
      try { if (Date.now() - statSync(p).mtimeMs >= STALE_MS) { unlinkSync(p); continue; } } catch {}
      if (Date.now() >= end) return null;
      sleep(50);
    }
  }
}

// Whether a journal file's present bytes are a state the journal may be in: the state the tool last wrote, or HEAD's
// (when HEAD has moved since the tool wrote it, or the tool never wrote it). buf null: the file is missing.
// Returns { ok, sha, why }.
// headBuf (optional): reads HEAD's bytes, so a checkout whose line ends git converts (core.autocrlf) still matches HEAD.
export function judgeFile(rel, buf, entry, headBlob, head, headBuf) {
  const sealedNow = entry && entry.head === head; // the tool wrote it at this very commit: only its state is right
  if (buf == null) {
    if (!headBlob && !sealedNow) return { ok: true, sha: null };
    return { ok: false, sha: null, why: 'removed' };
  }
  const sha = sha256(buf);
  if (entry && sha === entry.sha) return { ok: true, sha };
  if (!/\.jsonl$/i.test(rel)) return { ok: false, sha, why: 'not a journal file' };
  const crlf = (b) => b.toString('utf8').replace(/\r\n/g, '\n');
  const hb = headBlob && blobSha(buf) !== headBlob && headBuf ? headBuf() : null;
  if (headBlob && (blobSha(buf) === headBlob || (hb && crlf(hb) === crlf(buf)))) {
    if (sealedNow) return { ok: false, sha, why: 'set back to the last commit' };
    return { ok: true, sha };
  }
  return { ok: false, sha, why: entry ? 'changed' : (headBlob ? 'changed' : 'new') };
}

// What differs between a base text and the present one, by lines: { lost: [ids or line starts], added: [...] }.
export function lineDiff(baseBuf, buf) {
  const name = (l) => idOfLine(l) || JSON.stringify(l.slice(0, 40));
  const base = linesOf(baseBuf ? baseBuf.toString('utf8') : ''), now = linesOf(buf ? buf.toString('utf8') : '');
  const count = new Map();
  for (const l of now) count.set(l, (count.get(l) || 0) + 1);
  const lost = [];
  for (const l of base) { const c = count.get(l) || 0; if (c > 0) count.set(l, c - 1); else lost.push(name(l)); }
  const left = new Map();
  for (const l of base) left.set(l, (left.get(l) || 0) + 1);
  const added = [];
  for (const l of now) { const c = left.get(l) || 0; if (c > 0) left.set(l, c - 1); else added.push(name(l)); }
  return { lost, added };
}

// The local date, YYYY-MM-DD: the folder a record is filed under on the day it is written.
export function today() {
  const d = new Date();
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
}
