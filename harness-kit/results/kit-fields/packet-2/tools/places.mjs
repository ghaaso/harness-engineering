// places.mjs: eligible places, draw and templates for packet 2.
// usage: node --max-old-space-size=8000 tools/places.mjs          writes places/places.json, places/templates/<job>.json, places/SUMMARY.md
//        node tools/places.mjs --verify <clone> <job>             on a fresh clone: does each place's end span text still hash as recorded
import { execFileSync, spawnSync } from 'node:child_process'; import { createHash } from 'node:crypto'; import { createRequire } from 'node:module';
import fs from 'node:fs'; import path from 'node:path'; import readline from 'node:readline'; import os from 'node:os';
const HERE = path.resolve(import.meta.dirname, '..'); const OUT = path.join(HERE, 'places');
const KS = 'C:/Users/User/Documents/projects/kit-sandbox/'; const CB = 'C:/Users/User/Documents/projects/kit-sandbox-codebases/';
const SEED = 20261211;
const sha = (s) => createHash('sha256').update(s).digest('hex');
const git = (repo, args) => execFileSync('git', ['-c', 'core.quotepath=off', '-C', repo, ...args], { encoding: 'utf8', maxBuffer: 2 ** 31 - 1 });
const spanText = (text, a, b) => text.replace(/\r/g, '').split('\n').slice(a - 1, b).join('\n');

if (process.argv[2] === '--verify') {
  const [, , , clone, job] = process.argv; const P = JSON.parse(fs.readFileSync(path.join(OUT, 'places.json'), 'utf8')).places.filter((p) => p.job === job);
  if (!P.length) { console.log('no places for job ' + job); process.exit(2); }
  const cache = new Map(); let bad = 0;
  for (const p of P) {
    const k = p.end + ':' + p.file; let t = cache.get(k);
    if (t === undefined) { try { t = execFileSync('git', ['-C', clone, 'show', k], { encoding: 'utf8', maxBuffer: 2 ** 30, stdio: ['ignore', 'pipe', 'ignore'] }); } catch { t = null; } cache.set(k, t); }
    const ok = t !== null && sha(spanText(t, p.span[0], p.span[1])) === p.sha256;
    if (!ok) bad++; console.log((ok ? 'OK       ' : 'MISMATCH ') + p.id);
  }
  console.log(`checked ${P.length}, mismatches ${bad}`); process.exit(bad ? 1 : 0);
}

const ts = createRequire(import.meta.url)(KS + 'tools/node_modules/typescript');
const EMPTY = '4b825dc642cb6eb9a060e54bf8d69288fbf21569';
const JOBS = [ // order matters (draw sizes 34, 33, 33 and m1 17, 17, 16)
  { id: 'hono-w1-3', cb: 'hono', lang: 'ts', kind: 'places that need thought', c4: 34, m1: 17 }, { id: 'hono-w5', cb: 'hono', lang: 'ts', kind: 'linked places', c4: 33, m1: 17 }, { id: 'hono-pr02', cb: 'hono', lang: 'ts', kind: 'many like places', c4: 33, m1: 16 },
  { id: 'black-w2-4', cb: 'black', lang: 'py', kind: 'linked places', c4: 34, m1: 17 }, { id: 'black-pr11', cb: 'black', lang: 'py', kind: 'places that need thought', c4: 33, m1: 17 }, { id: 'black-pr01', cb: 'black', lang: 'py', kind: 'many like places', c4: 33, m1: 16 },
  { id: 'core-w2-4', cb: 'core', lang: 'ts', kind: 'places that need thought', m1only: 25 }, { id: 'core-pr09', cb: 'core', lang: 'ts', kind: 'linked places', m1only: 25 },
];
const facts = JSON.parse(fs.readFileSync(KS + 'runs2/formula/c2/facts.json', 'utf8'));
function mulberry32(a) { return () => { a |= 0; a = (a + 0x6D2B79F5) | 0; let t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; }; }

