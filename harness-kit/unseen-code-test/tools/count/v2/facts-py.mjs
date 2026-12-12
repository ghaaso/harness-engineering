// Format F1 for Python (.py, .pyi): the facts of one file at one state, from a real syntax tree.
// Brief: research-tree/build/briefs/KIT-RECOUNT-BUILD.md (harness repository), sections 3, 4, 6 and 10.
//
// The syntax tree is pyright's own parser, loaded from the indexer package already in tools/
// (@sourcegraph/scip-python 0.6.8, dist/pyright-internal.js): the parser the indexer itself used, so every
// name node has exactly the range of the indexer's occurrence. No model, no guess: what cannot be resolved is a
// den {k:"other"} or a note, never a made-up target.
//
// Export: factsOf(file, text, occs, syms) -> F1;  checkInvariants(facts, text, occs, syms) -> counts.
// CLI:    node scripts/v2/facts-py.mjs --check <runDir> --repo <repo> [--n 60]   (the two invariants on kept occ files)
//         node scripts/v2/facts-py.mjs --rate <repo>                               (share of files with no error node)
import { createRequire } from 'node:module';
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { parseFile, ownerAt, fileClass } from '../lib/places.mjs';

const require = createRequire(import.meta.url);
const HERE = path.dirname(fileURLToPath(import.meta.url));
import { PKGS } from '../pkgs.mjs';
const DIST = path.join(PKGS, '@sourcegraph', 'scip-python', 'dist');

