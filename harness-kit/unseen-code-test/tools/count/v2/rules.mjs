// Links and rules of the recount (brief research-tree/build/briefs/KIT-RECOUNT-BUILD.md, sections 3 to 5).
// buildState(factsByPath[, { texts }]) makes the tables of one state from F1 facts; recordOf({...}) gives one R1 record.
// The record holds facts and candidate links, no policy: which links count is decided by a reading in measures.mjs.
// Soundness direction: a doubt is a link (at a higher `how` or `eff`), never the absence of one; what cannot be
// attributed is counted in `unknown`.
import { symKind } from '../lib/scip.mjs';
import { tokenize } from '../lib/places.mjs';

export const LEVELS = 5;

// Callee names that do not write their receiver or arguments (effect level 3; level 4 drops these lists).
// One constant per language. Names that do write (push, append, update, assign, sort, ...) are absent by design.
export const READ_ONLY = {
  ts: new Set(['get', 'has', 'slice', 'map', 'filter', 'forEach', 'reduce', 'reduceRight', 'find', 'findIndex', 'findLast',
    'findLastIndex', 'some', 'every', 'includes', 'indexOf', 'lastIndexOf', 'join', 'keys', 'values', 'entries', 'at',
    'toString', 'toLocaleString', 'valueOf', 'concat', 'flat', 'flatMap', 'startsWith', 'endsWith', 'trim', 'trimStart',
    'trimEnd', 'split', 'replace', 'replaceAll', 'match', 'matchAll', 'test', 'exec', 'charAt', 'charCodeAt',
    'codePointAt', 'toLowerCase', 'toUpperCase', 'padStart', 'padEnd', 'repeat', 'substring', 'substr', 'localeCompare',
    'normalize', 'then', 'catch', 'finally', 'log', 'error', 'warn', 'info', 'debug', 'trace', 'stringify', 'parse',
    'isArray', 'isInteger', 'isNaN', 'isFinite', 'parseInt', 'parseFloat', 'String', 'Number', 'Boolean', 'Symbol',
    'hasOwnProperty', 'hasOwn', 'getOwnPropertyNames', 'getPrototypeOf', 'is', 'from', 'of', 'resolve', 'reject', 'all',
    'allSettled', 'race', 'any', 'max', 'min', 'abs', 'floor', 'ceil', 'round', 'sqrt', 'pow', 'random', 'now', 'toFixed',
    'getTime', 'toISOString', 'require', 'typeof', 'encodeURIComponent', 'decodeURIComponent', 'encodeURI', 'decodeURI',
    'structuredClone', 'toSorted', 'toReversed', 'toSpliced', 'with', 'describe', 'it', 'test', 'expect', 'toBe',
    'toEqual', 'toStrictEqual', 'toMatch', 'toContain', 'toHaveBeenCalled', 'toHaveBeenCalledWith', 'toThrow']),
  py: new Set(['get', 'keys', 'values', 'items', 'copy', 'startswith', 'endswith', 'strip', 'lstrip', 'rstrip', 'split',
    'rsplit', 'splitlines', 'join', 'format', 'format_map', 'lower', 'upper', 'casefold', 'title', 'capitalize', 'replace',
    'find', 'rfind', 'index', 'rindex', 'count', 'encode', 'decode', 'isdigit', 'isalpha', 'isalnum', 'isspace',
    'isidentifier', 'isupper', 'islower', 'partition', 'rpartition', 'zfill', 'ljust', 'rjust', 'center', 'expandtabs',
    'len', 'isinstance', 'issubclass', 'str', 'int', 'float', 'bool', 'bytes', 'repr', 'print', 'sorted', 'reversed',
    'list', 'tuple', 'dict', 'set', 'frozenset', 'any', 'all', 'map', 'filter', 'enumerate', 'zip', 'range', 'hasattr',
    'getattr', 'id', 'hash', 'type', 'min', 'max', 'sum', 'abs', 'round', 'divmod', 'ord', 'chr', 'iter', 'callable',
    'super', 'vars', 'dir', 'format', 'issuperset', 'issubset', 'isdisjoint', 'union', 'intersection', 'difference',
    'symmetric_difference', 'match', 'fullmatch', 'search', 'sub', 'subn', 'findall', 'finditer', 'compile', 'group',
    'groups', 'groupdict', 'exists', 'is_file', 'is_dir', 'read_text', 'read_bytes', 'dumps', 'loads', 'deepcopy',
    'assert_called', 'assert_called_with', 'assert_called_once_with', 'assertEqual', 'assertTrue', 'assertFalse',
    'assertIn', 'assertIs', 'assertIsNone', 'assertRaises']),
};

