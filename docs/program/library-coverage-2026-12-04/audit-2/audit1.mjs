// Audit 2, read-only analysis of the library (journal integrity, record quality, coverage variants, board).
import { readFileSync, readdirSync, statSync, existsSync } from 'node:fs';
import { join, basename, dirname } from 'node:path';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
const top = process.cwd().split("\\").join('/'); // run from the repository root
const R = await import('file:///' + top + '/tools/journal-rules.mjs');
const C = await import('file:///' + top + '/tools/check-record.mjs');
const git = (...a) => execFileSync('git', ['-c', 'core.longpaths=true', '-c', 'core.quotepath=false', '-C', top, ...a], { encoding: 'utf8', maxBuffer: 1 << 28 });
const P = (...a) => console.log(...a);
const cut = (s, n) => { s = String(s || ''); return s.length > n ? s.slice(0, n) + '…' : s; };
const q = (xs, p) => { if (!xs.length) return 0; const s = [...xs].sort((a, b) => a - b); return s[Math.min(s.length - 1, Math.floor(p * s.length))]; };

// ---------- the journal
const jdir = join(top, 'library', 'journal');
const recs = []; const badLines = [];
for (const d of readdirSync(jdir).sort()) for (const f of readdirSync(join(jdir, d)).sort()) {
  if (!f.endsWith('.jsonl')) { badLines.push(`not jsonl: ${d}/${f}`); continue; }
  const text = readFileSync(join(jdir, d, f), 'utf8');
  let n = 0;
  for (const line of text.split(/\r?\n/)) { n++; if (!line.trim()) continue; let o = null; try { o = JSON.parse(line); } catch { badLines.push(`${d}/${f}:${n}`); continue; } const raw = o; o = { ...o }; for (const k of ['evidence','see','handles','footprint','supersedes']) if (k in o && !Array.isArray(o[k])) o[k] = o[k] ? [String(o[k])] : []; recs.push({ o, raw, line, folder: d, stem: f.slice(0, -6), ln: n }); }
}
const byId = new Map(); for (const r of recs) { if (!byId.has(r.o.id)) byId.set(r.o.id, []); byId.get(r.o.id).push(r); }
const supBy = new Map(); for (const r of recs) for (const s of r.o.supersedes || []) { if (!supBy.has(s)) supBy.set(s, []); supBy.get(s).push(r); }
const isX = (r) => /^x\d+-/.test(r.o.id);
const pre = (r) => (R.parseId(r.o.id) || {}).prefix || '?';
const cur = recs.filter((r) => !supBy.has(r.o.id));
P('== A. journal');
P(`lines ${recs.length}, unparsable ${badLines.length}, current ${cur.length}, superseded ${recs.length - cur.length}; extractor ${recs.filter(isX).length}; sessions ${recs.filter((r) => !isX(r)).length} (current ${cur.filter((r) => !isX(r)).length})`);
// validation by the tool's own rules
const errClass = new Map();
for (const r of recs) {
  const errs = R.validateRecord(r.raw, { where: 'W', stem: r.stem, uses: (id) => (byId.get(id) || []).map((x) => x.folder + '/' + x.stem), exists: (id) => byId.has(id) });
  for (const e of errs) { const k = e.replace(/^W: /, '').replace(/"[^"]*"/g, '"…"').slice(0, 90); if (!errClass.has(k)) errClass.set(k, []); errClass.get(k).push(r.o.id + '@' + r.folder); }
}
P('validateRecord errors over the whole journal:', errClass.size ? '' : 'none');
for (const [k, v] of [...errClass].sort((a, b) => b[1].length - a[1].length)) P(`  ${v.length} x ${k}  e.g. ${v.slice(0, 4).join(', ')}`);
const dup = [...byId].filter(([, v]) => v.length > 1); P(`duplicate ids: ${dup.length}`);
// folder date vs record date; by vs prefix
const dm = recs.filter((r) => r.o.date && r.o.date !== r.folder);
const dmBy = new Map(); for (const r of dm) { const k = `${r.stem}@${r.folder}`; dmBy.set(k, (dmBy.get(k) || 0) + 1); }
P(`record date differs from its folder: ${dm.length} (later than folder: ${dm.filter((r) => r.o.date > r.folder).length}); by file: ${[...dmBy].sort((a, b) => b[1] - a[1]).slice(0, 14).map(([k, v]) => k + ':' + v).join(' ')}`);
P(`no date: ${recs.filter((r) => !r.o.date).length}; by != prefix: ${recs.filter((r) => r.o.by && r.o.by !== pre(r)).length}; stem != prefix: ${recs.filter((r) => r.stem !== pre(r)).length}`);
// supersession
const crossSup = []; for (const [old, by] of supBy) for (const b of by) { const o = byId.get(old); if (o && pre(o[0]) !== pre(b) && b.o.kind !== 'adjudication') crossSup.push(`${b.o.id}>${old}`); }
P(`supersedes: ${supBy.size} ids replaced; by another writer without adjudication: ${crossSup.length} ${crossSup.slice(0, 12).join(' ')}`);
const props = recs.filter((r) => r.o.kind === 'open' && /^\s*proposed correction of\b/i.test(r.o.claim || ''));
const adjSee = new Set(recs.filter((r) => r.o.kind === 'adjudication').flatMap((r) => r.o.see || []));
P(`proposed corrections: ${props.length}; closed by an adjudication's see: ${props.filter((r) => adjSee.has(r.o.id)).length}; undecided: ${props.filter((r) => !adjSee.has(r.o.id) && !supBy.has(r.o.id)).length} (oldest ${props.filter((r) => !adjSee.has(r.o.id)).map((r) => r.o.date).sort()[0]})`);
P(`evidence entries that are record ids: ${recs.filter((r) => (r.o.evidence || []).some((e) => R.ID_RE.test(e.trim()))).length}; records without evidence (sessions, current): ${cur.filter((r) => !isX(r) && !(r.o.evidence || []).length).length} of ${cur.filter((r) => !isX(r)).length}`);
// groups
const group = (r) => isX(r) ? 'x' : /^lc\d$/.test(pre(r)) ? 'backfill lc1-6' : ['lf', 'lce'].includes(pre(r)) ? 'fixers lf,lce' : r.folder < '2026-11-25' ? 'sessions <11-25' : 'sessions >=11-25';
const groups = ['x', 'sessions <11-25', 'sessions >=11-25', 'backfill lc1-6', 'fixers lf,lce'];
P('== B. quality by group: n | claim median p95 max | >869 | line>1500 | no handles | rulings (no quote) | mistakes+rulings without when | status mix');
for (const g of groups) {
  const xs = recs.filter((r) => group(r) === g); const cl = xs.map((r) => (r.o.claim || '').length);
  const rul = xs.filter((r) => r.o.kind === 'ruling'); const st = new Map(); for (const r of xs) st.set(r.o.status, (st.get(r.o.status) || 0) + 1);
  const rm = xs.filter((r) => r.o.kind === 'ruling' || r.o.kind === 'mistake');
  P(`  ${g}: ${xs.length} | ${q(cl, 0.5)} ${q(cl, 0.95)} ${Math.max(0, ...cl)} | ${cl.filter((c) => c > 869).length} | ${xs.filter((r) => r.line.length > 1500).length} | ${xs.filter((r) => !(r.o.handles || []).length).length} | ${rul.length} (${rul.filter((r) => !r.o.quote).length}) | ${rm.filter((r) => !r.o.when).length}/${rm.length} | ${[...st].sort((a, b) => b[1] - a[1]).map(([k, v]) => k + ':' + v).join(' ')}`);
}
const kindsOf = (g) => { const m = new Map(); for (const r of recs.filter((r) => group(r) === g)) m.set(r.o.kind, (m.get(r.o.kind) || 0) + 1); return [...m].map(([k, v]) => k + ':' + v).join(' '); };
P('  kinds backfill:', kindsOf('backfill lc1-6'), '| fixers:', kindsOf('fixers lf,lce'), '| sessions>=11-25:', kindsOf('sessions >=11-25'));
P('  rulings whose status is not owner:', recs.filter((r) => r.o.kind === 'ruling' && r.o.status !== 'owner').map((r) => r.o.id + '[' + r.o.status + ']').slice(0, 20).join(' '));
P('  status owner on non-rulings (sessions):', recs.filter((r) => !isX(r) && r.o.kind !== 'ruling' && r.o.status === 'owner').length);
P('-- backfill rulings (lc*):');
for (const r of recs.filter((r) => /^lc\d$/.test(pre(r)) && r.o.kind === 'ruling')) P(`  ${r.o.id} [${r.o.status}] quote:${r.o.quote ? 'yes(' + r.o.quote.length + ')' : 'NO'} date:${r.o.date} see:${(r.o.see || []).join(',')} | ${cut(r.o.claim, 170)}`);
P('-- lf adjudications and lce/lf facts (first 140 chars):');
for (const r of recs.filter((r) => ['lf'].includes(pre(r)))) P(`  ${r.o.id} ${r.o.kind} sup:${(r.o.supersedes || []).join(',') || '-'} see:${(r.o.see || []).slice(0, 6).join(',')} | ${cut(r.o.claim, 140)}`);
// the audit's two lists
const cov = join(top, 'docs/program/library-coverage-2026-12-04');
for (const f of ['unmarked-replacements.txt', 'unmarked-replacements-after.txt', 'rulings-holding-results.txt', 'rulings-holding-results-after.txt']) {
  if (!existsSync(join(cov, f))) { P(`  ${f}: missing`); continue; }
  const t = readFileSync(join(cov, f), 'utf8'); const ids = [...new Set((t.match(/^[a-z][a-z0-9]*-\d{4,}/gm) || []))];
  P(`-- ${f}: ${t.split('\n').length} lines, ${ids.length} ids at line start`);
  if (/after/.test(f)) P('   head:', cut(t.split('\n').slice(0, 6).join(' / '), 600));
  else {
    const seeOf = new Map(); for (const r of recs) for (const s of r.o.see || []) { if (!seeOf.has(s)) seeOf.set(s, []); seeOf.get(s).push(r); }
    let settled = 0, superseded = 0; const rows = [];
    for (const id of ids) {
      const lfs = (seeOf.get(id) || []).filter((r) => (r.o.handles || []).some((h) => /audit l0[89]/i.test(h)));
      if (lfs.length) settled++; if (supBy.has(id)) superseded++;
      rows.push(`${id}:${lfs.map((r) => r.o.id + (r.o.supersedes ? '>' + r.o.supersedes.join('+') : '')).join('/') || 'none'}${supBy.has(id) ? '(itself superseded)' : ''}`);
    }
    P(`   settled by an lf record naming it: ${settled} of ${ids.length}; itself superseded now: ${superseded}`); P('   ' + rows.join(' '));
  }
}
// ---------- C. coverage variants
P('== C. coverage');
const tracked = git('ls-files', '-z').split('\0').filter(Boolean);
const untracked = git('ls-files', '-z', '--others', '--exclude-standard').split('\0').filter(Boolean);
const lines = recs.map((r) => r.line);
const { recorded } = C.recordIndex(lines, [...tracked, ...untracked]);
const since = '2026-11-18';
const addedLog = git('log', `--since=${since}`, '--no-merges', '--diff-filter=A', '--name-only', '--date=short', '--format=%x01%ad');
const added = new Map();
for (const block of addedLog.split('\x01').filter(Boolean)) { const [day, ...fs] = block.split(/\r?\n/).filter(Boolean); for (const f of fs) added.set(f, day); }
const sinceMs = Date.parse(since + 'T00:00:00Z'); const untrackedSet = new Set(untracked);
for (const f of untracked) { try { const m = statSync(join(top, f)).mtimeMs; if (m >= sinceMs && !added.has(f)) added.set(f, new Date(m).toISOString().slice(0, 10)); } catch {} }
const hayCur = cur.map((r) => ({ r, all: C.expand(r.line).toLowerCase().replace(/\\\\/g, '/'), ch: ((r.o.claim || '') + ' ' + (r.o.handles || []).join(' ')).toLowerCase(), ev: C.expand((r.o.evidence || []).join(' ')).toLowerCase() }));
const nameCount = new Map(); for (const f of [...tracked, ...untracked]) { const b = basename(f).toLowerCase(); nameCount.set(b, (nameCount.get(b) || 0) + 1); }
const esc = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
function naming(f) { // the current records that name f, strictly (a path boundary before the match)
  const p = f.toLowerCase(), b = basename(p), two = basename(dirname(p)) + '/' + b;
  const reP = new RegExp('(^|[^a-z0-9_./-])' + esc(p)), reTwo = new RegExp('(^|[^a-z0-9_.-])' + esc(two)), reB = new RegExp('(^|[^a-z0-9_.-])' + esc(b));
  const uniq = (nameCount.get(b) || 0) === 1;
  return hayCur.filter((h) => reP.test(h.all) || reTwo.test(h.all) || (uniq && reB.test(h.all)));
}
const allMd = [...added.keys()].filter((f) => f.endsWith('.md') && existsSync(join(top, f)));
const docs = allMd.filter(C.isWorkResult).sort();
const seen = new Map(); const rows = [];
for (const f of docs) { const buf = readFileSync(join(top, f)); const h = createHash('sha256').update(buf).digest('hex'); if (seen.has(h)) continue; seen.set(h, 1);
  const ok = recorded(f); const nm = naming(f); const b = basename(f).toLowerCase();
  const inClaim = nm.filter((h2) => h2.ch.includes(b) || h2.ch.includes(f.toLowerCase())); const evOnly = nm.filter((h2) => h2.ev.includes(b) && !h2.ch.includes(b));
  rows.push({ f, day: added.get(f), size: buf.length, ok, strict: nm.length, inClaim: inClaim.length, backfill: nm.filter((h2) => /^lc\d-/.test(h2.r.o.id)).length, nonBackfill: nm.filter((h2) => !/^lc\d-/.test(h2.r.o.id)).length, untracked: untrackedSet.has(f) });
}
P(`work-result documents (name rule), one per content: ${rows.length}; recorded by the tool's test: ${rows.filter((x) => x.ok).length}; by a strict name match: ${rows.filter((x) => x.strict).length}; untracked: ${rows.filter((x) => x.untracked).length}`);
P(`  tool says recorded but strict says not: ${rows.filter((x) => x.ok && !x.strict).map((x) => x.f).join(' ; ') || 'none'}`);
P(`  not recorded: ${rows.filter((x) => !x.ok).map((x) => x.f).join(' ; ')}`);
const okRows = rows.filter((x) => x.strict);
P(`  named only by backfill records: ${okRows.filter((x) => !x.nonBackfill).length}; naming records per document: 1 -> ${okRows.filter((x) => x.strict === 1).length}, 2 -> ${okRows.filter((x) => x.strict === 2).length}, 3-5 -> ${okRows.filter((x) => x.strict >= 3 && x.strict <= 5).length}, 6+ -> ${okRows.filter((x) => x.strict > 5).length}`);
P(`  documents of 20 KB or more with at most 2 naming records: ${okRows.filter((x) => x.size >= 20000 && x.strict <= 2).length} of ${okRows.filter((x) => x.size >= 20000).length}; total bytes of the ${rows.length}: ${Math.round(rows.reduce((a, x) => a + x.size, 0) / 1024)} KB`);
P(`  named in no claim or handle (only evidence, see, note): ${okRows.filter((x) => !x.inClaim).length} of ${okRows.length}`);
P('  largest with <=2 naming records: ' + okRows.filter((x) => x.strict <= 2).sort((a, b) => b.size - a.size).slice(0, 14).map((x) => `${x.f}(${Math.round(x.size / 1024)}K,${x.strict})`).join(' ; '));
// the wider denominator: every markdown file added since, outside archives, briefs, notes, READMEs
const wide = allMd.filter((f) => !C.OUT.test(f) && !C.NOT_RESULT.test(f) && !/^\.claude\/(skills|agents)\//.test(f) && !/^case-studies\//.test(f));
const wideRest = wide.filter((f) => !C.isWorkResult(f));
const seen2 = new Map(); const wrows = [];
for (const f of wideRest) { const buf = readFileSync(join(top, f)); const h = createHash('sha256').update(buf).digest('hex'); if (seen2.has(h)) continue; seen2.set(h, 1); wrows.push({ f, size: buf.length, ok: recorded(f), strict: naming(f).length, day: added.get(f), untracked: untrackedSet.has(f) }); }
P(`markdown added since ${since} outside archives/briefs/notes/READMEs: ${wide.length}; of them NOT work-result by name: ${wrows.length} (one per content), ${Math.round(wrows.reduce((a, x) => a + x.size, 0) / 1024)} KB; named by a current record: tool test ${wrows.filter((x) => x.ok).length}, strict ${wrows.filter((x) => x.strict).length}`);
const fold = (f) => f.split('/').slice(0, 3).join('/'); const fm = new Map();
for (const x of wrows) { const k = fold(x.f); const e = fm.get(k) || { n: 0, un: 0, kb: 0 }; e.n++; if (!x.strict) { e.un++; e.kb += x.size / 1024; } fm.set(k, e); }
P('  unnamed by folder (unnamed/all, KB unnamed): ' + [...fm].filter(([, e]) => e.un).sort((a, b) => b[1].kb - a[1].kb).slice(0, 22).map(([k, e]) => `${k} ${e.un}/${e.n} ${Math.round(e.kb)}K`).join(' ; '));
P('  largest unnamed: ' + wrows.filter((x) => !x.strict).sort((a, b) => b.size - a.size).slice(0, 30).map((x) => `${x.f}(${Math.round(x.size / 1024)}K${x.untracked ? ',untracked' : ''})`).join(' ; '));
const fromSplit = (x) => (x.day || '') >= '2026-11-25';
P(`  the same from 2026-11-25: unnamed ${wrows.filter((x) => fromSplit(x) && !x.strict).length} of ${wrows.filter(fromSplit).length}`);
// commits
const raw = git('log', `--since=${since}`, '--no-merges', '--name-only', '--date=short', '--format=%x01%h %ad%x02%s%n%b%x03');
const ids = new Set(recs.map((r) => r.o.id));
const SKIP = /^library\/journal\/|(^|\/)(README|INDEX|STATE|CLAUDE|DONE|NOTES|BRIEF)\.md$|\.json$|\.lock$|\.(png|jpg|svg)$/i;
const commits = raw.split('\x01').filter(Boolean).map((c) => { const [hd, rest] = c.split('\x02'); const [h, day] = hd.split(' '); const [msg, files] = rest.split('\x03'); return { h, day, subj: msg.split(/\r?\n/)[0], msg, files: (files || '').split(/\r?\n/).filter(Boolean) }; });
let byIdN = 0, byJ = 0, byFileOld = 0, byFileBackfillOnly = 0; const un = [];
for (const c of commits) {
  if ((c.msg.match(/\b[a-z][a-z0-9]*-\d{4,}\b/g) || []).some((i) => ids.has(i))) { byIdN++; continue; }
  if (c.files.some((f) => /^library\/journal\/.*\.jsonl$/.test(f))) { byJ++; continue; }
  const fs = c.files.filter((f) => !SKIP.test(f) && !C.OUT.test(f));
  if (fs.some((f) => recorded(f, c.day))) { byFileOld++; if (!fs.some((f) => naming(f).some((h) => !/^(lc\d|lce|lf)-/.test(h.r.o.id) && (h.r.o.date || '') >= c.day))) byFileBackfillOnly++; continue; }
  un.push(c);
}
P(`commits ${commits.length}: by id ${byIdN}, adds records ${byJ}, by file ${byFileOld} (of these linked only through records the fixing sessions wrote on 2026-12-04: ${byFileBackfillOnly}); unlinked ${un.length}`);
const stream = (s) => (s.split(':')[0] || s).split(',')[0].trim().slice(0, 28); const sm = new Map(); for (const c of un) { const k = stream(c.subj); sm.set(k, (sm.get(k) || 0) + 1); }
P('  unlinked by subject start: ' + [...sm].sort((a, b) => b[1] - a[1]).slice(0, 22).map(([k, v]) => `${k}:${v}`).join(' ; '));
P('  commits with a "No record:" line: ' + commits.filter((c) => /^[ \t]*No record:/im.test(c.msg)).map((c) => `${c.h} ${cut(c.subj, 50)} [${cut((c.msg.match(/^[ \t]*No record:.*$/im) || [''])[0], 110)}]`).join(' ; '));
// ---------- D. the board
P('== D. board');
const board = readFileSync(join(top, 'library/INDEX.md'), 'utf8'); const bl = board.split(/\r?\n/);
const b0 = bl.findIndex((l) => /board:generated:begin/.test(l)), b1 = bl.findIndex((l) => /board:generated:end/.test(l));
const hand = [...bl.slice(0, b0), ...bl.slice(b1 + 1)].join('\n'); const gen = bl.slice(b0, b1 + 1).join('\n');
const named = (t) => { const s = new Set(); for (const m of t.matchAll(/\b([a-z][a-z0-9]*)-(\d{4,})\b/g)) s.add(m[1] + '-' + m[2]); for (const m of t.matchAll(/\b([a-z][a-z0-9]*)-(\d{4,}) to (?:\1-)?(\d{4,})\b/g)) for (let n = +m[2]; n <= +m[3] && n - +m[2] < 5000; n++) s.add(m[1] + '-' + String(n).padStart(4, '0')); return s; };
const handIds = named(hand), genIds = named(gen);
P(`bytes ${Buffer.byteLength(board)} (hand-written ${Buffer.byteLength(hand)}, generated ${Buffer.byteLength(gen)}), lines ${bl.length}, longest line ${Math.max(...bl.map((l) => l.length))}, lines over 500 chars ${bl.filter((l) => l.length > 500).length}`);
const handSup = [...handIds].filter((id) => supBy.has(id)); P(`hand-written lines name ${handIds.size} ids; of them superseded: ${handSup.length} ${handSup.slice(0, 30).join(' ')}; not in journal: ${[...handIds].filter((id) => !byId.has(id)).slice(0, 12).join(' ')}`);
const sc = cur.filter((r) => !isX(r));
for (const k of ['ruling', 'fact', 'result', 'hypothesis', 'open', 'mistake']) { const xs = sc.filter((r) => r.o.kind === k); const h = xs.filter((r) => handIds.has(r.o.id)); const lastH = h.map((r) => r.o.date).sort().pop(); P(`  ${k}: current ${xs.length}; with a hand-written line ${h.length} (newest ${lastH}); only as a number in the generated block ${xs.filter((r) => !handIds.has(r.o.id) && genIds.has(r.o.id)).length}; nowhere ${xs.filter((r) => !handIds.has(r.o.id) && !genIds.has(r.o.id)).length}`); }
const rulHandByDay = new Map(); for (const r of sc.filter((r) => r.o.kind === 'ruling')) { const d = r.o.date; const e = rulHandByDay.get(d) || [0, 0]; e[handIds.has(r.o.id) ? 0 : 1]++; rulHandByDay.set(d, e); }
P('  rulings by day (with a line / number only): ' + [...rulHandByDay].sort().map(([d, e]) => `${d.slice(5)} ${e[0]}/${e[1]}`).join(' ; '));
P('  NEXT line: ' + cut(bl.find((l) => /^0\. NEXT/.test(l)), 420));
// seal
try { const common = git('rev-parse', '--path-format=absolute', '--git-common-dir').trim(); const sf = join(common, 'journal-seal.json'); const s = JSON.parse(readFileSync(sf, 'utf8'));
  P(`== E. seal: ${statSync(sf).size} bytes, lines ${Object.keys(s.lines || {}).length}, issued prefixes ${Object.keys(s.issued || {}).length}, checkouts ${Object.keys(s.checkouts || {}).length}; journal lines not in the seal: ${recs.filter((r) => !s.lines[R.lineSha(r.line)]).length}`);
} catch (e) { P('seal: ' + e.message); }
P(`unpushed commits on bilal/build: ${(() => { try { return git('rev-list', '--count', 'origin/bilal/build..HEAD').trim(); } catch { return 'no upstream'; } })()}`);