// ---------- batch reading of files at commits ----------
function catBatch(repo, specs) { // specs 'sha:path' -> Map spec -> text|null
  const m = new Map(); if (!specs.length) return m;
  const cat = execFileSync('git', ['-c', 'core.quotepath=off', '-C', repo, 'cat-file', '--batch'], { input: specs.join('\n') + '\n', maxBuffer: 2 ** 31 - 1 });
  let pos = 0, i = 0;
  while (pos < cat.length && i < specs.length) { const nl = cat.indexOf(10, pos); const hdr = cat.subarray(pos, nl).toString().split(' ');
    if (hdr[hdr.length - 1] === 'missing') { m.set(specs[i++], null); pos = nl + 1; continue; }
    const size = +hdr[2]; m.set(specs[i++], cat.subarray(nl + 1, nl + 1 + size).toString('utf8').replace(/\r/g, '')); pos = nl + 1 + size + 1; }
  return m;
}

// ---------- parsers: file text -> items [{qname, kind, first, last, hdr: [start, end] char offsets of header or null}] ----------
const lineStarts = (t) => { const a = [0]; for (let i = 0; i < t.length; i++) if (t[i] === '\n') a.push(i + 1); return a; };
function parseTS(file, text) {
  const ext = path.extname(file).toLowerCase(); const sk = ext === '.tsx' ? ts.ScriptKind.TSX : ext === '.jsx' ? ts.ScriptKind.JSX : /^\.[cm]?js$/.test(ext) ? ts.ScriptKind.JS : ts.ScriptKind.TS;
  const sf = ts.createSourceFile(file, text, ts.ScriptTarget.ESNext, true, sk); const items = [];
  const ln = (pos) => sf.getLineAndCharacterOfPosition(pos).line + 1;
  const isFn = (e) => e && (ts.isArrowFunction(e) || ts.isFunctionExpression(e));
  const unwrap = (e) => { while (e && (ts.isParenthesizedExpression(e) || ts.isAsExpression(e) || ts.isSatisfiesExpression?.(e) || ts.isTypeAssertionExpression(e))) e = e.expression; return e; };
  const add = (qname, kind, node, hdrEnd, start = node.getStart(sf)) => items.push({ qname, kind, first: ln(start), last: ln(node.end - 1), hdr: hdrEnd == null ? null : [start, hdrEnd] });
  const body = (fn) => (fn.body ? fn.body.getStart(sf) : null);
  const visit = (nodes, prefix, scope) => {
    for (const n of nodes) {
      if (ts.isFunctionDeclaration(n) && n.name) { if (n.body) { add(prefix + n.name.text, scope === 'func' ? 'nested' : scope === 'class' ? 'method' : 'func', n, body(n)); } }
      else if (ts.isVariableStatement(n)) {
        const ds = n.declarationList.declarations;
        for (const d of ds) { if (!ts.isIdentifier(d.name)) continue; const init = unwrap(d.initializer); const q = prefix + d.name.text;
          if (scope === 'func') { if (isFn(init)) add(q, 'nested', n, body(init), n.getStart(sf)); continue; }
          if (isFn(init)) add(q, 'func', ds.length === 1 ? n : d, body(init), ds.length === 1 ? n.getStart(sf) : d.getStart(sf)); else add(q, 'var', ds.length === 1 ? n : d, null, ds.length === 1 ? n.getStart(sf) : d.getStart(sf)); }
      }
      else if (ts.isClassDeclaration(n) && n.name) { const q = prefix + n.name.text; add(q, 'class', n, null); visitClass(n, q + '.'); }
      else if (ts.isInterfaceDeclaration(n) || ts.isTypeAliasDeclaration(n) || ts.isEnumDeclaration(n)) add(prefix + n.name.text, 'type', n, null);
      else if (ts.isModuleDeclaration(n) && n.body && ts.isModuleBlock(n.body) && scope !== 'func') visit(n.body.statements, prefix + (ts.isIdentifier(n.name) ? n.name.text : n.name.text) + '.', scope);
      else if (ts.isExportAssignment(n) || ts.isExpressionStatement(n)) { /* not an item */ }
    }
  };
  const visitClass = (c, prefix) => {
    for (const m of c.members) {
      const nm = m.name && (ts.isIdentifier(m.name) || ts.isStringLiteral(m.name) || ts.isPrivateIdentifier(m.name)) ? m.name.text : null;
      if (ts.isConstructorDeclaration(m) && m.body) add(prefix + 'constructor', 'method', m, body(m));
      else if (nm && (ts.isMethodDeclaration(m) || ts.isGetAccessorDeclaration(m) || ts.isSetAccessorDeclaration(m))) { if (m.body) add(prefix + nm, 'method', m, body(m)); }
      else if (nm && ts.isPropertyDeclaration(m)) { const init = unwrap(m.initializer); if (isFn(init)) add(prefix + nm, 'method', m, body(init)); else add(prefix + nm, 'var', m, null); }
    }
  };
  visit(sf.statements, '', 'module');
  return { items, text };
}
function parsePY(file, text, pyres) { const r = pyres.get(sha(text)); if (!r || !r.ok) return { items: [], text, error: r && r.error }; return { items: r.items.map((x) => ({ ...x, hdr: x.bodyLine ? { bodyLine: x.bodyLine, bodyCol: x.bodyCol } : null })), text }; }
function pyBatch(texts) { // Map sha -> result via one container run
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'p2spans-')); const inn = path.join(tmp, 'in'), out = path.join(tmp, 'out'); fs.mkdirSync(inn); fs.mkdirSync(out);
  fs.writeFileSync(path.join(inn, 'batch.jsonl'), [...texts].map((t) => JSON.stringify({ id: sha(t), text: t })).join('\n') + '\n');
  fs.copyFileSync(path.join(HERE, 'tools', 'spans.py'), path.join(inn, 'spans.py'));
  const r = spawnSync('docker', ['run', '--rm', '--network', 'none', '-v', inn.replace(/\\/g, '/') + ':/in:ro', '-v', out.replace(/\\/g, '/') + ':/out', 'python:3.12-slim', 'python', '-I', '/in/spans.py', '/in/batch.jsonl', '/out/spans.jsonl'], { encoding: 'utf8', maxBuffer: 2 ** 30 });
  if (r.status !== 0) throw new Error('docker spans failed ' + (r.stderr || '').slice(-300));
  const m = new Map(); for (const l of fs.readFileSync(path.join(out, 'spans.jsonl'), 'utf8').split('\n')) if (l) { const o = JSON.parse(l); m.set(o.id, o); }
  fs.rmSync(tmp, { recursive: true, force: true }); return m;
}
function headerText(p, kind, lang, text, it) { // function/method header, or the whole text for the rest
  const whole = spanText(text, it.first, it.last);
  if (kind !== 'func' && kind !== 'method') return whole;
  if (lang === 'ts') return it.hdr ? text.slice(it.hdr[0], it.hdr[1]).trimEnd() : whole;
  const L = text.split('\n'); if (!it.hdr) return whole; const { bodyLine, bodyCol } = it.hdr;
  const lines = L.slice(it.first - 1, bodyLine - 1); const pre = L[bodyLine - 1].slice(0, bodyCol); if (pre.trim()) lines.push(pre.trimEnd());
  return lines.join('\n').trimEnd();
}