const SEP = '\u0001';
// A symbol without its package version, so that old and new states compare equal when only the version moved.
const normSym = s => { if (!s) return ''; if (s.startsWith('local ')) return s; const p = s.split(' '); return p.length >= 5 ? [p[0], p[1], p[2], ...p.slice(4)].join(' ') : s; };
const symName = sym => { const m = /([A-Za-z_$][\w$]*)[^\w$]*$/.exec(String(sym || '')); return m ? m[1] : ''; };
const mkLoc = (k, name, sym) => k + SEP + (name || symName(sym)) + SEP + normSym(sym);
const SELFISH = new Set(['self', 'cls', 'this']);
const CTOR = ['constructor', '__init__'];
const push = (m, k, v) => { let a = m.get(k); if (!a) m.set(k, a = []); a.push(v); };
const lastSeg = n => String(n || '').split('.').pop().replace(/[<(\[].*$/, '');

// ---------------------------------------------------------------- the tables of one state
export function buildState(factsByPath, opts = {}) {
  const texts = opts.texts || {};
  const st = {
    files: new Map(), defs: new Map(), usesBy: new Map(), symInfo: new Map(),
    funcsByName: new Map(), methodsByName: new Map(), typesByName: new Map(), globalsByName: new Map(),
    fieldsByName: new Map(), methodsOf: new Map(), parents: new Map(), children: new Map(), addrTaken: new Map(),
    reach: new WeakMap(), direct: [...Array(LEVELS)].map(() => new Map()), closed: [...Array(LEVELS)].map(() => new Map()),
    anc: new Map(), desc: new Map(), lineStarts: new Map(),
  };
  const cands = new Map();
  for (const [file, F] of Object.entries(factsByPath || {})) {
    if (!F) { st.files.set(file, null); continue; }
    let nSym = 0;
    for (const [key, d] of Object.entries(F.defs || {})) {
      const id = file + '::' + key;
      st.defs.set(id, { ...d, id, file, key, lang: F.lang, ownerId: d.owner != null ? file + '::' + d.owner : null });
    }
    for (const u of F.uses || []) {
      if (u.sym) nSym++;
      push(st.usesBy, file + '::' + u.key, u);
      // where a symbol is declared: its 'def' uses first; then its writes (the Python facts give a module variable's
      // or a field's declaring assignment the role 'write')
      if (u.sym && (u.role === 'def' || u.role === 'write') && u.name != null) {
        const sk = symKind(u.sym);
        if (sk === 'func' || sk === 'type' || sk === 'term') push(cands, u.sym, { defId: file + '::' + u.key, name: u.name, pri: u.role === 'def' ? 0 : 1 });
      }
    }
    st.files.set(file, { lang: F.lang, parseErrors: F.parseErrors || 0, text: F.text ?? texts[file] ?? null, locals: F.locals || {}, nUses: (F.uses || []).length, nSym,
      unnamedStores: (F.notes && F.notes.unnamedStores) || [] });
  }
  // what each project symbol is: a definition, a field of a class, or a shared (global) location
  for (const [sym, list] of cands) {
    const sk = symKind(sym);
    list.sort((a, b) => a.pri - b.pri);
    const pick = list.find(c => { const T = st.defs.get(c.defId); return T && T.name === c.name && T.kind !== 'module'; }) || list[0];
    const T = st.defs.get(pick.defId);
    if (!T) continue;
    const named = T.name === pick.name && T.kind !== 'module';
    let info;
    if (sk === 'func' || sk === 'type') info = named || !(T.kind === 'class' || T.kind === 'type') ? { k: 'def', defId: T.id, name: pick.name } : { k: 'decl', classId: T.id, name: pick.name };
    else if (named) info = { k: 'def', defId: T.id, name: pick.name };
    else if (T.kind === 'class' || T.kind === 'type') info = { k: 'field', classId: T.id, name: pick.name };
    else if (T.ownerId && st.defs.has(T.ownerId)) info = { k: 'field', classId: T.ownerId, name: pick.name };
    else info = { k: 'global', defId: T.id, name: pick.name };
    st.symInfo.set(sym, info);
  }
  for (const D of st.defs.values()) {
    if (D.kind === 'func') {
      if (D.ownerId) { push(st.methodsByName, D.name, D.id); let m = st.methodsOf.get(D.ownerId); if (!m) st.methodsOf.set(D.ownerId, m = new Map()); push(m, D.name, D.id); }
      else push(st.funcsByName, D.name, D.id);
    } else if (D.kind === 'class' || D.kind === 'type') {
      push(st.typesByName, D.name, D.id);
      for (const f of D.fields || []) push(st.fieldsByName, f.name, { classId: D.id, typed: !!f.typed });
    } else if (D.kind === 'var' || D.kind === 'list') push(st.globalsByName, D.name, D.id);
  }
  // the class hierarchy: by the indexer's symbol (how 0), else by name (how 2)
  const link = (c, p, how) => {
    let m = st.parents.get(c); if (!m) st.parents.set(c, m = new Map()); if (!m.has(p) || m.get(p) > how) m.set(p, how);
    let n = st.children.get(p); if (!n) st.children.set(p, n = new Map()); if (!n.has(c) || n.get(c) > how) n.set(c, how);
  };
  for (const D of st.defs.values()) {
    if (!(D.kind === 'class' || D.kind === 'type')) continue;
    for (const b of D.bases || []) {
      if (b.sym) { const i = st.symInfo.get(b.sym); if (i && i.k === 'def' && i.defId !== D.id) link(D.id, i.defId, 0); }
      else for (const t of st.typesByName.get(lastSeg(b.name)) || []) if (t !== D.id) link(D.id, t, 2);
    }
  }
  // the address-taken set: functions and classes used as values (a `ref`, or a `read` whose symbol is a project
  // function: TypeScript gives an imported const arrow function a term symbol); how of the knowledge kept
  for (const [, uses] of st.usesBy) for (const u of uses) {
    if (u.role !== 'ref' && u.role !== 'read') continue;
    const i = u.sym ? st.symInfo.get(u.sym) : null;
    const T = i && i.k === 'def' ? st.defs.get(i.defId) : null;
    if (T && ((T.kind === 'func' && !T.accessor) || T.kind === 'class')) { if (!st.addrTaken.has(T.id)) st.addrTaken.set(T.id, 0); }
    else if (!u.sym && u.role === 'ref' && u.name != null) for (const t of [...(st.funcsByName.get(u.name) || []), ...(st.typesByName.get(u.name) || []), ...(u.via === 'member' ? st.methodsByName.get(u.name) || [] : [])]) {
      if (st.defs.get(t).kind === 'type') continue;
      if (!st.addrTaken.has(t)) st.addrTaken.set(t, 2);
    }
  }
  return st;
}

// ancestors / descendants of a class: Map classId -> how of the weakest step on the best path
function walk(st, id, dir) {
  const memo = dir === 'up' ? st.anc : st.desc;
  if (memo.has(id)) return memo.get(id);
  const edges = dir === 'up' ? st.parents : st.children;
  const out = new Map(); const q = [[id, 0]];
  while (q.length) {
    const [c, h] = q.shift();
    for (const [n, eh] of edges.get(c) || []) { const nh = Math.max(h, eh); if (n !== id && (!out.has(n) || out.get(n) > nh)) { out.set(n, nh); q.push([n, nh]); } }
  }
  memo.set(id, out);
  return out;
}
const methodsNamed = (st, classId, name) => (st.methodsOf.get(classId)?.get(name)) || [];
function ctorsOf(st, classId) {
  for (const n of CTOR) { const m = methodsNamed(st, classId, n); if (m.length) return m.map(d => [d, 0]); }
  const anc = [...walk(st, classId, 'up')].sort((a, b) => a[1] - b[1]);
  for (const [a, h] of anc) for (const n of CTOR) { const m = methodsNamed(st, a, n); if (m.length) return m.map(d => [d, h]); }
  return [];
}
function fits(D, u) {
  if (!D || u.spread) return true;
  const argc = u.argc ?? 0, kw = u.kw || [];
  if (D.maxArgs != null && argc > D.maxArgs) return false;
  if (argc + kw.length < (D.minArgs ?? 0)) return false;
  const params = D.params || [];
  if (kw.length && !params.some(p => p.rest === 'kwargs')) {
    const names = new Set([...params.map(p => p.name), ...(D.kwOnly || [])]);
    if (kw.some(k => !names.has(k))) return false;
  }
  return true;
}
const defOfUse = (st, file, u) => st.defs.get(file + '::' + u.key);
function isLocalName(st, D, u) {
  if (u.via !== 'bare') return false;
  if (SELFISH.has(u.name)) return true;
  if (!D) return false;
  if ((D.params || []).some(p => p.name === u.name)) return true;
  const L = st.files.get(D.file)?.locals?.[D.key];
  return !!(L && Object.prototype.hasOwnProperty.call(L, u.name));
}

function ownLocal(st, D, u) {
  if (u.via !== 'bare') return false;
  if (u.den) return u.den.k === 'param' || u.den.k === 'local' || u.den.k === 'this';
  if (u.sym) { const sk = symKind(u.sym); if (sk === 'param') return true; if (sk !== 'local') return false; }
  return isLocalName(st, D, u);
}
function fitsCallable(st, id, u) {
  const T = st.defs.get(id);
  if (!T) return true;
  if (T.kind === 'class') { const c = ctorsOf(st, id); return c.length ? c.some(([d]) => fits(st.defs.get(d), u)) : fits(T, u); }
  return fits(T, u);
}

// What one use reaches: [{ defId | classId+field, how, floor }], with r.mode: 'call' (a call, construction or
// decorator), 'ref' (a function or class used as a value: a possible call), 'acc' (a getter or setter run) or null.
// Memoised per use object.
export function reachOf(st, file, u) {
  let r = st.reach.get(u);
  if (r) return r;
  r = []; r.mode = null;
  st.reach.set(u, r);
  if (u.name == null && !u.sym) return r;
  const D = defOfUse(st, file, u);
  const add = (defId, how, floor, extra) => r.push({ defId, how, floor, ...(extra || {}) });
  let mode = (u.role === 'call' || u.role === 'new' || u.role === 'decor') ? 'call' : null;
  const sk = u.sym ? symKind(u.sym) : null;
  // a holder: a parameter or local of this definition, or (a local symbol of another) a variable of an enclosing one
  const holder = ownLocal(st, D, u) || sk === 'local' || sk === 'param';
  const info = u.sym && !holder ? st.symInfo.get(u.sym) : null;
  const fitting = (ids, how, floor) => { for (const t of ids) if (fits(st.defs.get(t), u)) add(t, how, floor); };
  const ctors = (classId, how, floor) => { for (const [c, h] of ctorsOf(st, classId)) if (how < 2 || fits(st.defs.get(c), u)) add(c, Math.max(how, h), floor); };
  const addrTaken = () => { for (const [t, h] of st.addrTaken) if (fitsCallable(st, t, u)) { add(t, Math.max(2, h), 'address-taken'); if (st.defs.get(t).kind === 'class') ctors(t, 2, 'address-taken'); } };
  const below = (classId, name) => { for (const [x, h] of walk(st, classId, 'down')) for (const m of methodsNamed(st, x, name)) add(m, Math.max(1, h), h >= 2 ? 'text' : null); };
  const classByName = (how, floor, arity) => { for (const c of st.typesByName.get(u.name) || []) if (st.defs.get(c).kind === 'class' && (!arity || fitsCallable(st, c, u))) { add(c, how, floor); ctors(c, how, floor); } };
  if (info) {
    if (info.k === 'def') {
      const T = st.defs.get(info.defId);
      if (!mode && T.kind === 'func' && T.accessor && ['read', 'ref', 'write', 'rw', 'mut'].includes(u.role)) mode = 'acc';
      else if (!mode && (u.role === 'ref' || u.role === 'read') && (T.kind === 'func' || T.kind === 'class')) mode = 'ref';
      if (mode === 'acc') {
        const want = u.role === 'write' ? ['set'] : u.role === 'rw' ? ['get', 'set'] : ['get'];
        const same = T.ownerId ? methodsNamed(st, T.ownerId, T.name) : [T.id];
        for (const m of same) if (want.includes(st.defs.get(m).accessor)) add(m, 0, null);
        if (T.ownerId) below(T.ownerId, T.name);
      } else if (mode) {
        if (T.kind === 'func') { add(T.id, 0, null); if (T.ownerId) below(T.ownerId, T.name); }
        else if (T.kind === 'class') { add(T.id, 0, null); ctors(T.id, 0, null); }
        else if (T.kind === 'type') { add(T.id, 0, null); }
        else { add(T.id, 0, null); addrTaken(); } // a function held in a project variable
      } else add(T.id, 0, null);
    } else if (info.k === 'decl') { // a method declared in a type without a definition of its own
      if (!mode && u.role === 'ref') mode = 'ref';
      add(info.classId, 0, null);
      if (mode) below(info.classId, info.name);
    } else if (info.k === 'field') {
      add(null, 0, null, { classId: info.classId, field: info.name });
      if (mode === 'call') addrTaken(); // a function held in a field
    } else if (info.k === 'global') {
      add(info.defId, 0, null, { global: true });
      if (mode === 'call') addrTaken();
    }
  } else if (u.sym && !holder) {
    // external symbol: no target
  } else {
    if (!mode && u.role === 'ref') mode = 'ref';
    if (mode === 'call') {
      if (holder) addrTaken();
      else if (u.via === 'member') fitting(st.methodsByName.get(u.name) || [], 2, 'name-arity');
      else { fitting(st.funcsByName.get(u.name) || [], 2, 'name-arity'); classByName(2, 'name-arity', true); }
    } else if (mode === 'ref') {
      if (!holder) {
        if (u.via === 'member') for (const m of st.methodsByName.get(u.name) || []) add(m, 2, 'text');
        else { for (const t of st.funcsByName.get(u.name) || []) add(t, 2, 'text'); classByName(2, 'text', false); }
      }
    } else if (!holder) {
      const role = u.role;
      if (u.via === 'member') { if (role !== 'type' && role !== 'base') for (const f of st.fieldsByName.get(u.name) || []) add(null, 2, 'field-name', { classId: f.classId, field: u.name }); }
      else if (role === 'type' || role === 'base') { for (const c of st.typesByName.get(u.name) || []) add(c, 2, 'text'); }
      else for (const t of [...(st.funcsByName.get(u.name) || []), ...(st.globalsByName.get(u.name) || []), ...(st.typesByName.get(u.name) || [])]) add(t, 2, 'text');
    }
  }
  r.mode = mode;
  return r;
}

// ---------------------------------------------------------------- effects
function locOfSym(st, sym, name, via) {
  if (!sym) return null;
  const sk = symKind(sym);
  if (sk === 'local' || sk === 'param') return null;
  const i = st.symInfo.get(sym);
  if (!i) return mkLoc(via === 'member' ? 'f' : 'g', name, sym);
  if (i.k === 'field') return mkLoc('f', i.name || name, sym);
  if (i.k === 'global') return mkLoc('g', i.name || name, sym);
  if (i.k === 'def') { const T = st.defs.get(i.defId); return T && ['var', 'list', 'entry', 'module'].includes(T.kind) ? mkLoc('g', i.name || name, sym) : null; }
  return null;
}
function locOfUse(st, D, u) {
  if (u.name == null) return null;
  if (u.sym && symKind(u.sym) === 'local') return ownLocal(st, D, u) ? null : mkLoc('g', u.name, (D ? D.file : '?') + '#' + u.sym);
  if (u.sym) return locOfSym(st, u.sym, u.name, u.via);
  if (ownLocal(st, D, u) || isLocalName(st, D, u)) return null;
  return mkLoc(u.via === 'member' ? 'f' : 'g', u.name, '');
}
function denOfBare(st, D, u) {
  if (u.den && u.den.k !== 'other') return u.den.k === 'sym' ? { ...u.den, name: u.name } : u.den;
  if (u.sym) {
    const sk = symKind(u.sym);
    if (sk === 'param' || sk === 'local') {
      const i = (D?.params || []).findIndex(p => p.name === u.name);
      return i >= 0 ? { k: 'param', i } : (SELFISH.has(u.name) ? { k: 'this' } : { k: 'local', name: u.name });
    }
    return { k: 'sym', sym: u.sym, name: u.name };
  }
  if (SELFISH.has(u.name)) return { k: 'this' };
  const i = (D?.params || []).findIndex(p => p.name === u.name);
  if (i >= 0) return { k: 'param', i };
  const L = D && st.files.get(D.file)?.locals?.[D.key];
  if (L && Object.prototype.hasOwnProperty.call(L, u.name)) return { k: 'local', name: u.name };
  return { k: 'sym', sym: null, name: u.name };
}
// the contents of what `den` denotes are written: add to acc (W of a location, P of a parameter, U of an unknown site)
function writeDen(st, D, den, acc, wit, quiet, seen) {
  if (!den) { if (!quiet) acc.U.set(siteOf(D, wit), wit); return; }
  switch (den.k) {
    case 'this': acc.P.has('this') || acc.P.set('this', wit); return;
    case 'param': acc.P.has(den.i) || acc.P.set(den.i, wit); return;
    case 'sym': { const L = den.sym && symKind(den.sym) === 'local' ? mkLoc('g', den.name || '', (D ? D.file : '?') + '#' + den.sym) : den.sym ? (locOfSym(st, den.sym, den.name || '', 'bare') || mkLoc('g', den.name || '', den.sym)) : mkLoc('g', den.name || '', ''); acc.W.has(L) || acc.W.set(L, wit); return; }
    case 'member': { const L = (den.sym && locOfSym(st, den.sym, den.name, 'member')) || mkLoc('f', den.name, den.sym || ''); acc.W.has(L) || acc.W.set(L, wit); return; }
    case 'local': {
      const dens = D && st.files.get(D.file)?.locals?.[D.key]?.[den.name];
      if (!dens || !dens.length) { if (!quiet) acc.U.set(siteOf(D, wit), wit); return; }
      seen = seen || new Set();
      if (seen.has(den.name)) return;
      seen.add(den.name);
      for (const d of dens) writeDen(st, D, d, acc, wit, quiet, seen);
      return;
    }
    case 'fresh': return; // masked: not externally visible
    default: if (!quiet) acc.U.set(siteOf(D, wit), wit);
  }
}
const siteOf = (D, u) => (D ? D.id : '?') + '@' + (u ? u.off : '?');
const newAcc = () => ({ R: new Map(), W: new Map(), P: new Map(), U: new Map() });
const maxCallHow = level => Math.min(level, 2);
// project function targets of a call use at an effect level: [defId]
function callTargets(st, file, u, level) {
  const out = [];
  for (const e of reachOf(st, file, u)) if (e.defId && e.how <= maxCallHow(level) && st.defs.get(e.defId)?.kind === 'func') out.push(e.defId);
  return out;
}
const hasProjectTarget = (st, file, u) => reachOf(st, file, u).some(e => e.defId && ['func', 'class'].includes(st.defs.get(e.defId)?.kind));

// the direct part of the effect of a list of uses of D at a level (level-3/4 additions included); calls listed
function directOf(st, D, uses, level) {
  const acc = newAcc(); const calls = [];
  const ro = READ_ONLY[st.files.get(D.file)?.lang === 'py' ? 'py' : 'ts'];
  for (const u of uses) {
    const rr = reachOf(st, D.file, u);
    if (rr.mode === 'ref') calls.push({ u, targets: level >= 1 ? callTargets(st, D.file, u, level) : [], ref: true });
    else if (rr.mode) {
      if (!(u.role === 'decor' && !rr.length)) calls.push({ u, targets: callTargets(st, D.file, u, level) });
      if (rr.mode === 'call' && level >= 3 && u.role !== 'decor' && !hasProjectTarget(st, D.file, u) && (level === 4 || !ro.has(u.name))) {
        if (u.via === 'member' && u.recv) writeDen(st, D, u.recv, acc, u, true);
        for (const a of u.args || []) writeDen(st, D, a, acc, u, true);
      }
    }
    switch (u.role) {
      case 'read': { const L = locOfUse(st, D, u); if (L && !acc.R.has(L)) acc.R.set(L, u); break; }
      case 'write': { const L = locOfUse(st, D, u); if (L && !acc.W.has(L)) acc.W.set(L, u); break; }
      case 'rw': { const L = locOfUse(st, D, u); if (L) { acc.R.has(L) || acc.R.set(L, u); acc.W.has(L) || acc.W.set(L, u); } break; }
      case 'mut': {
        if (u.name == null) writeDen(st, D, u.den || null, acc, u); // a store on a base with no name: its den
        else if (u.via === 'member') { const L = locOfUse(st, D, u); if (L) acc.W.has(L) || acc.W.set(L, u); else writeDen(st, D, { k: 'member', name: u.name, sym: u.sym }, acc, u); }
        else writeDen(st, D, denOfBare(st, D, u), acc, u);
        break;
      }
    }
  }
  return { acc, calls };
}
// a callee's closed effect brought into the caller at call use u (the callee's parameter writes instantiated)
function instInto(st, D, acc, te, u, isNew, T, isRef) {
  let grew = false;
  for (const L of te.R.keys()) if (!acc.R.has(L)) { acc.R.set(L, u); grew = true; }
  for (const L of te.W.keys()) if (!acc.W.has(L)) { acc.W.set(L, u); grew = true; }
  if (isRef) return grew; // a function used as a value: who calls it and with what is not known here
  for (const p of te.P.keys()) {
    const before = acc.W.size + acc.P.size + acc.U.size;
    if (p === 'this') { if (isNew) continue; writeDen(st, D, u.via === 'member' ? u.recv : null, acc, u); }
    else {
      const prm = T && (T.params || [])[p], kw = u.kw || [];
      if (prm && prm.rest === 'args') { for (const a of (u.args || []).slice(p)) writeDen(st, D, a, acc, u); if (u.spread) acc.U.set(siteOf(D, u), u); }
      else if (prm && prm.rest === 'kwargs') { if (kw.length || u.spread) acc.U.set(siteOf(D, u), u); }
      else if (prm && (T.kwOnly || []).includes(prm.name)) { if (kw.includes(prm.name) || u.spread) acc.U.set(siteOf(D, u), u); }
      else {
        const a = (u.args || [])[p];
        if (a) writeDen(st, D, a, acc, u);
        else if (u.spread || (prm ? kw.includes(prm.name) : kw.length)) acc.U.set(siteOf(D, u), u);
      }
    }
    if (acc.W.size + acc.P.size + acc.U.size > before) grew = true;
  }
  return grew;
}
function directOfDef(st, id, level) {
  const m = st.direct[level];
  let v = m.get(id);
  if (!v) { const D = st.defs.get(id); v = directOf(st, D, st.usesBy.get(id) || [], level); m.set(id, v); }
  return v;
}
// closed effect of a definition at a level: least fixed point over the calls
export function closedEffect(st, id, level) {
  const cache = st.closed[level];
  if (cache.has(id)) return cache.get(id);
  if (!st.defs.has(id)) return null;
  const order = [], seen = new Set([id]), stack = [id];
  while (stack.length) {
    const d = stack.pop(); order.push(d);
    for (const c of directOfDef(st, d, level).calls) for (const t of c.targets) if (!seen.has(t) && !cache.has(t)) { seen.add(t); stack.push(t); }
  }
  const cur = new Map();
  for (const d of order) { const a = directOfDef(st, d, level).acc; cur.set(d, { R: new Map(a.R), W: new Map(a.W), P: new Map(a.P), U: new Map(a.U) }); }
  let changed = true;
  while (changed) {
    changed = false;
    for (let i = order.length - 1; i >= 0; i--) {
      const d = order[i], D = st.defs.get(d), e = cur.get(d);
      for (const c of directOfDef(st, d, level).calls) for (const t of c.targets) {
        const te = cur.get(t) || cache.get(t);
        if (te && instInto(st, D, e, te, c.u, c.u.role === 'new', st.defs.get(t), c.ref)) changed = true;
      }
    }
  }
  for (const [d, e] of cur) cache.set(d, e);
  return cache.get(id);
}
const sameKeys = (a, b) => a.size === b.size && [...a.keys()].every(k => b.has(k));
const effEqual = (a, b) => {
  const e = { R: new Map(), W: new Map(), P: new Map() };
  a = a || e; b = b || e;
  return sameKeys(a.R, b.R) && sameKeys(a.W, b.W) && sameKeys(a.P, b.P);
};

// ---------------------------------------------------------------- the record of one change
const OUTLINE_KINDS = new Set(['face', 'new', 'delete', 'rename', 'shape', 'entry', 'conf']);
const isTestPlace = p => !!(p.isTest || p.kind === 'test' || p.defKind === 'test' || p.defKind === 'suite');
const bodyish = p => p.kind !== 'delete' && p.kind !== 'conf' && (p.part === 'body' || p.part === 'test' || p.part === 'all');
const usesOfPlace = (st, file, key, part) => (st.usesBy.get(file + '::' + key) || []).filter(u => u.role !== 'def' && (part === 'all' || u.part === part));

function lineOf(st, file, off) {
  if (off == null) return null;
  let ls = st.lineStarts.get(file);
  if (ls === undefined) {
    const t = st.files.get(file)?.text;
    ls = null;
    if (t != null) { ls = [0]; for (let i = 0; i < t.length; i++) if (t.charCodeAt(i) === 10) ls.push(i + 1); }
    st.lineStarts.set(file, ls);
  }
  if (!ls) return null;
  let lo = 0, hi = ls.length - 1;
  while (lo < hi) { const mid = (lo + hi + 1) >> 1; if (ls[mid] <= off) lo = mid; else hi = mid - 1; }
  return lo + 1;
}

function outlineOf(st, D) {
  const o = { thinAny: false, thinAll: false, returnInferred: false, decorated: false, overrides: false, overridden: false, hasBases: false };
  if (!D) return o;
  o.decorated = (D.decorators || []).length > 0;
  if (D.kind === 'func') {
    const ps = D.params || [], py = D.lang === 'py';
    const untyped = ps.filter(p => !p.typed).length;
    const retThin = py && !D.returnDeclared;
    o.thinAny = untyped > 0 || retThin;
    o.thinAll = !D.returnDeclared && (ps.length ? untyped === ps.length : py);
    o.returnInferred = !py && !D.returnDeclared && D.bodyS != null && D.accessor !== 'set';
    if (D.ownerId) {
      const C = st.defs.get(D.ownerId);
      o.hasBases = !!(C && (C.bases || []).length);
      for (const a of walk(st, D.ownerId, 'up').keys()) if (methodsNamed(st, a, D.name).length) { o.overrides = true; break; }
      for (const x of walk(st, D.ownerId, 'down').keys()) if (methodsNamed(st, x, D.name).length) { o.overridden = true; break; }
    }
  } else if (D.kind === 'class' || D.kind === 'type') o.hasBases = (D.bases || []).length > 0;
  return o;
}
function splitNew(p, D) {
  const add = p.add || 0;
  if (!D || D.kind !== 'func' || D.bodyS == null) return { faceAdd: add, bodyAdd: 0 };
  const faceLen = Math.max(0, D.bodyS - D.s);
  const t = p.newText || '';
  const faceText = t.slice(0, faceLen).replace(/\s+$/, '');
  const faceLines = faceText ? faceText.split('\n').length : 1;
  const faceAdd = Math.min(add, faceLines);
  return { faceAdd, bodyAdd: Math.max(0, add - faceAdd) };
}
function linkKind(role, T, mode) {
  if ((mode === 'ref' || mode === 'acc') && (T.kind === 'class' || T.kind === 'func')) return T.kind === 'class' ? 'new' : 'call';
  if (T.kind === 'list' || T.kind === 'entry') return 'list';
  if (role === 'new') return 'new';
  if (role === 'call' || role === 'decor') return T.kind === 'class' ? 'new' : T.kind === 'type' ? 'type' : T.kind === 'func' ? 'call' : 'data';
  if (role === 'type' || role === 'base') return 'type';
  if (T.kind === 'func') return 'call';
  if (T.kind === 'class' || T.kind === 'type') return 'type';
  return 'data';
}
// outline or body, or null when the use does not read this place
function partFor(v, T, role, mode) {
  if (OUTLINE_KINDS.has(v.kind) || v.part === 'face' || v.part === 'shape' || v.part === 'entry') return 'outline';
  if (T.kind === 'func') return mode ? 'body' : null;
  if (T.kind === 'test' || T.kind === 'suite') return null;
  return 'outline';
}

export function recordOf({ sha, name, date, subject, places, oldState, newState }) {
  const nS = newState, oS = oldState;
  const links = [];
  const L = (o) => links.push({ u: o.u, v: o.v, kind: o.kind, part: o.part, how: o.how ?? 0, floor: o.floor ?? null, eff: o.eff ?? null,
    viaThis: !!o.viaThis, ref: !!o.ref, hier: o.hier ?? null, direct: o.direct ?? null, thinState: o.thinState ?? null, ww: o.ww ?? null,
    sym: o.sym ?? null, loc: o.loc ?? null, state: o.state || 'new', at: o.at || null });
  const atOf = (st, file, u) => u ? [file, lineOf(st, file, u.off), u.off] : [file, null, null];
  // where each place sits in each state
  const newLoc = p => p.kind === 'delete' ? null : p.kind === 'rename' ? [p.newFile || p.file, p.newKey || p.key] : [p.file, p.key];
  const oldLoc = p => p.kind === 'new' ? null : [p.oldFile || p.file, p.key];
  const byNew = new Map(), byOld = new Map(), entriesOf = new Map();
  places.forEach((p, i) => {
    const n = newLoc(p); if (n) push(byNew, n[0] + '::' + n[1], i);
    const o = oldLoc(p); if (o && (p.kind === 'delete' || p.kind === 'rename')) push(byOld, o[0] + '::' + o[1], i);
    if (p.kind === 'entry' || p.key.includes('[')) { const lk = (n ? n[0] : p.file) + '::' + p.key.split('[')[0]; push(entriesOf, lk, i); }
  });
  const targetPlaces = (T, byMap) => { const out = [...(byMap.get(T.id) || [])]; if (T.kind === 'list') for (const i of entriesOf.get(T.id) || []) if (!out.includes(i)) out.push(i); return out; };
  const defNew = places.map(p => { const n = newLoc(p); return n ? nS.defs.get(n[0] + '::' + n[1]) : null; });
  const defOld = places.map(p => { const o = oldLoc(p); return o ? oS.defs.get(o[0] + '::' + o[1]) : null; });
  const unknown = { mutUnknown: 0, unresolvedCalls: 0, unresolvedNoTarget: 0, parseErrors: 0, filesNoIndex: 0, placesNoFacts: 0 };
  // ---- nodes
  const nodes = places.map((p, i) => {
    const D = defNew[i] || defOld[i];
    const isNew = p.kind === 'new';
    const sp = isNew ? splitNew(p, defNew[i]) : null;
    const effChanged = [];
    for (let k = 0; k < LEVELS; k++) {
      if (p.kind === 'conf' || (!defNew[i] && !defOld[i])) { effChanged.push(false); continue; }
      const a = defOld[i] ? closedEffect(oS, defOld[i].id, k) : null, b = defNew[i] ? closedEffect(nS, defNew[i].id, k) : null;
      effChanged.push(!effEqual(a, b));
    }
    if (p.kind !== 'conf' && !D) unknown.placesNoFacts++;
    return { i, id: p.id, file: p.file, key: p.key, kind: p.kind, part: p.part, defKind: p.defKind ?? null, test: isTestPlace(p), conf: p.kind === 'conf',
      add: p.add, rem: p.rem, faceAdd: sp ? sp.faceAdd : null, bodyAdd: sp ? sp.bodyAdd : null,
      outline: outlineOf(defNew[i] ? nS : oS, D), effChanged };
  });
  // ---- unknown: files
  {
    const seen = new Set();
    places.forEach(p => {
      if (p.kind === 'conf') return;
      for (const [st, f] of [[nS, newLoc(p)?.[0]], [oS, oldLoc(p)?.[0]]]) {
        if (!f || seen.has((st === nS ? 'n:' : 'o:') + f)) continue;
        seen.add((st === nS ? 'n:' : 'o:') + f);
        const F = st.files.get(f);
        unknown.parseErrors += F ? F.parseErrors : 0;
        if (!F || (F.nUses > 0 && F.nSym === 0)) unknown.filesNoIndex++;
      }
    });
  }
  // stores on a base with no name that the facts list apart (Python notes.unnamedStores): one mutUnknown each
  {
    const seenK = new Set();
    places.forEach(p => {
      const n = newLoc(p); if (!n || p.kind === 'conf') return;
      const k = n[0] + '::' + n[1]; if (seenK.has(k)) return; seenK.add(k);
      for (const x of nS.files.get(n[0])?.unnamedStores || []) if (x.key === n[1]) unknown.mutUnknown++;
    });
  }
  const classOfDef = (st, D) => D ? (D.ownerId || null) : null;
  const hierOf = (st, cu, ct) => {
    if (!cu || !ct) return null;
    if (cu === ct) return 'same';
    if (walk(st, cu, 'up').has(ct)) return 'up';
    if (walk(st, cu, 'down').has(ct)) return 'down';
    return null;
  };
  const viaThisOf = (u, uses) => !!(u.recv && u.recv.k === 'this') || (u.via === 'member' && uses.some(s => s.name === 'super' && s.end != null && s.end <= u.off && u.off - s.end <= 4));
  // ---- rules 1 and 2: from the uses of each touched place (new state; old state into deleted and renamed places)
  const useLinks = (st, ui, file, D, uses, byMap, state) => {
    for (const u of uses) {
      const rr = reachOf(st, file, u);
      for (const e of rr) {
        if (e.field != null) {
          const C = st.defs.get(e.classId);
          for (const v of C ? targetPlaces(C, byMap) : []) {
            if (v === ui || !(places[v].kind === 'shape' || OUTLINE_KINDS.has(places[v].kind))) continue;
            L({ u: ui, v, kind: 'field', part: 'outline', how: e.how, floor: e.floor, sym: u.sym, loc: e.field, state, at: atOf(st, file, u) });
          }
          continue;
        }
        const T = st.defs.get(e.defId);
        if (!T) continue;
        for (const v of targetPlaces(T, byMap)) {
          if (v === ui) continue;
          const part = partFor(places[v], T, u.role, rr.mode);
          if (!part) continue;
          if (state === 'old' && part !== 'outline') continue;
          const viaThis = viaThisOf(u, uses);
          L({ u: ui, v, kind: linkKind(u.role, T, rr.mode), part, ref: rr.mode === 'ref', how: e.how, floor: e.floor, viaThis, hier: T.kind === 'func' ? hierOf(st, classOfDef(st, D), T.ownerId) : null,
            sym: u.sym, loc: e.global ? u.name : null, state, at: atOf(st, file, u) });
        }
      }
    }
  };
  const newUses = places.map((p, i) => { const n = newLoc(p); return n && p.kind !== 'conf' ? usesOfPlace(nS, n[0], n[1], p.part) : []; });
  places.forEach((p, i) => {
    const n = newLoc(p);
    if (n && p.kind !== 'conf') {
      useLinks(nS, i, n[0], defNew[i], newUses[i], byNew, 'new');
      // calls the indexer did not resolve (the floor's cases), and those the floor finds nothing for
      for (const u of newUses[i]) {
        if ((u.role !== 'call' && u.role !== 'new') || u.alt || u.name == null) continue;
        const sk = u.sym ? symKind(u.sym) : null;
        if (u.sym && sk !== 'local' && sk !== 'param') continue;
        unknown.unresolvedCalls++;
        if (!reachOf(nS, n[0], u).some(e => e.defId || e.field != null)) unknown.unresolvedNoTarget++;
      }
    }
    const o = oldLoc(p);
    if (o && p.kind !== 'conf' && p.kind !== 'delete') useLinks(oS, i, o[0], defOld[i], usesOfPlace(oS, o[0], o[1], p.part), byOld, 'old');
  });
  // a body reads its own changed face; entries of one list (rule 7, as the first count emits them)
  {
    const byDef = new Map();
    places.forEach((p, i) => { const n = newLoc(p) || oldLoc(p); push(byDef, n[0] + '::' + n[1], i); });
    for (const [, l] of byDef) {
      const f = l.find(i => places[i].kind === 'face'), b = l.find(i => places[i].kind === 'body');
      if (f != null && b != null) { const D = defNew[f]; L({ u: b, v: f, kind: 'type', part: 'outline', at: [places[f].file, D ? lineOf(nS, places[f].file, D.s) : null, D ? D.s : null] }); }
    }
    const lists = new Map();
    places.forEach((p, i) => { if (p.kind === 'entry' || (p.kind === 'shape' && p.defKind === 'list')) push(lists, p.file + '::' + p.key.split('[')[0], i); });
    for (const l of lists.values()) for (let k = 1; k < l.length; k++) L({ u: l[k - 1], v: l[k], kind: 'list', part: 'outline', at: [places[l[k]].file, null, null] });
    // settings keys named in code: the first count's text rule
    places.forEach((C, ci) => {
      if (C.kind !== 'conf') return;
      const leaf = C.key.split('.').pop();
      if (!leaf || leaf.length < 3) return;
      places.forEach((U, ui) => {
        if (ui === ci || U.kind === 'conf') return;
        const t1 = new Set(tokenize(U.oldText || '').toks), t2 = new Set(tokenize(U.newText || '').toks);
        if (t1.has(leaf) || t1.has('S' + leaf) || t2.has(leaf) || t2.has('S' + leaf)) L({ u: ui, v: ci, kind: 'conf', part: 'outline', how: 2, floor: 'text', at: [C.file, null, null] });
      });
    });
  }
  // ---- rule 3: override pairs among touched methods (new state)
  {
    const meth = new Map(); // defId -> [place index]
    places.forEach((p, i) => { const D = defNew[i]; if (D && D.kind === 'func' && D.ownerId && bodyish(p)) push(meth, D.id, i); });
    const ids = [...meth.keys()];
    for (let a = 0; a < ids.length; a++) for (let b = a + 1; b < ids.length; b++) {
      const A = nS.defs.get(ids[a]), B = nS.defs.get(ids[b]);
      if (A.name !== B.name || A.ownerId === B.ownerId) continue;
      const up = walk(nS, A.ownerId, 'up'), down = walk(nS, A.ownerId, 'down');
      const how = up.has(B.ownerId) ? up.get(B.ownerId) : down.has(B.ownerId) ? down.get(B.ownerId) : null;
      if (how == null) continue;
      const hAB = up.has(B.ownerId) ? 'up' : 'down', hBA = hAB === 'up' ? 'down' : 'up';
      for (const x of meth.get(ids[a])) for (const y of meth.get(ids[b])) {
        L({ u: x, v: y, kind: 'inherit', part: 'body', how, floor: how >= 2 ? 'text' : null, hier: hAB, sym: null, at: [A.file, lineOf(nS, A.file, A.s), A.s] });
        L({ u: y, v: x, kind: 'inherit', part: 'body', how, floor: how >= 2 ? 'text' : null, hier: hBA, sym: null, at: [B.file, lineOf(nS, B.file, B.s), B.s] });
      }
    }
  }
  // ---- rule 4: tests reach touched bodies through project calls (new state)
  {
    const bodiesOf = new Map(); // defId -> [place index]
    places.forEach((p, i) => { const D = defNew[i]; if (D && D.kind === 'func' && bodyish(p)) push(bodiesOf, D.id, i); });
    places.forEach((p, ti) => {
      if (!isTestPlace(p) || !newLoc(p) || p.kind === 'conf') return;
      const file = newLoc(p)[0];
      const best = new Map(); // `${v}|${direct}` -> how
      for (let lv = 0; lv <= 2; lv++) {
        const reached = new Map(); // defId -> { direct, floor, wit }
        const q = [];
        for (const u of newUses[ti]) if (reachOf(nS, file, u).mode) for (const e of reachOf(nS, file, u)) {
          if (!e.defId || e.how > lv || nS.defs.get(e.defId)?.kind !== 'func') continue;
          const r = reached.get(e.defId);
          if (!r) { reached.set(e.defId, { direct: true, floor: e.floor, wit: u }); q.push(e.defId); } else r.direct = true;
        }
        while (q.length) {
          const d = q.shift(), rd = reached.get(d), D = nS.defs.get(d);
          for (const u of nS.usesBy.get(d) || []) if (reachOf(nS, D.file, u).mode) for (const e of reachOf(nS, D.file, u)) {
            if (!e.defId || e.how > lv || nS.defs.get(e.defId)?.kind !== 'func' || reached.has(e.defId)) continue;
            reached.set(e.defId, { direct: false, floor: rd.floor || e.floor, wit: rd.wit }); q.push(e.defId);
          }
        }
        for (const [d, r] of reached) for (const v of bodiesOf.get(d) || []) {
          if (v === ti) continue;
          const k = v + '|' + r.direct;
          if (best.has(k) || (!r.direct && best.has(v + '|true'))) continue;
          best.set(k, lv);
          L({ u: ti, v, kind: 'test', part: 'body', how: lv, floor: lv >= 2 ? r.floor : null, direct: r.direct, sym: r.wit.sym, state: 'new', at: atOf(nS, file, r.wit) });
        }
      }
    });
  }
  // ---- rules 5 and 6: effects of the touched places' new text; data links among touched places
  {
    // per place: loc -> { r: level, w: level, witR, witW }, level -1 = direct use, k = only through closed effect at k
    const access = places.map(() => new Map());
    const note = (i, Lc, lv, w, wit) => {
      let a = access[i].get(Lc); if (!a) access[i].set(Lc, a = { r: Infinity, w: Infinity, witR: null, witW: null });
      if (w) { if (lv < a.w) { a.w = lv; a.witW = wit; } } else if (lv < a.r) { a.r = lv; a.witR = wit; }
    };
    places.forEach((p, i) => {
      const n = newLoc(p); const D = defNew[i];
      if (!n || p.kind === 'conf' || !D) return;
      const uses = newUses[i];
      const d0 = directOf(nS, D, uses, 0).acc;
      for (const [Lc, w] of d0.R) note(i, Lc, -1, false, w);
      for (const [Lc, w] of d0.W) note(i, Lc, -1, true, w);
      unknown.mutUnknown += d0.U.size;
      for (let k = 0; k < LEVELS; k++) {
        const { acc, calls } = directOf(nS, D, uses, k);
        const e = { R: new Map(acc.R), W: new Map(acc.W), P: new Map(acc.P), U: new Map(acc.U) };
        for (const c of calls) for (const t of c.targets) { const te = closedEffect(nS, t, k); if (te) instInto(nS, D, e, te, c.u, c.u.role === 'new', nS.defs.get(t), c.ref); }
        for (const [Lc, w] of e.R) note(i, Lc, k, false, w);
        for (const [Lc, w] of e.W) note(i, Lc, k, true, w);
      }
    });
    const groups = new Map(); // kind|name -> [[place, loc]]
    access.forEach((m, i) => { for (const Lc of m.keys()) { const [k, nm] = Lc.split(SEP); push(groups, k + SEP + nm, [i, Lc]); } });
    if (!nS.normInfo) { nS.normInfo = new Map(); for (const [s, inf] of nS.symInfo) nS.normInfo.set(normSym(s), inf); }
    // has the location a declared type? (a field: its declaration in the class; a variable: a written type)
    const typedOf = Lc => {
      const [k, nm, sym] = Lc.split(SEP);
      const inf = sym ? nS.normInfo.get(sym) : null;
      if (k === 'f') {
        if (sym) { if (!inf || inf.k !== 'field') return false; const C = nS.defs.get(inf.classId); const f = (C?.fields || []).find(x => x.name === nm); return !!(f && f.typed); }
        const fs = nS.fieldsByName.get(nm) || [];
        return fs.length > 0 && fs.every(f => f.typed);
      }
      // a module-level variable: Python gives it its own field with `typed`; TypeScript says it by returnDeclared
      const varTyped = T => !!T && ((T.fields || []).some(f => f.name === T.name && f.typed) || (T.lang !== 'py' && T.returnDeclared === true));
      if (inf && inf.k === 'def') return varTyped(nS.defs.get(inf.defId));
      if (!sym) { const gs = nS.globalsByName.get(nm) || []; return gs.length > 0 && gs.every(g => varTyped(nS.defs.get(g))); }
      return false;
    };
    const typedMemo = new Map();
    const typed = Lc => { if (!typedMemo.has(Lc)) typedMemo.set(Lc, typedOf(Lc)); return typedMemo.get(Lc); };
    for (const [, list] of groups) {
      if (list.length < 2) continue;
      for (const [vi, Lv] of list) {
        const av = access[vi].get(Lv);
        if (av.w === Infinity || !bodyish(places[vi])) continue;
        for (const [ui, Lu] of list) {
          if (ui === vi) continue;
          const su = Lu.split(SEP)[2], sv = Lv.split(SEP)[2];
          if (su && sv && su !== sv) continue;
          const au = access[ui].get(Lu);
          const byName = !su || !sv;
          const kind = Lu.split(SEP)[0];
          const thinState = !(typed(Lu) && typed(Lv));
          const lvAny = Math.min(au.r, au.w);
          const mk = (lu, ww, wit) => {
            const eff = (lu < 0 && av.w < 0) ? null : Math.max(lu, av.w, 0);
            L({ u: ui, v: vi, kind: 'data', part: 'state', how: byName ? 2 : 0, floor: byName ? (kind === 'f' ? 'field-name' : 'text') : null, eff, thinState, ww,
              sym: su || sv || null, loc: Lu.split(SEP)[1], state: 'new', at: atOf(nS, newLoc(places[ui])[0], wit) });
          };
          mk(lvAny, au.w <= lvAny, au.r <= au.w ? au.witR : au.witW);
          if (au.w !== Infinity && au.w > lvAny) mk(au.w, true, au.witW);
        }
      }
    }
  }
  return { v: 1, sha, name, date, subject, nodes, links: prune(links), unknown };
}

// keep one link per kind of fact; drop a link another one dominates (same pair and marks, how and eff no higher)
function prune(links) {
  const er = e => e == null ? -1 : e;
  const groups = new Map();
  for (const l of links) push(groups, [l.u, l.v, l.kind, l.part, l.state, l.ref, l.viaThis, l.hier, l.direct, l.thinState, l.ww].join('|'), l);
  const out = [];
  for (const g of groups.values()) {
    const keep = [];
    for (const l of g) {
      if (keep.some(k => k.how <= l.how && er(k.eff) <= er(l.eff))) continue;
      for (let j = keep.length - 1; j >= 0; j--) if (l.how <= keep[j].how && er(l.eff) <= er(keep[j].eff)) keep.splice(j, 1);
      keep.push(l);
    }
    out.push(...keep);
  }
  return out;
}
var DONE
DONE