// ---------- pyright's parser, out of the indexer's webpack chunks ----------
// The chunks are CommonJS files of the form exports.modules = { id: (module, exports, require) => ... }; node's own
// modules live in the main bundle as `id: e => { e.exports = require("fs") }`. A small loader runs them.
let PY = null;
function loadParser() {
  if (PY) return PY;
  const mods = { ...require(path.join(DIST, 'vendor.js')).modules, ...require(path.join(DIST, 'pyright-internal.js')).modules };
  const main = fs.readFileSync(path.join(DIST, 'scip-python.js'), 'utf8');
  const ext = {};
  for (const m of main.matchAll(/[,{](\d+):e=>\{e\.exports=require\("([\w:/]+)"\)\}/g)) ext[m[1]] = m[2];
  const cache = {};
  function req(id) {
    if (cache[id]) return cache[id].exports;
    if (ext[id]) return require(ext[id]);
    const f = mods[id];
    if (!f) throw new Error('pyright loader: module ' + id + ' not found');
    const m = cache[id] = { exports: {} };
    f.call(m.exports, m, m.exports, req);
    return m.exports;
  }
  req.d = (e, t) => { for (const k in t) if (Object.prototype.hasOwnProperty.call(t, k) && !Object.prototype.hasOwnProperty.call(e, k)) Object.defineProperty(e, k, { enumerable: true, get: t[k] }); };
  req.o = (o, k) => Object.prototype.hasOwnProperty.call(o, k);
  req.r = e => { Object.defineProperty(e, '__esModule', { value: true }); };
  req.n = e => { const g = e && e.__esModule ? () => e.default : () => e; req.d(g, { a: g }); return g; };
  let pid = null, uid = null, wid = null;
  for (const [id, f] of Object.entries(mods)) {
    const s = Function.prototype.toString.call(f);
    if (!pid && s.includes('t.Parser=t.ParseOptions=void 0')) pid = id;
    if (!uid && s.includes('t.printParseNodeType=function')) uid = id;
    if (!wid && s.includes('t.getChildNodes=') && s.includes('t.ParseTreeWalker=')) wid = id;
  }
  if (!pid || !uid || !wid) throw new Error('pyright loader: parser modules not found in ' + DIST);
  const P = req(pid), U = req(uid), W = req(wid);
  const T = {};
  for (let i = 0; i < 200; i++) { let nm; try { nm = U.printParseNodeType(i); } catch { break; } if (typeof nm === 'string' && T[nm] === undefined) T[nm] = i; }
  const NEED = ['Error', 'Argument', 'Assignment', 'AssignmentExpression', 'AugmentedAssignment', 'Call', 'Class', 'Constant', 'Decorator', 'Del',
    'Dictionary', 'Except', 'For', 'FormatString', 'Function', 'FunctionAnnotation', 'Global', 'Import', 'ImportAs', 'ImportFrom', 'ImportFromAs', 'Index',
    'Lambda', 'List', 'ListComprehension', 'ListComprehensionFor', 'MemberAccess', 'Module', 'ModuleName', 'Name', 'Nonlocal', 'Number', 'Parameter',
    'PatternAs', 'PatternCapture', 'PatternClass', 'PatternClassArgument', 'PatternMappingExpandEntry', 'Set', 'StatementList', 'String', 'StringList',
    'Suite', 'Tuple', 'TypeAlias', 'TypeAnnotation', 'TypeParameter', 'Unpack', 'WithItem', 'If', 'Try', 'While', 'With', 'Match', 'Case', 'Slice', 'Ellipsis'];
  for (const k of NEED) if (T[k] === undefined) throw new Error('pyright loader: node type ' + k + ' missing');
  PY = { P, kids: W.getChildNodes, T, typeName: U.printParseNodeType, version: JSON.parse(fs.readFileSync(path.join(DIST, '../package.json'), 'utf8')).version };
  return PY;
}

export function parsePython(text, isStub) {
  const { P } = loadParser();
  const o = new P.ParseOptions();
  o.isStubFile = !!isStub;
  o.reportErrorsForParsedStringContents = false;
  const sink = { n: 0, addError() { this.n++; }, addWarning() {}, addInformation() {}, addUnusedCode() {}, addUnreachableCode() {}, addDeprecated() {}, addDiagnostic() {} };
  const res = new P.Parser().parseSourceFile(text, o, sink);
  return { tree: res.parseTree, diagnostics: sink.n };
}

// ---------- symbols ----------
function symKindOf(sym) { // as lib/scip.mjs symKind
  if (!sym) return null;
  if (sym.startsWith('local ')) return 'local';
  if (sym.endsWith('#')) return 'type';
  if (sym.endsWith(').')) return 'func';
  if (sym.endsWith('.')) return 'term';
  if (sym.endsWith(')')) return 'param';
  if (sym.endsWith(']')) return 'typeparam';
  if (sym.endsWith('/')) return 'module';
  return 'other';
}
function lineStarts(text) { const a = [0]; for (let i = 0; i < text.length; i++) if (text.charCodeAt(i) === 10) a.push(i + 1); return a; }
function occIndex(text, occs, syms, ls) {
  const m = new Map();
  if (!occs) return m;
  ls = ls || lineStarts(text);
  for (const o of occs) { const s = ls[o[0]] + o[1], e = ls[o[2]] + o[3]; m.set(s + ':' + e, syms ? syms[o[4]] : o[4]); }
  return m;
}

// ---------- the facts ----------
const READONLY_DECOR_GET = /(^|\.)(property|cached_property|getter)$/;
const SETTER = /\.(setter|deleter)$/;

export function factsOf(file, text, occs, syms) {
  const { kids, T } = loadParser();
  const parsed = parseFile(file, text, 'py');
  const isStub = /\.pyi$/i.test(file);
  const { tree } = parsePython(text, isStub);
  const out = { v: 1, file, lang: 'py', parseErrors: 0, defs: {}, uses: [], locals: {}, imports: [],
    notes: { parser: 'pyright (scip-python ' + PY.version + ')', defsUnmatched: [], unnamedStores: [], namesOutside: 0 } };
  if (!parsed || parsed.error) { out.error = parsed ? parsed.error : 'no parse'; return out; }
  const symAt = occIndex(text, occs, syms, parsed.ls);
  const symOf = n => symAt.get(n.start + ':' + (n.start + n.length)) ?? null;
  const textOf = n => text.slice(n.start, n.start + n.length);
  const is = (n, t) => n && n.nodeType === T[t];

  // all nodes: error count, functions and classes by name offset, statements by start
  const fnByNameOff = new Map(), stmtByStart = new Map(), defNodes = [];
  (function scan(n) {
    if (!n) return;
    if (n.nodeType === T.Error) out.parseErrors++;
    if ((is(n, 'Function') || is(n, 'Class')) && n.name) { fnByNameOff.set(n.name.start, n); defNodes.push(n); }
    if (is(n, 'StatementList')) for (const s of n.statements || []) if (s && !stmtByStart.has(s.start)) stmtByStart.set(s.start, s);
    for (const c of kids(n)) scan(c);
  })(tree);

  // ---- the definitions of lib/places.mjs and their syntax nodes
  const nodeOfKey = new Map(); // key -> Function | Class node
  const defByKey = parsed.byKey;
  const ownerClassOf = d => { let p = d.parent; while (p && p.kind !== 'class') p = p.parent; return p || null; };
  for (const d of parsed.defs) {
    if (d.kind !== 'func' && d.kind !== 'class') continue;
    let n = fnByNameOff.get(d.nameOff);
    if (!n || n.name.value !== d.name) {
      n = null;
      for (const c of defNodes) if (c.name.value === d.name && c.name.start >= d.s && c.name.start < d.e && (!n || c.start < n.start)) n = c;
    }
    if (n && ((d.kind === 'func') !== is(n, 'Function'))) n = null;
    if (n) nodeOfKey.set(d.key, n); else out.notes.defsUnmatched.push(d.key);
  }
  const keyOfNode = new Map([...nodeOfKey].map(([k, n]) => [n, k]));
  const decoText = n => (n.decorators || []).map(dc => textOf(dc.expression || dc).trim());
  const isMethodNode = (n) => { // a Function directly in a class body (through compound statements only)
    let p = n.parent;
    while (p) { if (is(p, 'Class')) return p; if (is(p, 'Function') || is(p, 'Lambda') || is(p, 'Module')) return null; p = p.parent; }
    return null;
  };
  const selfParamOf = (fn) => { // the receiver parameter of a method, or null
    if (!is(fn, 'Function') || !isMethodNode(fn)) return null;
    if (decoText(fn).some(t => /(^|\.)staticmethod$/.test(t))) return null;
    const p0 = (fn.parameters || [])[0];
    return p0 && p0.category === 0 && p0.name ? p0 : null;
  };
  const exportedOf = d => {
    for (let x = d; x && x.kind !== 'module'; x = x.parent) { const nm = String(x.name || ''); if (nm.startsWith('_') && !/^__\w+__$/.test(nm)) return false; }
    return true;
  };
  const partRange = (d, part) => { const p = d.parts.find(q => q.part === part); return p ? [p.s, p.e] : [null, null]; };
  const paramsMemo = new Map();
  function paramsOf(fn) {
    if (paramsMemo.has(fn)) return paramsMemo.get(fn);
    const r = paramsOf0(fn); paramsMemo.set(fn, r); return r;
  }
  function paramsOf0(fn) {
    const self = selfParamOf(fn);
    const params = [], kwOnly = [];
    let star = false, minArgs = 0, maxArgs = 0, varargs = false;
    const allTyped = !!fn.functionAnnotationComment;
    for (const p of fn.parameters || []) {
      if (p === self) continue;
      if (p.category === 1) { star = true; if (p.name) { varargs = true; params.push({ name: p.name.value, typed: allTyped || !!(p.typeAnnotation || p.typeAnnotationComment), hasDefault: false, rest: 'args' }); } continue; }
      if (p.category === 2) { if (p.name) params.push({ name: p.name.value, typed: allTyped || !!(p.typeAnnotation || p.typeAnnotationComment), hasDefault: false, rest: 'kwargs' }); continue; }
      if (!p.name) continue; // the "/" marker
      const q = { name: p.name.value, typed: allTyped || !!(p.typeAnnotation || p.typeAnnotationComment), hasDefault: !!p.defaultValue, rest: false };
      params.push(q);
      if (star) kwOnly.push(q.name);
      else { maxArgs++; if (!q.hasDefault) minArgs = maxArgs; }
    }
    return { params, kwOnly, minArgs, maxArgs: varargs ? null : maxArgs, self };
  }
  function classFields(cls) {
    const fields = new Map();
    const add = (name, typed, n) => { const f = fields.get(name); if (f) f.typed = f.typed || typed; else fields.set(name, { name, typed, s: n.start, e: n.start + n.length }); };
    const targets = (t, typed, stmt) => {
      if (!t) return;
      if (is(t, 'Name')) add(t.value, typed, stmt);
      else if (is(t, 'TypeAnnotation')) targets(t.valueExpression, true, stmt);
      else if (is(t, 'Tuple') || is(t, 'List')) for (const x of t.expressions || t.entries || []) targets(x, typed, stmt);
      else if (is(t, 'Unpack')) targets(t.expression, typed, stmt);
    };
    (function body(n) { // class-level statements, through compound statements, not into functions or classes
      if (!n) return;
      if (is(n, 'Function') || is(n, 'Class') || is(n, 'Lambda')) return;
      if (is(n, 'Assignment')) { targets(n.leftExpression, !!n.typeAnnotationComment, n); let r = n.rightExpression; while (is(r, 'Assignment')) { targets(r.leftExpression, false, r); r = r.rightExpression; } return; }
      if (is(n, 'TypeAnnotation')) { targets(n.valueExpression, true, n); return; }
      if (is(n, 'AugmentedAssignment')) { targets(n.leftExpression, false, n); return; }
      for (const c of kids(n)) body(c);
    })(cls.suite);
    // self.<name> = ... in the methods of this class
    const meths = [];
    (function find(n) { if (!n) return; if (is(n, 'Function')) { if (isMethodNode(n) === cls) meths.push(n); return; } if (is(n, 'Class')) return; for (const c of kids(n)) find(c); })(cls.suite);
    for (const m of meths) {
      const sp = selfParamOf(m); if (!sp) continue;
      const sn = sp.name.value;
      const tgt = (t, typed, stmt) => {
        if (!t) return;
        if (is(t, 'MemberAccess') && is(t.leftExpression, 'Name') && t.leftExpression.value === sn) add(t.memberName.value, typed, t);
        else if (is(t, 'TypeAnnotation')) tgt(t.valueExpression, true, stmt);
        else if (is(t, 'Tuple') || is(t, 'List')) for (const x of t.expressions || t.entries || []) tgt(x, typed, stmt);
        else if (is(t, 'Unpack')) tgt(t.expression, typed, stmt);
      };
      (function walk(n) {
        if (!n) return;
        if (is(n, 'Assignment')) { tgt(n.leftExpression, !!n.typeAnnotationComment, n); let r = n.rightExpression; while (is(r, 'Assignment')) { tgt(r.leftExpression, false, r); r = r.rightExpression; } }
        else if (is(n, 'TypeAnnotation')) tgt(n.valueExpression, true, n);
        else if (is(n, 'AugmentedAssignment')) tgt(n.leftExpression, false, n);
        for (const c of kids(n)) walk(c);
      })(m.suite);
    }
    return [...fields.values()];
  }

  for (const d of parsed.defs) {
    const oc = ownerClassOf(d);
    const [faceS, faceE] = partRange(d, 'face'), [bodyS, bodyE] = partRange(d, 'body');
    const f = { kind: d.kind, name: d.name, owner: oc ? oc.key : null, s: d.s, e: d.e, faceS, faceE, bodyS, bodyE,
      params: [], minArgs: null, maxArgs: null, kwOnly: [], returnDeclared: false, decorators: [], bases: [], fields: [], accessor: null, exported: exportedOf(d) };
    const n = nodeOfKey.get(d.key);
    if (n && is(n, 'Function')) {
      const pa = paramsOf(n);
      f.params = pa.params; f.kwOnly = pa.kwOnly; f.minArgs = pa.minArgs; f.maxArgs = pa.maxArgs;
      f.returnDeclared = !!(n.returnTypeAnnotation || (n.functionAnnotationComment && n.functionAnnotationComment.returnTypeAnnotation));
      f.decorators = decoText(n);
      f.accessor = f.decorators.some(t => SETTER.test(t)) ? 'set' : f.decorators.some(t => READONLY_DECOR_GET.test(t)) ? 'get' : null;
      f.isAsync = !!n.isAsync;
    } else if (n && is(n, 'Class')) {
      f.decorators = decoText(n);
      f.bases = (n.arguments || []).filter(a => !a.name).map(a => {
        let x = a.valueExpression; if (is(x, 'Index')) x = x.baseExpression;
        const last = is(x, 'MemberAccess') ? x.memberName : is(x, 'Name') ? x : null;
        return { name: textOf(a.valueExpression), sym: last ? symOf(last) : null };
      });
      f.fields = classFields(n);
    } else if (d.kind === 'var' || d.kind === 'list') {
      const st = stmtByStart.get(d.s);
      if (st && (is(st, 'Assignment') || is(st, 'TypeAnnotation'))) {
        const lhs = is(st, 'Assignment') ? st.leftExpression : st;
        const typed = is(lhs, 'TypeAnnotation') || !!(st.typeAnnotationComment);
        f.fields = [{ name: d.name, typed, s: st.start, e: st.start + st.length }];
      }
    }
    out.defs[d.key] = f;
  }

  // ---- scopes (Python's rules): function, lambda, comprehension, class, module
  const isFnScope = n => is(n, 'Function') || is(n, 'Lambda') || is(n, 'ListComprehension');
  function scopeOf(n) {
    let c = n, p = n.parent, viaParamName = false;
    while (p) {
      if (is(p, 'Parameter')) viaParamName = (c === p.name);
      else if (is(p, 'Function')) { if (c === p.suite || c === p.typeParameters || (is(c, 'Parameter') && viaParamName)) return p; }
      else if (is(p, 'Lambda')) { if (c === p.expression || (is(c, 'Parameter') && viaParamName)) return p; }
      else if (is(p, 'ListComprehension')) return p;
      else if (is(p, 'Class')) { if (c === p.suite || c === p.typeParameters) return p; }
      else if (is(p, 'Module')) return p;
      c = p; p = p.parent;
    }
    return tree;
  }
  const scopes = new Map(); // scope node -> { bound:Set, params:[names], glob:Set, nonloc:Set }
  const sc = s => { let x = scopes.get(s); if (!x) { x = { bound: new Set(), params: [], glob: new Set(), nonloc: new Set(), assigned: new Set() }; scopes.set(s, x); } return x; };
  const parentScope = (s, fromFn) => { let p = scopeOf(s); while (fromFn && is(p, 'Class')) p = scopeOf(p); return p; };

  // ---- pass 1: every name node, with its role
  const pend = []; // uses with node references, resolved in pass 2
  const bindLocal = []; // {node, den | valNode}
  const importNames = new Set(); // names bound by an import at module level
  const visited = new Set();
  const fresh = { k: 'fresh' }, other = { k: 'other' };
  const moduleDefKind = new Map();
  for (const d of parsed.defs) if (d.parent && d.parent.kind === 'module') moduleDefKind.set(d.name, d.kind);

  function emit(nm, role, o = {}) {
    visited.add(nm);
    const off = nm.start, end = nm.start + nm.length;
    const seg = ownerAt(parsed, off);
    if (!seg || !seg.def) { out.notes.namesOutside++; return null; }
    const u = { _fb: !!o.fb, off, end, name: nm.value, sym: symOf(nm), key: seg.def.key, part: seg.part, role, via: o.via || 'bare', recv: null,
      _node: nm, _recv: o.recv || null, _call: o.call || null, store: o.store };
    pend.push(u);
    return u;
  }
  function bind(nm, kind) { // a binding of a name in its scope; kind: 'bind' | 'param'
    let s = scopeOf(nm);
    if (kind === 'walrus') { while (is(s, 'ListComprehension')) s = scopeOf(s); }
    const x = sc(s);
    x.bound.add(nm.value);
    if (kind !== 'param') x.assigned.add(nm.value);
    return s;
  }
  const looksType = nm => { const k = symKindOf(symOf(nm)); if (k) return k === 'type'; return moduleDefKind.get(nm.value) === 'class'; };
  const byFallback = nm => !symOf(nm) && moduleDefKind.has(nm.value);
  const looksFunc = nm => { const k = symKindOf(symOf(nm)); if (k) return k === 'func' || k === 'type'; const mk = moduleDefKind.get(nm.value); return mk === 'func' || mk === 'class'; };
  function loadRole(nm, mode, member) {
    if (mode === 'type') return 'type';
    if (mode === 'decor') return 'decor';
    if (mode === 'base') return 'base';
    if (member) { const k = symKindOf(symOf(nm)); return k === 'func' || k === 'type' ? 'ref' : 'read'; } // a type member: checked by its receiver in pass 2
    return looksFunc(nm) ? 'ref' : 'read';
  }
  function callInfo(call) {
    const info = { argc: 0, kw: [], spread: false, argNodes: [] };
    for (const a of call.arguments || []) {
      if (a.argumentCategory === 1 || a.argumentCategory === 2) { info.spread = true; continue; }
      if (a.name) { info.kw.push(a.name.value); continue; }
      info.argc++; info.argNodes.push(a.valueExpression);
    }
    return info;
  }
  const subMode = m => (m === 'type' ? 'type' : 'load');
  function rest(n, mode) { for (const c of kids(n)) if (!visited.has(c)) expr(c, mode); }

  function expr(n, mode) {
    if (!n || visited.has(n)) return;
    visited.add(n);
    const t = n.nodeType;
    if (t === T.Name) { visited.delete(n); emit(n, loadRole(n, mode, false), { fb: mode === 'load' && byFallback(n) }); return; }
    if (t === T.MemberAccess) {
      expr(n.leftExpression, mode === 'decor' || mode === 'base' || mode === 'type' ? mode : 'load');
      emit(n.memberName, loadRole(n.memberName, mode, true), { via: 'member', recv: n.leftExpression });
      return;
    }
    if (t === T.Call && mode !== 'type') {
      const cal = n.leftExpression, info = callInfo(n);
      if (is(cal, 'Name')) { visited.add(cal); emit(cal, mode === 'decor' ? 'decor' : mode === 'base' ? 'base' : (looksType(cal) && cal.value !== 'super') ? 'new' : 'call', { call: info, fb: byFallback(cal) }); }
      else if (is(cal, 'MemberAccess')) {
        visited.add(cal);
        expr(cal.leftExpression, mode === 'decor' || mode === 'base' ? mode : 'load');
        const k = symKindOf(symOf(cal.memberName));
        emit(cal.memberName, mode === 'decor' ? 'decor' : mode === 'base' ? 'base' : k === 'type' ? 'new' : 'call', { via: 'member', recv: cal.leftExpression, call: info });
      } else expr(cal, 'load');
      for (const a of n.arguments || []) { visited.add(a); if (a.name) emit(a.name, 'other'); expr(a.valueExpression, 'load'); }
      return;
    }
    if (t === T.Index) {
      expr(n.baseExpression, mode);
      for (const a of n.items || []) { visited.add(a); if (a.name) emit(a.name, 'other'); expr(a.valueExpression, mode === 'base' ? 'type' : subMode(mode)); }
      rest(n, subMode(mode));
      return;
    }
    if (t === T.StringList) { if (n.typeAnnotation) expr(n.typeAnnotation, 'type'); rest(n, subMode(mode)); return; }
    if (t === T.AssignmentExpression) { visited.add(n.name); bind(n.name, 'walrus'); const u = emit(n.name, 'write', { store: 'assign' }); bindLocal.push({ nm: n.name, use: u, valNode: n.rightExpression }); expr(n.rightExpression, 'load'); return; }
    if (t === T.Lambda) { funcLike(n); return; }
    if (t === T.ListComprehension) {
      for (const f of n.forIfNodes || []) {
        visited.add(f);
        if (is(f, 'ListComprehensionFor')) { expr(f.iterableExpression, 'load'); target(f.targetExpression, 'loopvar', null); }
        else rest(f, 'load');
      }
      expr(n.expression, 'load');
      rest(n, 'load');
      return;
    }
    if (t === T.Function || t === T.Class) { visited.delete(n); stmt(n); return; }
    rest(n, mode === 'type' ? 'type' : 'load');
  }

  function markMut(b, store) { // the contents of what b denotes are written
    if (!b) return;
    if (is(b, 'Name')) { visited.add(b); emit(b, 'mut', { store }); return; }
    if (is(b, 'MemberAccess')) { visited.add(b); expr(b.leftExpression, 'load'); emit(b.memberName, 'mut', { via: 'member', recv: b.leftExpression, store }); return; }
    if (is(b, 'Index')) { visited.add(b); markMut(b.baseExpression, store); for (const a of b.items || []) { visited.add(a); if (a.name) emit(a.name, 'other'); expr(a.valueExpression, 'load'); } return; }
    const seg = ownerAt(parsed, b.start);
    out.notes.unnamedStores.push({ off: b.start, end: b.start + b.length, key: seg && seg.def ? seg.def.key : null, store, on: PY.typeName(b.nodeType) });
    expr(b, 'load');
  }
  // store: assign | aug | destructure | del | loopvar | with ; valNode: the expression assigned (for locals), or null
  function target(n, store, valNode) {
    if (!n || visited.has(n)) return;
    if (is(n, 'Name')) {
      visited.add(n);
      const u = emit(n, store === 'aug' ? 'rw' : 'write', { store });
      bind(n, 'bind');
      if (store !== 'aug' && store !== 'del') bindLocal.push({ nm: n, use: u, valNode, den: valNode ? null : other });
      return;
    }
    visited.add(n);
    if (is(n, 'MemberAccess')) { expr(n.leftExpression, 'load'); emit(n.memberName, store === 'aug' ? 'rw' : 'write', { via: 'member', recv: n.leftExpression, store }); return; }
    if (is(n, 'Index')) {
      markMut(n.baseExpression, store === 'aug' ? 'aug' : store === 'del' ? 'del' : 'subscript');
      for (const a of n.items || []) { if (visited.has(a)) continue; visited.add(a); if (a.name) emit(a.name, 'other'); expr(a.valueExpression, 'load'); }
      return;
    }
    if (is(n, 'Tuple') || is(n, 'List')) {
      const items = n.expressions || n.entries || [];
      const vals = valNode && (is(valNode, 'Tuple') || is(valNode, 'List')) && (valNode.expressions || valNode.entries || []).length === items.length && !items.some(x => is(x, 'Unpack')) ? (valNode.expressions || valNode.entries) : null;
      items.forEach((x, i) => target(x, store === 'assign' ? 'destructure' : store, vals ? vals[i] : null));
      return;
    }
    if (is(n, 'Unpack')) { target(n.expression, store === 'assign' ? 'destructure' : store, null); return; }
    if (is(n, 'TypeAnnotation')) { target(n.valueExpression, store, valNode); expr(n.typeAnnotation, 'type'); return; }
    visited.delete(n);
    expr(n, 'load'); // an error node or an expression that is no target: its names are read
  }
  function params(fnNode) {
    const x = sc(fnNode);
    for (const p of fnNode.parameters || []) {
      visited.add(p);
      if (p.name) { visited.add(p.name); bind(p.name, 'param'); x.params.push(p.name.value); emit(p.name, 'param'); }
      if (p.typeAnnotation) expr(p.typeAnnotation, 'type');
      if (p.typeAnnotationComment) expr(p.typeAnnotationComment, 'type');
      if (p.defaultValue) expr(p.defaultValue, 'load');
      rest(p, 'load');
    }
  }
  function typeParams(tp) {
    if (!tp) return;
    visited.add(tp);
    for (const q of tp.parameters || []) {
      visited.add(q);
      if (q.name) { visited.add(q.name); bind(q.name, 'param'); emit(q.name, 'param'); }
      if (q.boundExpression) expr(q.boundExpression, 'type');
      if (q.defaultExpression) expr(q.defaultExpression, 'type');
      rest(q, 'type');
    }
  }
  function funcLike(n) { // Function or Lambda
    visited.add(n);
    if (is(n, 'Function')) {
      for (const dc of n.decorators || []) { visited.add(dc); expr(dc.expression, 'decor'); rest(dc, 'load'); }
      visited.add(n.name); bind(n.name, 'bind');
      const u = emit(n.name, 'def');
      bindLocal.push({ nm: n.name, use: u, den: fresh });
      typeParams(n.typeParameters);
      params(n);
      if (n.returnTypeAnnotation) expr(n.returnTypeAnnotation, 'type');
      if (n.functionAnnotationComment) expr(n.functionAnnotationComment, 'type');
      if (n.suite) { visited.add(n.suite); for (const s of n.suite.statements || []) stmt(s); rest(n.suite, 'load'); }
    } else {
      params(n);
      expr(n.expression, 'load');
    }
    rest(n, 'load');
  }
  function pattern(p) {
    if (!p || visited.has(p)) return;
    visited.add(p);
    if (is(p, 'PatternCapture')) { if (p.target) { visited.add(p.target); bind(p.target, 'bind'); const u = emit(p.target, 'write', { store: 'destructure' }); bindLocal.push({ nm: p.target, use: u, den: other }); } return; }
    if (is(p, 'PatternAs')) { for (const o of p.orPatterns || []) pattern(o); if (p.target) { visited.add(p.target); bind(p.target, 'bind'); const u = emit(p.target, 'write', { store: 'destructure' }); bindLocal.push({ nm: p.target, use: u, den: other }); } return; }
    if (is(p, 'PatternMappingExpandEntry')) { if (p.target) { visited.add(p.target); bind(p.target, 'bind'); const u = emit(p.target, 'write', { store: 'destructure' }); bindLocal.push({ nm: p.target, use: u, den: other }); } return; }
    if (is(p, 'PatternClass')) { expr(p.className, 'type'); for (const a of p.arguments || []) pattern(a); return; }
    if (is(p, 'PatternClassArgument')) { if (p.name) { visited.add(p.name); emit(p.name, 'read', { via: 'member', recv: null }); } pattern(p.pattern); return; }
    for (const c of kids(p)) { if (visited.has(c)) continue; if (/^Pattern/.test(PY.typeName(c.nodeType))) pattern(c); else expr(c, 'load'); }
  }

  function stmt(n) {
    if (!n || visited.has(n)) return;
    const t = n.nodeType;
    if (t === T.Function) { funcLike(n); return; }
    if (t === T.Class) {
      visited.add(n);
      for (const dc of n.decorators || []) { visited.add(dc); expr(dc.expression, 'decor'); rest(dc, 'load'); }
      visited.add(n.name); bind(n.name, 'bind');
      const u = emit(n.name, 'def'); bindLocal.push({ nm: n.name, use: u, den: fresh });
      typeParams(n.typeParameters);
      for (const a of n.arguments || []) { visited.add(a); if (a.name) emit(a.name, 'other'); expr(a.valueExpression, 'base'); }
      if (n.suite) { visited.add(n.suite); for (const s of n.suite.statements || []) stmt(s); rest(n.suite, 'load'); }
      rest(n, 'load');
      return;
    }
    visited.add(n);
    if (t === T.StatementList || t === T.Suite || t === T.Module) { for (const s of n.statements || []) stmt(s); rest(n, 'load'); return; }
    if (t === T.Assignment) {
      let a = n, lefts = [];
      while (is(a, 'Assignment')) { visited.add(a); lefts.push(a); a = a.rightExpression; }
      const val = a;
      expr(val, 'load');
      for (const l of lefts) {
        target(l.leftExpression, 'assign', val);
        if (l.typeAnnotationComment) expr(l.typeAnnotationComment, 'type');
        if (l.chainedTypeAnnotationComment) expr(l.chainedTypeAnnotationComment, 'type');
        rest(l, 'load');
      }
      return;
    }
    if (t === T.TypeAnnotation) { // a declaration without a value: x: int
      const v = n.valueExpression;
      if (is(v, 'Name')) { visited.add(v); bind(v, 'bind'); emit(v, 'def'); }
      else target(v, 'assign', null);
      expr(n.typeAnnotation, 'type');
      return;
    }
    if (t === T.AugmentedAssignment) { expr(n.rightExpression, 'load'); target(n.leftExpression, 'aug', null); rest(n, 'load'); return; }
    if (t === T.Del) { for (const x of n.expressions || []) target(x, 'del', null); rest(n, 'load'); return; }
    if (t === T.For) { expr(n.iterableExpression, 'load'); target(n.targetExpression, 'loopvar', null); for (const s of [n.forSuite, n.elseSuite]) if (s) stmt(s); if (n.typeComment) expr(n.typeComment, 'type'); rest(n, 'load'); return; }
    if (t === T.With) { for (const w of n.withItems || []) { visited.add(w); expr(w.expression, 'load'); if (w.target) target(w.target, 'with', null); rest(w, 'load'); } if (n.suite) stmt(n.suite); if (n.typeComment) expr(n.typeComment, 'type'); rest(n, 'load'); return; }
    if (t === T.Try) {
      for (const s of [n.trySuite]) if (s) stmt(s);
      for (const ex of n.exceptClauses || []) { visited.add(ex); if (ex.typeExpression) expr(ex.typeExpression, 'load'); if (ex.name) { visited.add(ex.name); bind(ex.name, 'bind'); const u = emit(ex.name, 'write', { store: 'assign' }); bindLocal.push({ nm: ex.name, use: u, den: other }); } if (ex.exceptSuite) stmt(ex.exceptSuite); rest(ex, 'load'); }
      for (const s of [n.elseSuite, n.finallySuite]) if (s) stmt(s);
      rest(n, 'load');
      return;
    }
    if (t === T.If || t === T.While) { if (n.testExpression) expr(n.testExpression, 'load'); for (const s of [n.ifSuite, n.whileSuite, n.elseSuite]) if (s) stmt(s); rest(n, 'load'); return; }
    if (t === T.Match) { expr(n.subjectExpression, 'load'); for (const c of n.cases || []) { visited.add(c); pattern(c.pattern); if (c.guardExpression) expr(c.guardExpression, 'load'); if (c.suite) stmt(c.suite); rest(c, 'load'); } rest(n, 'load'); return; }
    if (t === T.Global || t === T.Nonlocal) { for (const nm of n.nameList || []) { visited.add(nm); const s = scopeOf(nm); (t === T.Global ? sc(s).glob : sc(s).nonloc).add(nm.value); emit(nm, 'other'); } return; }
    if (t === T.Import) {
      for (const ia of n.list || []) {
        visited.add(ia);
        const parts = (ia.module && ia.module.nameParts) || [];
        if (ia.module) visited.add(ia.module);
        parts.forEach((p, i) => { visited.add(p); emit(p, (!ia.alias && i === 0) ? 'def' : 'other'); });
        { const b0 = ia.alias || parts[0]; if (b0 && is(scopeOf(b0), 'Module')) importNames.add(b0.value); }
        if (!ia.alias && parts[0]) { bind(parts[0], 'bind'); bindLocal.push({ nm: parts[0], den: null, imported: true }); }
        if (ia.alias) { visited.add(ia.alias); bind(ia.alias, 'bind'); emit(ia.alias, 'def'); bindLocal.push({ nm: ia.alias, den: null, imported: true }); }
      }
      rest(n, 'load');
      return;
    }
    if (t === T.ImportFrom) {
      if (n.module) { visited.add(n.module); for (const p of n.module.nameParts || []) { visited.add(p); emit(p, 'other'); } }
      for (const fa of n.imports || []) {
        visited.add(fa);
        const bound = fa.alias || fa.name;
        if (fa.name) { visited.add(fa.name); emit(fa.name, fa.alias ? 'other' : 'def'); }
        if (fa.alias) { visited.add(fa.alias); emit(fa.alias, 'def'); }
        if (bound && is(scopeOf(bound), 'Module')) importNames.add(bound.value);
        if (bound) { bind(bound, 'bind'); bindLocal.push({ nm: bound, den: null, imported: true }); }
      }
      rest(n, 'load');
      return;
    }
    if (t === T.TypeAlias) { visited.add(n.name); bind(n.name, 'bind'); const u = emit(n.name, 'def'); bindLocal.push({ nm: n.name, use: u, den: fresh }); typeParams(n.typeParameters); expr(n.expression, 'type'); rest(n, 'type'); return; }
    visited.delete(n);
    expr(n, 'load'); // expression statements, return, raise, assert, yield, error nodes and the rest
  }
  stmt(tree);
  // generic catch-all: any name node no handler reached is still a use (read), so invariant (b) cannot fail silently
  const missed = [];
  (function sweep(n) { if (!n) return; if (is(n, 'Name') && !visited.has(n)) missed.push(n); for (const c of kids(n)) sweep(c); })(tree);
  for (const nm of missed) { const u = emit(nm, 'other'); if (u) u._sweep = PY.typeName(nm.parent ? nm.parent.nodeType : -1); }

  // ---- pass 2: dens and locals
  function lookup(nm) { // -> the scope node that binds the name at this use, or null for a global/builtin
    const name = nm.value;
    let s = scopeOf(nm), first = true;
    while (s) {
      const x = scopes.get(s);
      if (x && x.glob.has(name)) return null;
      const skip = !first && is(s, 'Class');
      if (x && !skip && x.bound.has(name) && !x.nonloc.has(name)) return is(s, 'Module') ? null : s;
      if (is(s, 'Module')) return null;
      first = false;
      s = parentScope(s, false);
    }
    return null;
  }
  const defOfUse = u => defByKey.get(u.key);
  function within(node, d) { return d && node.start >= d.s && node.start < d.e; }
  function denName(nm, ownerKey) {
    const s = lookup(nm);
    const sym = symOf(nm);
    if (!s || is(s, 'Class')) { const k = symKindOf(sym); return sym && k !== 'local' ? { k: 'sym', sym } : other; }
    const d = defByKey.get(ownerKey), own = nodeOfKey.get(ownerKey);
    if (s === own) {
      const x = scopes.get(s);
      const i = x.params.indexOf(nm.value);
      if (i >= 0 && !x.assigned.has(nm.value)) {
        const sp = selfParamOf(own);
        if (sp && sp.name.value === nm.value) return { k: 'this' };
        const ps = paramsOf(own).params.map(p => p.name);
        const j = ps.indexOf(nm.value);
        return j >= 0 ? { k: 'param', i: j } : other;
      }
      return { k: 'local', name: nm.value };
    }
    if (within(s, d)) return { k: 'local', name: nm.value };
    return other;
  }
  function den(n, ownerKey, depth = 0) {
    if (!n) return other;
    if (is(n, 'Name')) return denName(n, ownerKey);
    if (is(n, 'MemberAccess')) return { k: 'member', name: n.memberName.value, sym: symOf(n.memberName), of: depth < 3 ? den(n.leftExpression, ownerKey, depth + 1) : other };
    if (is(n, 'Call')) {
      const c = n.leftExpression;
      if (is(c, 'Name') && c.value === 'super') return { k: 'this', super: true };
      if (is(c, 'Name') && looksType(c)) return fresh;
      if (is(c, 'MemberAccess') && symKindOf(symOf(c.memberName)) === 'type') return fresh;
      return { k: 'call' };
    }
    if (is(n, 'AssignmentExpression')) return den(n.rightExpression, ownerKey, depth);
    if (is(n, 'Number') || is(n, 'StringList') || is(n, 'String') || is(n, 'FormatString') || is(n, 'Constant') || is(n, 'Ellipsis') || is(n, 'List') || is(n, 'Tuple') ||
      is(n, 'Set') || is(n, 'Dictionary') || is(n, 'ListComprehension') || is(n, 'Lambda')) return fresh;
    return other;
  }
  // the parameters of the definition's own function that are also assigned: a local holding the parameter and the values
  // a receiver that is a module: a name bound by a module-level import (the indexer gives modules no symbol), or a
  // symbol of kind module or type
  function viaModuleOrClass(u) {
    const r = u.recv, rk = r && (r.k === 'sym' || r.k === 'member') ? symKindOf(r.sym) : null;
    if (rk === 'module' || rk === 'type') return true;
    let x = u._recv; while (is(x, 'MemberAccess')) x = x.leftExpression;
    return !!(is(x, 'Name') && importNames.has(x.value) && !lookup(x));
  }
  for (const u of pend) {
    if (u._fb && lookup(u._node)) u.role = u.role === 'new' ? 'call' : 'read'; // a local shadows the module-level name
    if (u.via === 'member') u.recv = u._recv ? den(u._recv, u.key) : other;
    // a member whose symbol is a type is a class used as a value only when reached through a module or a class;
    // on any other receiver it is an attribute the indexer typed by its declared class (leaf.type -> builtins/type#)
    if (u.via === 'member' && u.role === 'ref' && symKindOf(u.sym) === 'type') { const r = u.recv; if (!viaModuleOrClass(u)) u.role = 'read'; }
    if (u.via === 'member' && u.role === 'new' && symKindOf(u.sym) === 'type') { const r = u.recv; if (!viaModuleOrClass(u)) u.role = 'call'; }
    if (u._call) { u.argc = u._call.argc; u.kw = u._call.kw; u.spread = u._call.spread; u.args = u._call.argNodes.map(a => den(a, u.key)); }
  }
  const addLocal = (key, name, dn) => { const L = out.locals[key] || (out.locals[key] = {}); (L[name] || (L[name] = [])).push(dn); };
  for (const b of bindLocal) {
    const nm = b.nm;
    const seg = ownerAt(parsed, nm.start);
    if (!seg || !seg.def) continue;
    const key = seg.def.key, d = defByKey.get(key);
    const s = scopeOf(nm);
    const ss = is(s, 'ListComprehension') && b.valNode && is(nm.parent, 'AssignmentExpression') ? (() => { let q = s; while (is(q, 'ListComprehension')) q = scopeOf(q); return q; })() : s;
    if (!isFnScope(ss) || (!within(ss, d) && ss !== nodeOfKey.get(key))) continue;
    const x = scopes.get(ss);
    if (x && (x.glob.has(nm.value) || x.nonloc.has(nm.value))) continue;
    let dn = b.den;
    if (b.imported) { const sym = symOf(nm); dn = sym && symKindOf(sym) !== 'local' ? { k: 'sym', sym } : other; }
    if (!dn) dn = den(b.valNode, key);
    addLocal(key, nm.value, dn);
  }
  // parameters of nested functions and lambdas: other; own parameters that are reassigned: the parameter itself too
  for (const [s, x] of scopes) {
    if (!is(s, 'Function') && !is(s, 'Lambda')) continue;
    const seg = ownerAt(parsed, s.start);
    const key = keyOfNode.get(s) || (seg && seg.def ? seg.def.key : null);
    if (!key) continue;
    if (keyOfNode.get(s) === key) {
      const sp = selfParamOf(s), ps = paramsOf(s).params.map(p => p.name);
      for (const p of x.params) if (x.assigned.has(p)) addLocal(key, p, sp && sp.name.value === p ? { k: 'this' } : ps.indexOf(p) >= 0 ? { k: 'param', i: ps.indexOf(p) } : other);
    } else {
      // a nested function: its parameters are locals of the enclosing definition, denoting other
      const k2 = (() => { const sg = ownerAt(parsed, (s.name || s).start); return sg && sg.def ? sg.def.key : key; })();
      for (const p of x.params) addLocal(k2, p, other);
    }
  }
  for (const u of pend) { delete u._node; delete u._recv; delete u._call; delete u._fb; if (u.store === undefined) delete u.store; if (u.via === 'bare') u.recv = null; }
  out.uses = pend.sort((a, b) => a.off - b.off);

  // ---- imports: one entry per name an import statement binds, with the definition that holds the statement
  // ("<module>" for one at module level; a class-level import is held by the class)
  const holder = n => {
    const seg = ownerAt(parsed, n.start);
    if (seg && seg.def) return seg.def.key;
    for (let p = n.parent; p; p = p.parent) if (keyOfNode.has(p)) return keyOfNode.get(p);
    return '<module>';
  };
  const modName = m => (m ? '.'.repeat(m.leadingDots || 0) + (m.nameParts || []).map(x => x.value).join('.') : '');
  (function imp(n) {
    if (!n) return;
    if (is(n, 'Import')) {
      for (const ia of n.list || []) {
        const parts = (ia.module && ia.module.nameParts) || [];
        if (ia.alias) out.imports.push({ local: ia.alias.value, imported: '*', from: modName(ia.module), off: ia.alias.start, key: holder(n) });
        else if (parts[0]) out.imports.push({ local: parts[0].value, imported: '*', from: parts[0].value, off: parts[0].start, key: holder(n) });
      }
      return;
    }
    if (is(n, 'ImportFrom')) {
      const from = modName(n.module);
      if (n.isWildcardImport) out.imports.push({ local: '*', imported: '*', from, off: n.start, key: holder(n) });
      for (const fa of n.imports || []) {
        const b = fa.alias || fa.name;
        if (b) out.imports.push({ local: b.value, imported: fa.name ? fa.name.value : '*', from, off: b.start, key: holder(n) });
      }
      return;
    }
    for (const c of kids(n)) imp(c);
  })(tree);
  return out;
}

// ---------- the two invariants of the brief's section 4 ----------
// (a) every occurrence the indexer reports inside a definition's text appears as exactly one use with that sym;
// (b) every identifier node of the syntax tree in an expression or type position inside a definition's text appears as a use.
export function checkInvariants(facts, text, occs, syms, file) {
  const { kids, T, typeName } = loadParser();
  const parsed = parseFile(facts.file, text, 'py');
  const r = { occInside: 0, occMatched: 0, occMissing: [], occDup: 0, symWrong: 0, namesInside: 0, namesAsUse: 0, namesMissing: [] };
  const byOff = new Map();
  for (const u of facts.uses) { const k = u.off + ':' + u.end; byOff.set(k, (byOff.get(k) || []).concat([u])); }
  const { tree } = parsePython(text, /\.pyi$/i.test(facts.file));
  const ls = parsed.ls;
  const smallest = (s, e) => { let best = tree; (function f(n) { for (const c of kids(n)) if (c && c.start <= s && c.start + c.length >= e) { best = c; f(c); return; } })(tree); return best; };
  for (const o of occs || []) {
    const s = ls[o[0]] + o[1], e = ls[o[2]] + o[3];
    const seg = ownerAt(parsed, s);
    if (!seg || !seg.def) continue;
    r.occInside++;
    const us = byOff.get(s + ':' + e) || [];
    const sym = syms[o[4]];
    if (us.length === 1 && us[0].sym === sym) r.occMatched++;
    else if (us.length > 1) r.occDup++;
    else if (us.length === 1) r.symWrong++;
    else { const n = smallest(s, e); r.occMissing.push({ file, line: o[0] + 1, text: text.slice(s, e), node: typeName(n.nodeType), parent: n.parent ? typeName(n.parent.nodeType) : null }); }
  }
  (function f(n) {
    if (!n) return;
    if (n.nodeType === T.Name) {
      const seg = ownerAt(parsed, n.start);
      if (seg && seg.def) {
        r.namesInside++;
        const us = byOff.get(n.start + ':' + (n.start + n.length)) || [];
        if (us.length === 1) r.namesAsUse++;
        else r.namesMissing.push({ file, off: n.start, name: n.value, parent: n.parent ? typeName(n.parent.nodeType) : null, count: us.length });
      }
    }
    for (const c of kids(n)) f(c);
  })(tree);
  return r;
}

// ---------- command line ----------
function git(repo, args) { return execFileSync('git', ['-C', repo, ...args], { encoding: 'utf8', maxBuffer: 1 << 28 }); }
function cliCheck(runDir, repo, n) {
  const sel = JSON.parse(fs.readFileSync(path.join(runDir, 'selected.json'), 'utf8'));
  const tot = { changes: 0, files: 0, parseErrors: 0, occInside: 0, occMatched: 0, occDup: 0, symWrong: 0, occMissing: [], namesInside: 0, namesAsUse: 0, namesMissing: [], sweep: {}, unnamedStores: 0, defsUnmatched: [], uses: 0 };
  for (const s of sel) {
    if (tot.changes >= n) break;
    const op = path.join(runDir, 'occ', s.sha + '.json');
    if (!fs.existsSync(op)) continue;
    const occ = JSON.parse(fs.readFileSync(op, 'utf8'));
    tot.changes++;
    for (const [p, occs] of Object.entries(occ.files)) {
      if (fileClass(p) !== 'py') continue;
      let text;
      try { text = git(repo, ['show', `${occ.parent || s.sha + '^'}:${p}`]); } catch { continue; }
      const f = factsOf(p, text, occs, occ.syms);
      const r = checkInvariants(f, text, occs, occ.syms, p);
      tot.files++; tot.parseErrors += f.parseErrors; tot.uses += f.uses.length;
      for (const k of ['occInside', 'occMatched', 'occDup', 'symWrong', 'namesInside', 'namesAsUse']) tot[k] += r[k];
      tot.occMissing.push(...r.occMissing.map(x => ({ sha: s.sha.slice(0, 8), ...x })));
      tot.namesMissing.push(...r.namesMissing.map(x => ({ sha: s.sha.slice(0, 8), ...x })));
      for (const u of f.uses) if (u._sweep) tot.sweep[u._sweep] = (tot.sweep[u._sweep] || 0) + 1;
      tot.unnamedStores += f.notes.unnamedStores.length;
      tot.defsUnmatched.push(...f.notes.defsUnmatched.map(k => p + '::' + k));
    }
  }
  console.log(`changes ${tot.changes}, files ${tot.files}, error nodes ${tot.parseErrors}, uses ${tot.uses}`);
  console.log(`(a) indexer occurrences inside a definition's text: ${tot.occInside}; as exactly one use with that sym: ${tot.occMatched}; no use: ${tot.occMissing.length}; more than one use: ${tot.occDup}; one use, other sym: ${tot.symWrong}`);
  const byNode = {}; for (const m of tot.occMissing) { const k = `${m.node} in ${m.parent}`; byNode[k] = (byNode[k] || 0) + 1; }
  for (const [k, v] of Object.entries(byNode)) console.log(`    no use: ${v} x occurrence on ${k}`);
  for (const m of tot.occMissing.slice(0, 10)) console.log(`      e.g. ${m.sha} ${m.file}:${m.line} ${JSON.stringify(m.text)}`);
  console.log(`(b) name nodes inside a definition's text: ${tot.namesInside}; as exactly one use: ${tot.namesAsUse}; missing or doubled: ${tot.namesMissing.length}`);
  for (const m of tot.namesMissing.slice(0, 10)) console.log(`      ${m.sha} ${m.file}@${m.off} ${m.name} in ${m.parent} (${m.count} uses)`);
  console.log(`names reached only by the catch-all sweep (role other), by parent node: ${JSON.stringify(tot.sweep)}`);
  console.log(`subscript stores on an unnamed base (notes.unnamedStores): ${tot.unnamedStores}; definitions with no syntax node: ${tot.defsUnmatched.length} ${tot.defsUnmatched.slice(0, 5).join(', ')}`);
  return tot;
}
function cliRate(repo) {
  const files = git(repo, ['ls-files']).split('\n').filter(f => f && fileClass(f) === 'py');
  let ok = 0; const bad = [];
  for (const f of files) { const t = fs.readFileSync(path.join(repo, f), 'utf8'); const fc = factsOf(f, t, null, null); if (fc.parseErrors === 0) ok++; else bad.push(`${f} ${fc.parseErrors}`); }
  console.log(`${repo}: ${files.length} Python files of the project at ${git(repo, ['rev-parse', '--short', 'HEAD']).trim()}; without error nodes ${ok} (${(100 * ok / files.length).toFixed(2)} %)`);
  for (const b of bad) console.log('  error nodes: ' + b);
  return { files: files.length, ok };
}
var DONE
DONE