// ---------- records ----------
async function readRecord(file, jobId) {
  const rl = readline.createInterface({ input: fs.createReadStream(file, { highWaterMark: 1 << 24 }), crlfDelay: Infinity });
  for await (const l of rl) { const head = l.slice(0, 3000); if (head.includes('"jobId":"' + jobId + '"') || l.slice(-600).includes('"jobId":"' + jobId + '"')) { const r = JSON.parse(l); if (r.jobId === jobId) { rl.close(); return r; } } }
  throw new Error('record not found ' + jobId);
}
const DEFK = new Set(['func', 'class', 'type', 'var']);

function stratPick(list, k) { // k items, stratified by kind x state in proportion, taken in list order; result in list order
  const key = (p) => p.kind + '|' + p.state; const S = new Map(); for (const p of list) { if (!S.has(key(p))) S.set(key(p), []); S.get(key(p)).push(p); }
  k = Math.min(k, list.length); const quota = new Map(); let given = 0; const rem = [];
  for (const [s, a] of S) { const q = Math.floor(k * a.length / list.length); quota.set(s, q); given += q; rem.push([s, k * a.length / list.length - q]); }
  rem.sort((a, b) => b[1] - a[1]); let i = 0; while (given < k) { const s = rem[i % rem.length][0]; if (quota.get(s) < S.get(s).length) { quota.set(s, quota.get(s) + 1); given++; } i++; if (i > 10000) break; }
  const chosen = new Set(); for (const [s, a] of S) for (const p of a.slice(0, quota.get(s))) chosen.add(p);
  return list.filter((p) => chosen.has(p));
}

const places = [], summary = [];
const pyTexts = new Set(); const work = [];
for (const J of JOBS) {
  const repo = CB + J.cb; const f = facts[J.id]; let rec; try { rec = await readRecord(KS + `runs2/formula/c2/records-${J.cb}.jsonl`, J.id); } catch { rec = await readRecord(KS + `runs2/formula/large/records-${J.cb}.jsonl`, J.id); }
  if (rec.sha !== f.end) throw new Error('record end differs from facts for ' + J.id);
  work.push({ J, repo, base: f.base, end: f.end, rec });
}
// gather texts
for (const w of work) {
  const files = new Set(w.rec.nodes.filter((n) => !n.test && !n.conf && DEFK.has(n.defKind)).map((n) => n.file));
  const ok = w.J.lang === 'py' ? /\.pyi?$/ : /\.(ts|tsx|mts|cts|js|jsx|mjs|cjs)$/i;
  w.files = [...files].filter((p) => ok.test(p)); w.skippedFiles = [...files].filter((p) => !ok.test(p));
  const okE = w.J.lang === 'py' ? /\.pyi?$/ : /\.(ts|tsx|mts|cts|js|jsx|mjs|cjs)$/i; const isTest = (p) => /(^|\/)(__tests__|tests?|spec|runtime[-_]tests)\//.test(p) || /(^|\/)test_[^/]*\.py$/.test(p) || /\.(test|spec)\.[cm]?[jt]sx?$/.test(p) || /(^|\/)conftest\.py$/.test(p);
  w.moveFiles = git(w.repo, ['diff', '--name-only', '--no-renames', '--diff-filter=AM', w.base === EMPTY ? EMPTY : w.base, w.end]).split('\n').filter((p) => p && okE.test(p) && !isTest(p));
  const specs = []; for (const p of w.files) { specs.push(w.end + ':' + p); if (w.base !== EMPTY) specs.push(w.base + ':' + p); } for (const p of w.moveFiles) if (!w.files.includes(p)) specs.push(w.end + ':' + p);
  w.texts = catBatch(w.repo, specs);
  if (w.J.lang === 'py') for (const t of w.texts.values()) if (t != null) pyTexts.add(t);
}
const pyres = pyTexts.size ? pyBatch(pyTexts) : new Map();
const dropLog = {};
for (const w of work) {
  const { J, rec } = w; const parsed = (commit, file) => { const t = w.texts.get(commit + ':' + file); if (t == null) return null; return J.lang === 'ts' ? parseTS(file, t) : parsePY(file, t, pyres); };
  const idx = (pr) => { const m = new Map(); if (!pr) return m; for (const it of pr.items) { if (it.kind === 'nested') { if (!m.has(it.qname)) m.set(it.qname, it); continue; } if (J.lang === 'ts' && m.has(it.qname) && m.get(it.qname).kind === it.kind && !(it.hdr)) continue; m.set(it.qname, it); } return m; };
  const endIdx = new Map(), baseIdx = new Map();
  for (const p of w.files) { endIdx.set(p, idx(parsed(w.end, p))); baseIdx.set(p, w.base === EMPTY ? new Map() : idx(parsed(w.base, p))); }
  for (const p of w.moveFiles) if (!endIdx.has(p)) endIdx.set(p, idx(parsed(w.end, p)));
  const moved = new Map(); // key -> [{file, it}] over the files the job adds or changes
  for (const [file, m] of endIdx) for (const [q, it] of m) { if (it.kind === 'nested') continue; if (!moved.has(q)) moved.set(q, []); moved.get(q).push({ file, it }); }
  const resolve = (n, wantFn) => { const own = endIdx.get(n.file)?.get(n.key); if (own && (!wantFn || own.kind === 'func' || own.kind === 'method' || own.kind === 'nested')) return { file: n.file, it: own, moved: false }; if (n.kind === 'delete') return null;
    const c = (moved.get(n.key) || []).filter((x) => x.file !== n.file && (!wantFn || x.it.kind === 'func' || x.it.kind === 'method')); if (c.length === 1) return { ...c[0], moved: true }; if (c.length > 1) return { ambiguous: true }; return own ? { file: n.file, it: own, moved: false } : null; };
  // links
  const nodes = rec.nodes; const testFiles = new Set(nodes.filter((n) => n.test).map((n) => n.file));
  const byNode = new Map(), byFile = new Map(), out = new Map(); // out: node -> Set of target nodes (non-test)
  const addTo = (m, k, v) => { let s = m.get(k); if (!s) m.set(k, s = new Set()); s.add(v); };
  for (const l of rec.links) { const a = nodes[l.u], b = nodes[l.v]; if (!a || !b) continue;
    if (a.test && !b.test) { addTo(byNode, l.v, a.file); addTo(byFile, b.file, a.file); } else if (b.test && !a.test) { addTo(byNode, l.u, b.file); addTo(byFile, a.file, b.file); }
    else if (!a.test && !b.test && !a.conf && !b.conf && l.u !== l.v) addTo(out, l.u, l.v); }
  w.reachOf = (n) => [...new Set([...(byNode.get(n.i) || []), ...(byFile.get(n.file) || [])])].filter((t) => testFiles.has(t)).sort();
  // eligible places
  const el = []; const drop = { notCodeFile: 0, deletedAtEnd: 0, notFoundByParser: 0, ambiguousMove: 0, nestedOrOther: 0, parseError: 0 };
  for (const n of nodes) {
    if (n.test || n.conf || n.defKind !== 'func') continue;
    if (w.skippedFiles.includes(n.file)) { drop.notCodeFile++; continue; }
    const rs = resolve(n, true);
    if (!rs) { if (n.kind === 'delete') drop.deletedAtEnd++; else drop.notFoundByParser++; continue; }
    if (rs.ambiguous) { drop.ambiguousMove++; continue; }
    const it = rs.it; const efile = rs.file;
    if (it.kind !== 'func' && it.kind !== 'method') { drop.nestedOrOther++; continue; }
    const text = w.texts.get(w.end + ':' + efile); const b = baseIdx.get(n.file)?.get(n.key);
    const changed0 = (x) => !!(x && (x.kind === 'func' || x.kind === 'method'));
    const body = spanText(text, it.first, it.last); const changed = !!(b && (b.kind === 'func' || b.kind === 'method'));
    el.push({ node: n, it, text, id: `${J.id}:${efile}::${n.key}`, codebase: J.cb, job: J.id, jobKind: J.kind, base: w.base, end: w.end, file: efile, baseFile: changed0(b) ? n.file : null, moved: rs.moved, qname: n.key, kind: it.kind, state: changed ? 'changed' : 'new',
      span: [it.first, it.last], baseSpan: changed ? [b.first, b.last] : null, sha256: sha(body), lines: it.last - it.first + 1, reach: w.reachOf(n), recordKind: n.kind });
  }
  { const byId = new Map(); for (const p of el.slice()) { const q = byId.get(p.id); if (!q) byId.set(p.id, p); else { q.reach = [...new Set([...q.reach, ...p.reach])].sort(); el.splice(el.indexOf(p), 1); drop.duplicateNode = (drop.duplicateNode || 0) + 1; } } }
  w.drop = drop; w.eligible = el; dropLog[J.id] = drop;
  // template
  if (!J.m1only) {
    const seen = new Set(), seenNodes = new Set(), ent = [];
    for (const n of nodes) { if (n.test || n.conf || n.kind === 'delete' || !DEFK.has(n.defKind) || w.skippedFiles.includes(n.file)) continue;
      const rs = resolve(n, false); if (!rs || rs.ambiguous || rs.it.kind === 'nested') continue; const it = rs.it; const k = rs.file + '::' + n.key; if (seen.has(k)) continue; seen.add(k); seenNodes.add(n.i);
      ent.push({ n, it, file: rs.file, qname: n.key, kind: it.kind, first: it.first }); }
    const order = (a, b) => (a.file < b.file ? -1 : a.file > b.file ? 1 : a.first - b.first);
    ent.sort(order); const byNodeI = new Map(ent.map((e) => [e.n.i, e]));
    for (const e of ent) { e.deps = new Set(); for (const v of out.get(e.n.i) || []) { const t = byNodeI.get(v); if (t && t !== e) e.deps.add(t); } }
    const placed = new Set(), seq = []; let remaining = ent.slice(); let cyc = 0;
    // Kahn with the file/line order as priority; a cycle is broken by taking the first remaining entry in that order
    const waiting = new Map(ent.map((e) => [e, e.deps.size])); const users = new Map(ent.map((e) => [e, []])); for (const e of ent) for (const d of e.deps) users.get(d).push(e);
    const ready = ent.filter((e) => e.deps.size === 0); const rs = new Set(ready); let ptr = 0; const pos = new Map(ent.map((e, i) => [e, i]));
    const heap = []; const push = (e) => { heap.push(pos.get(e)); heap.sort((a, b) => b - a); }; // small and simple: sorted descending, pop smallest
    for (const e of ready) push(e);
    const done = new Set(); let scan = 0;
    while (seq.length < ent.length) {
      let e = null; while (heap.length) { const c = ent[heap.pop()]; if (!done.has(c)) { e = c; break; } }
      if (!e) { while (done.has(ent[scan])) scan++; e = ent[scan]; cyc++; }
      done.add(e); seq.push(e); for (const u of users.get(e)) { if (done.has(u)) continue; waiting.set(u, waiting.get(u) - 1); if (waiting.get(u) === 0) push(u); }
    }
    w.cycles = cyc; const entIdx = new Map(seq.map((e, i) => [e.n.i, i])); const byKey = new Map(seq.map((e, i) => [e.file + '::' + e.qname, i]));
    for (const n of nodes) { if (n.test || n.conf || n.kind === 'delete' || !DEFK.has(n.defKind) || entIdx.has(n.i)) continue; const rs = resolve(n, false); if (rs && !rs.ambiguous && byKey.has(rs.file + '::' + n.key)) entIdx.set(n.i, byKey.get(rs.file + '::' + n.key)); }
    w.template = seq.map((e, i) => { const text = headerText(null, e.kind, J.lang, w.texts.get(w.end + ':' + e.file), e.it); return { index: i, file: e.file, qname: e.qname, kind: e.kind, text, tokens: Math.ceil(text.length / 4) }; });
    w.entIdx = entIdx; w.out = out;
    const nodeRefs = nodes.filter((n) => !n.test && !n.conf && n.defKind === 'func' && n.kind !== 'delete').length; w.tplNodeFuncs = nodeRefs;
    w.tplUnresolved = nodes.filter((n) => !n.test && !n.conf && n.kind !== 'delete' && DEFK.has(n.defKind) && !w.entIdx.has(n.i)).length;
  }
  // draw
  const sorted = el.slice().sort((a, b) => (a.file < b.file ? -1 : a.file > b.file ? 1 : a.span[0] - b.span[0] || (a.qname < b.qname ? -1 : 1)));
  const rnd = mulberry32(SEED); const sh = sorted.slice(); for (let i = sh.length - 1; i > 0; i--) { const j = Math.floor(rnd() * (i + 1)); [sh[i], sh[j]] = [sh[j], sh[i]]; }
  w.shuffled = sh;
  if (J.m1only) { const m1 = new Set(stratPick(sh, J.m1only)); sh.forEach((p) => { p.sample = m1.has(p) ? 'm1' : null; p.m1 = m1.has(p); }); }
  else { const c4 = stratPick(sh, J.c4); const c4s = new Set(c4); const m1 = new Set(stratPick(c4, J.m1)); let r = 0;
    for (const p of sh) { p.sample = c4s.has(p) ? 'c4' : 'pool'; p.m1 = m1.has(p); if (p.sample === 'pool') p.poolOrder = r++; } }
  // entry index and read set
  for (const p of sh) { if (w.entIdx) { const own = w.entIdx.get(p.node.i); p.entry = own ?? null; const rs = new Set(); for (const v of w.out.get(p.node.i) || []) { const q = w.entIdx.get(v); if (q !== undefined && q !== own) rs.add(q); } p.readSet = [...rs].sort((a, b) => a - b); } else { p.entry = null; p.readSet = null; } }
}
// ---------- write ----------
const fields = (p) => ({ id: p.id, codebase: p.codebase, job: p.job, jobKind: p.jobKind, base: p.base, end: p.end, file: p.file, baseFile: p.baseFile, moved: p.moved, qname: p.qname, kind: p.kind, state: p.state, span: p.span, baseSpan: p.baseSpan, sha256: p.sha256, lines: p.lines, reach: p.reach, entry: p.entry, readSet: p.readSet, sample: p.sample, m1: p.m1, poolOrder: p.poolOrder ?? null });
const all = []; for (const w of work) for (const p of w.shuffled) all.push(fields(p));
fs.writeFileSync(path.join(OUT, 'places.json'), JSON.stringify({ seed: SEED, prng: 'mulberry32', note: 'spans are 1-based inclusive lines at the end commit; sha256 is of the span lines joined with \\n (no CR); reach is in test files of the count record', places: all }, null, 1));
for (const w of work) if (w.template) fs.writeFileSync(path.join(OUT, 'templates', w.J.id + '.json'), JSON.stringify({ job: w.J.id, base: w.base, end: w.end, order: 'entry after the entries it links to; cycles broken by file then line order', entries: w.template }, null, 1));
let md = '# Places and templates (packet 2)\n\nSeed ' + SEED + ' (mulberry32, one fresh generator a job over places sorted by file, line, name). Stratified by kind (func, method) x state (changed, new).\nChanged = the same qualified name is a function or method in the same file at the base commit.\n\n';
const cnt = (a) => { const m = {}; for (const p of a) { const k = `${p.kind}/${p.state}`; m[k] = (m[k] || 0) + 1; } return Object.keys(m).sort().map((k) => `${k} ${m[k]}`).join(', ') || 'none'; };
for (const w of work) {
  const J = w.J, el = w.shuffled, d = w.drop; const droppedTotal = Object.values(d).reduce((a, b) => a + b, 0);
  md += `## ${J.id} (${J.cb}, ${J.kind})\n\n- Eligible places: ${el.length} (${cnt(el)}). Function nodes the count has without test or config: ${el.length + droppedTotal}; dropped ${droppedTotal}: not a code file ${d.notCodeFile}, deleted at the end commit ${d.deletedAtEnd}, parser did not find it ${d.notFoundByParser}, name found in more than one file it moved to ${d.ambiguousMove}, second node of the same function ${d.duplicateNode || 0}, found as something else (nested function) ${d.nestedOrOther}.\n`;
  const samp = (s) => el.filter((p) => p.sample === s);
  if (J.m1only) md += `- Drawn (m1): ${samp('m1').length} (${cnt(samp('m1'))}).\n`;
  else { md += `- Drawn c4: ${samp('c4').length} (${cnt(samp('c4'))}); m1 within it: ${el.filter((p) => p.m1).length} (${cnt(el.filter((p) => p.m1))}); pool: ${samp('pool').length}.\n`;
    const N = w.template.length, tok = w.template.reduce((a, e) => a + e.tokens, 0); const c4 = samp('c4');
    const within = (f) => c4.filter((p) => p.entry != null && p.entry < Math.ceil(N * f) && p.readSet.every((x) => x < Math.ceil(N * f))).length;
    md += `- Template: ${N} entries, ${tok} tokens (chars / 4); ${w.cycles} entries placed to break a cycle; entry nodes the parser could not find: ${w.tplUnresolved}. c4 places whose own entry and read set lie in the first quarter (entries 0..${Math.ceil(N / 4) - 1}): ${within(0.25)}; in the first half (0..${Math.ceil(N / 2) - 1}): ${within(0.5)}; c4 places without a template entry: ${c4.filter((p) => p.entry == null).length}.\n`; }
  md += `- Record kind disagreeing with changed/new (record says new but parser finds the name at the base, or the reverse): ${el.filter((p) => (p.recordKind === 'new') === (p.state === 'changed')).length}.\n\n`; }
fs.writeFileSync(path.join(OUT, 'SUMMARY.md'), md);
console.log(md);
if (process.env.P2_DEBUG) { for (const w of work) { const J = w.J; if (J.id !== 'hono-w5' && J.id !== 'black-w2-4') continue; console.log('DEBUG', J.id, 'noentry:', w.shuffled.filter((p) => p.sample === 'c4' && p.entry == null).map((p) => p.id + ' ' + p.recordKind)); } }
