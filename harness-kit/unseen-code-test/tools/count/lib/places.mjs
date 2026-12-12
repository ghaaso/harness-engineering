// Places of a file, and the places a change touched. No model: a parser and token comparison only.
// A place (the design's section 5): the own text of a definition, one part at a time:
//   face (signature), body, shape (class/interface/type/enum own text, a list's head), entry (one element of a list),
//   test (one it()/test() block), conf (one key of a non-code file), new, delete, rename, adapt.
// Own text = the definition's text minus its children's text. Imports are ignored (an accumulating list the design reduces).
import { createRequire } from 'node:module';
import path from 'node:path';
const require = createRequire(import.meta.url);
import { PKGS } from '../pkgs.mjs';
const ts = require(path.join(PKGS, 'typescript'));

export const TS_EXT = new Set(['.ts', '.tsx', '.mts', '.cts', '.js', '.jsx', '.mjs', '.cjs']);
export const PY_EXT = new Set(['.py', '.pyi']);
export const CONF_EXT = new Set(['.json', '.yml', '.yaml', '.toml', '.ini', '.cfg']);

const EXCLUDE = [
  /(^|\/)node_modules\//, /(^|\/)(dist|build|out|temp|\.git)\//, /\.min\.(js|css)$/, /(^|\/)(package-lock\.json|pnpm-lock\.yaml|yarn\.lock|poetry\.lock|uv\.lock|Cargo\.lock)$/,
  /(^|\/)__snapshots__\//, /\.snap$/, /(^|\/)(tests?|test)\/(data|fixtures?)\//, /(^|\/)(fixtures?|testdata|test-data)\//, /(^|\/)profiling\//,
  /(^|\/)(CHANGELOG|CHANGES|HISTORY)\b/i, /\.d\.ts$/,
];
export function fileClass(p) {
  if (EXCLUDE.some(r => r.test(p))) return null;
  const e = path.extname(p).toLowerCase();
  if (TS_EXT.has(e)) return 'ts';
  if (PY_EXT.has(e)) return 'py';
  if (CONF_EXT.has(e)) return 'conf';
  return null;
}
export function isTestPath(p) {
  return /(^|\/)(__tests__|tests?|spec|runtime[-_]tests)\//.test(p) || /(^|\/)test_[^/]*\.py$/.test(p) || /\.(test|spec)\.[cm]?[jt]sx?$/.test(p) || /(^|\/)conftest\.py$/.test(p);
}

// ---------- tokens ----------
const PYSTR = /^[rRbBuUfF]{1,2}$/;
export function tokenize(src) {
  const toks = [], ids = [];
  const n = src.length;
  let i = 0;
  while (i < n) {
    const c = src[i];
    if (c === ' ' || c === '\t' || c === '\n' || c === '\r' || c === '\\') { i++; continue; }
    if (c === '/' && src[i + 1] === '/') { while (i < n && src[i] !== '\n') i++; continue; }
    if (c === '/' && src[i + 1] === '*') { const j = src.indexOf('*/', i + 2); i = j < 0 ? n : j + 2; continue; }
    if (c === '#') { while (i < n && src[i] !== '\n') i++; continue; }
    if (c === '"' || c === "'" || c === '`') {
      const trip = (c !== '`') && src[i + 1] === c && src[i + 2] === c;
      let j = i + (trip ? 3 : 1), s = j;
      while (j < n) {
        if (src[j] === '\\') { j += 2; continue; }
        if (trip) { if (src[j] === c && src[j + 1] === c && src[j + 2] === c) break; }
        else if (src[j] === c) break;
        else if (c !== '`' && src[j] === '\n') break;
        j++;
      }
      toks.push('S' + src.slice(s, j));
      i = j + (trip ? 3 : 1);
      continue;
    }
    if (/[A-Za-z_$]/.test(c) || c > '\x7f') {
      let j = i + 1;
      while (j < n && (/[A-Za-z0-9_$]/.test(src[j]) || src[j] > '\x7f')) j++;
      const w = src.slice(i, j);
      if (PYSTR.test(w) && (src[j] === '"' || src[j] === "'")) { i = j; continue; } // string prefix: the string follows
      toks.push(w); ids.push(w); i = j; continue;
    }
    if (/[0-9]/.test(c)) { let j = i + 1; while (j < n && /[0-9A-Za-z_.]/.test(src[j])) j++; toks.push(src.slice(i, j)); i = j; continue; }
    if (c === ';') { i++; continue; }
    toks.push(c); i++;
  }
  const out = [];
  for (let k = 0; k < toks.length; k++) {
    if (toks[k] === ',' && (toks[k + 1] === ')' || toks[k + 1] === ']' || toks[k + 1] === '}')) continue;
    out.push(toks[k]);
  }
  return { toks: out, ids };
}

// ---------- shared helpers ----------
function lineStartsOf(text) {
  const a = [0];
  for (let i = 0; i < text.length; i++) if (text.charCodeAt(i) === 10) a.push(i + 1);
  return a;
}
export function lineOfOffset(ls, off) {
  let lo = 0, hi = ls.length - 1;
  while (lo < hi) { const m = (lo + hi + 1) >> 1; if (ls[m] <= off) lo = m; else hi = m - 1; }
  return lo; // 0-based
}
function subtract(ranges, holes) { // ranges, holes: [[s,e)] sorted/unsorted; returns pieces of ranges not in holes
  let out = ranges.map(r => [r[0], r[1]]);
  for (const h of holes) {
    const next = [];
    for (const r of out) {
      if (h[1] <= r[0] || h[0] >= r[1]) next.push(r);
      else { if (h[0] > r[0]) next.push([r[0], h[0]]); if (h[1] < r[1]) next.push([h[1], r[1]]); }
    }
    out = next;
  }
  return out;
}

// A Def: {key, kind ('func'|'class'|'type'|'var'|'list'|'entry'|'test'|'suite'|'module'), name, s, e (char range), parts:[{part,s,e}], children:[], nameOff}
function finishParse(lang, file, text, defs, imports) {
  const ls = lineStartsOf(text);
  const all = [];
  const byKey = new Map();
  const dedupe = new Map();
  const segs = [];
  const topRanges = [];
  function walk(d, depth) {
    // unique key
    let k = d.key, c = dedupe.get(k) || 0;
    dedupe.set(k, c + 1);
    if (c) d.key = k + '#' + (c + 1);
    all.push(d); byKey.set(d.key, d);
    const holes = d.children.map(ch => [ch.s, ch.e]);
    d.own = [];
    for (const p of d.parts) for (const r of subtract([[p.s, p.e]], holes)) d.own.push({ part: p.part, s: r[0], e: r[1] });
    for (const o of d.own) segs.push({ s: o.s, e: o.e, def: d, part: o.part });
    for (const ch of d.children) { ch.parent = d; walk(ch, depth + 1); }
  }
  const mod = { key: '<module>', kind: 'module', name: '<module>', s: 0, e: text.length, parts: [{ part: 'body', s: 0, e: text.length }], children: defs, nameOff: -1 };
  // module own text excludes imports
  const modHoles = defs.map(d => [d.s, d.e]).concat(imports.map(r => [r[0], r[1]]));
  all.length = 0;
  dedupe.set('<module>', 1); all.push(mod); byKey.set('<module>', mod);
  mod.own = subtract([[0, text.length]], modHoles).map(r => ({ part: 'body', s: r[0], e: r[1] }));
  for (const o of mod.own) segs.push({ s: o.s, e: o.e, def: mod, part: 'body' });
  for (const im of imports) segs.push({ s: im[0], e: im[1], def: null, part: 'import' });
  for (const d of defs) { d.parent = mod; walk(d, 1); }
  segs.sort((a, b) => a.s - b.s);
  const p = { lang, file, text, ls, defs: all, byKey, segs };
  return p;
}
export function ownerAt(parsed, off) { // the segment containing a character offset
  const segs = parsed.segs;
  let lo = 0, hi = segs.length - 1, best = -1;
  while (lo <= hi) { const m = (lo + hi) >> 1; if (segs[m].s <= off) { best = m; lo = m + 1; } else hi = m - 1; }
  // segments may be adjacent; search back a few for one that contains off
  for (let k = best; k >= 0 && k > best - 6; k--) if (segs[k].s <= off && off < segs[k].e) return segs[k];
  return null;
}
export function ownerOfLine(parsed, line0) { // owner by the first non-blank character of a (0-based) line
  const s = parsed.ls[line0], e = (parsed.ls[line0 + 1] ?? parsed.text.length);
  let o = s;
  while (o < e && (parsed.text[o] === ' ' || parsed.text[o] === '\t' || parsed.text[o] === '\r' || parsed.text[o] === '\n')) o++;
  if (o >= e) return null;
  return ownerAt(parsed, o);
}
export function partText(parsed, def, part) {
  let t = '';
  for (const o of def.own) if (o.part === part) t += parsed.text.slice(o.s, o.e) + '\n';
  return t;
}

// ---------- TypeScript / JavaScript ----------
const TEST_CALLEES = new Set(['describe', 'it', 'test', 'suite', 'context', 'bench']);
const SUITE = new Set(['describe', 'suite', 'context']);
function calleeBase(expr) {
  while (expr) {
    if (ts.isIdentifier(expr)) return expr.text;
    if (ts.isPropertyAccessExpression(expr)) expr = expr.expression;
    else if (ts.isCallExpression(expr)) expr = expr.expression;
    else return null;
  }
  return null;
}
function parseTS(file, text) {
  const ext = path.extname(file).toLowerCase();
  const kind = ext === '.tsx' ? ts.ScriptKind.TSX : ext === '.jsx' ? ts.ScriptKind.JSX : (ext === '.js' || ext === '.mjs' || ext === '.cjs') ? ts.ScriptKind.JS : ts.ScriptKind.TS;
  const sf = ts.createSourceFile(file, text, ts.ScriptTarget.Latest, true, kind);
  const defs = [], imports = [];
  const st = n => n.getStart(sf), en = n => n.getEnd();
  const nameOf = n => n.name ? (ts.isIdentifier(n.name) || ts.isStringLiteral(n.name) || ts.isNumericLiteral(n.name) ? n.name.text : n.name.getText(sf)) : null;
  const isFnInit = i => i && (ts.isArrowFunction(i) || ts.isFunctionExpression(i));
  function funcDef(node, key, nameNode, bodyNode, fnNode) {
    const s = st(node), e = en(node);
    const b = bodyNode ? st(bodyNode) : e;
    const d = { key, kind: 'func', name: nameNode ? nameNode.getText(sf) : key, s, e, children: [], nameOff: nameNode ? st(nameNode) : s,
      parts: bodyNode ? [{ part: 'face', s, e: b }, { part: 'body', s: b, e }] : [{ part: 'face', s, e }] };
    return d;
  }
  function listDef(node, key, nameNode, lit) {
    const s = st(node), e = en(node);
    const elems = ts.isArrayLiteralExpression(lit) ? lit.elements : lit.properties;
    const children = [];
    const seen = new Map();
    for (const el of elems) {
      let ek = ts.isArrayLiteralExpression(lit) ? el.getText(sf) : (el.name ? (el.name.getText(sf)) : el.getText(sf));
      ek = ek.replace(/\s+/g, ' ').slice(0, 40);
      // objects with an id-like property
      if (ts.isObjectLiteralExpression(el)) for (const pr of el.properties) if (pr.name && /^(id|name|key|path|type|kind)$/.test(pr.name.getText(sf)) && pr.initializer && (ts.isStringLiteral(pr.initializer) || ts.isIdentifier(pr.initializer))) { ek = pr.initializer.text; break; }
      let kk = `${key}[${ek}]`, c = seen.get(kk) || 0; seen.set(kk, c + 1); if (c) kk += '#' + (c + 1);
      children.push({ key: kk, kind: 'entry', name: ek, s: st(el), e: en(el), parts: [{ part: 'entry', s: st(el), e: en(el) }], children: [], nameOff: st(el) });
    }
    return { key, kind: 'list', name: nameNode.getText(sf), s, e, children, nameOff: st(nameNode), parts: [{ part: 'shape', s, e }] };
  }
  function visitClassMembers(cls, cname) {
    const out = [];
    for (const m of cls.members) {
      if (ts.isMethodDeclaration(m) || ts.isConstructorDeclaration(m) || ts.isGetAccessor(m) || ts.isSetAccessor(m)) {
        const nm = ts.isConstructorDeclaration(m) ? 'constructor' : nameOf(m);
        const pre = ts.isGetAccessor(m) ? 'get ' : ts.isSetAccessor(m) ? 'set ' : '';
        out.push(funcDef(m, `${cname}.${pre}${nm}`, m.name || m.getFirstToken(sf), m.body));
      } else if (ts.isPropertyDeclaration(m) && isFnInit(m.initializer)) {
        out.push(funcDef(m, `${cname}.${nameOf(m)}`, m.name, m.initializer.body));
        out[out.length - 1].s = st(m);
      }
    }
    return out;
  }
  function topLevel(stmts, prefix, ctx) {
    const out = [];
    for (const n of stmts) {
      if (ts.isImportDeclaration(n) || ts.isImportEqualsDeclaration(n) || (ts.isExportDeclaration(n) && (n.moduleSpecifier || !n.exportClause || ts.isNamedExports(n.exportClause)))) { imports.push([st(n), en(n)]); continue; }
      if (ts.isFunctionDeclaration(n) && n.name) out.push(funcDef(n, prefix + n.name.text, n.name, n.body));
      else if (ts.isClassDeclaration(n) || ts.isClassExpression(n)) {
        const cname = prefix + (n.name ? n.name.text : '<anon>');
        const d = { key: cname, kind: 'class', name: n.name ? n.name.text : '<anon>', s: st(n), e: en(n), parts: [{ part: 'shape', s: st(n), e: en(n) }], nameOff: n.name ? st(n.name) : st(n) };
        d.children = visitClassMembers(n, cname);
        out.push(d);
      } else if (ts.isInterfaceDeclaration(n) || ts.isTypeAliasDeclaration(n) || ts.isEnumDeclaration(n)) {
        out.push({ key: prefix + n.name.text, kind: 'type', name: n.name.text, s: st(n), e: en(n), parts: [{ part: 'shape', s: st(n), e: en(n) }], children: [], nameOff: st(n.name) });
      } else if (ts.isModuleDeclaration(n) && n.body && ts.isModuleBlock(n.body)) {
        const inner = topLevel(n.body.statements, prefix + n.name.getText(sf) + '.', ctx);
        out.push(...inner);
      } else if (ts.isVariableStatement(n)) {
        for (const decl of n.declarationList.declarations) {
          if (!ts.isIdentifier(decl.name)) continue;
          const nm = prefix + decl.name.text;
          const init = decl.initializer;
          const multi = lineOfOffset(ls0, st(n)) !== lineOfOffset(ls0, en(n));
          if (isFnInit(init)) { const d = funcDef(n.declarationList.declarations.length === 1 ? n : decl, nm, decl.name, init.body); d.s = st(n.declarationList.declarations.length === 1 ? n : decl); d.parts = init.body ? [{ part: 'face', s: d.s, e: st(init.body) }, { part: 'body', s: st(init.body), e: d.e }] : [{ part: 'face', s: d.s, e: d.e }]; out.push(d); }
          else if (init && (ts.isArrayLiteralExpression(init) || ts.isObjectLiteralExpression(init)) && multi && (ts.isArrayLiteralExpression(init) ? init.elements.length : init.properties.length) >= 2) out.push(listDef(n, nm, decl.name, init));
          else out.push({ key: nm, kind: 'var', name: decl.name.text, s: st(n), e: en(n), parts: [{ part: 'body', s: st(n), e: en(n) }], children: [], nameOff: st(decl.name) });
        }
      } else if (ts.isExpressionStatement(n) && ts.isCallExpression(n.expression)) {
        const base = calleeBase(n.expression.expression);
        if (base && TEST_CALLEES.has(base)) {
          const a0 = n.expression.arguments[0];
          const title = a0 && (ts.isStringLiteralLike(a0) ? a0.text : a0.getText(sf)).slice(0, 60);
          const cb = n.expression.arguments.find(a => ts.isArrowFunction(a) || ts.isFunctionExpression(a));
          const key = prefix + (SUITE.has(base) ? 'suite ' : 'test ') + title;
          const d = { key, kind: SUITE.has(base) ? 'suite' : 'test', name: title, s: st(n), e: en(n), parts: [{ part: SUITE.has(base) ? 'body' : 'test', s: st(n), e: en(n) }], children: [], nameOff: st(n) };
          if (SUITE.has(base) && cb && cb.body && ts.isBlock(cb.body)) d.children = topLevel(cb.body.statements, key + ' > ', ctx);
          out.push(d);
        }
      }
    }
    return out;
  }
  const ls0 = lineStartsOf(text);
  const defsTop = topLevel(sf.statements, '', {});
  return finishParse('ts', file, text, defsTop, imports);
}

// ---------- Python ----------
function pyLogicalLines(text) {
  const lines = []; // {s, e, indent, first, hdr}
  const n = text.length;
  let i = 0, ln = 0;
  while (i < n) {
    // start of a physical line at depth 0, outside strings
    let j = i, indent = 0;
    while (j < n && (text[j] === ' ' || text[j] === '\t')) { indent += text[j] === '\t' ? 8 : 1; j++; }
    if (j >= n) break;
    if (text[j] === '\n' || text[j] === '\r') { i = text.indexOf('\n', j); i = i < 0 ? n : i + 1; continue; }
    if (text[j] === '#') { i = text.indexOf('\n', j); i = i < 0 ? n : i + 1; continue; }
    const start = i, stmtStart = j;
    let depth = 0, k = j, endLine = false;
    let lastSig = j;
    let commas = [];
    while (k < n && !endLine) {
      const c = text[k];
      if (c === '#') { while (k < n && text[k] !== '\n') k++; continue; }
      if (c === '"' || c === "'") {
        const trip = text[k + 1] === c && text[k + 2] === c;
        let m = k + (trip ? 3 : 1);
        while (m < n) {
          if (text[m] === '\\') { m += 2; continue; }
          if (trip) { if (text[m] === c && text[m + 1] === c && text[m + 2] === c) { m += 3; break; } }
          else if (text[m] === c) { m++; break; }
          else if (text[m] === '\n') break;
          m++;
        }
        k = m; lastSig = k; continue;
      }
      if (c === '(' || c === '[' || c === '{') depth++;
      else if (c === ')' || c === ']' || c === '}') depth = Math.max(0, depth - 1);
      else if (c === '\\' && (text[k + 1] === '\n' || (text[k + 1] === '\r' && text[k + 2] === '\n'))) { k += 2; continue; }
      else if (c === '\n') { if (depth === 0) { endLine = true; break; } }
      if (c !== ' ' && c !== '\t' && c !== '\r' && c !== '\n') lastSig = k + 1;
      k++;
    }
    const end = lastSig;
    lines.push({ s: stmtStart, e: end, indent, text: text.slice(stmtStart, end), lineStart: start });
    i = k < n ? k + 1 : n;
  }
  return lines;
}
const PY_COMPOUND = /^(if|elif|else|try|except|finally|with|for|while|match|case)\b/;
function parsePy(file, text) {
  const L = pyLogicalLines(text);
  const defs = [], imports = [];
  function blockEnd(idx, indent) { // index after the last logical line belonging to the block opened at L[idx]
    let k = idx + 1;
    while (k < L.length && L[k].indent > indent) k++;
    return k;
  }
  function headerEnd(line) { // offset just after the colon that closes a def/class/compound header (depth 0)
    const t = line.text; let depth = 0;
    for (let q = 0; q < t.length; q++) {
      const c = t[q];
      if (c === '"' || c === "'") { const trip = t[q + 1] === c && t[q + 2] === c; let m = q + (trip ? 3 : 1); while (m < t.length) { if (t[m] === '\\') { m += 2; continue; } if (trip ? (t[m] === c && t[m + 1] === c && t[m + 2] === c) : t[m] === c) { m += trip ? 3 : 1; break; } m++; } q = m - 1; continue; }
      if (c === '(' || c === '[' || c === '{') depth++;
      else if (c === ')' || c === ']' || c === '}') depth--;
      else if (c === ':' && depth === 0) return line.s + q + 1;
    }
    return line.e;
  }
  function listChildren(line, key) { // entries of a multi-line list/dict assigned at module level
    const t = line.text; const m = /^([A-Za-z_]\w*)\s*(?::[^=]+)?=\s*([\[\{\(])/.exec(t);
    if (!m) return null;
    const open = m[0].length - 1; const base = line.s;
    let depth = 0, elemStart = -1; const elems = [];
    for (let q = open; q < t.length; q++) {
      const c = t[q];
      if (c === '"' || c === "'") { const trip = t[q + 1] === c && t[q + 2] === c; let mm = q + (trip ? 3 : 1); while (mm < t.length) { if (t[mm] === '\\') { mm += 2; continue; } if (trip ? (t[mm] === c && t[mm + 1] === c && t[mm + 2] === c) : t[mm] === c) { mm += trip ? 3 : 1; break; } mm++; } if (elemStart < 0 && depth === 1) elemStart = q; q = mm - 1; continue; }
      if (c === '#') { while (q < t.length && t[q] !== '\n') q++; continue; }
      if (c === '(' || c === '[' || c === '{') { depth++; if (depth === 2 && elemStart < 0) elemStart = q; continue; }
      if (c === ')' || c === ']' || c === '}') { depth--; if (depth === 0) { if (elemStart >= 0) elems.push([elemStart, q]); break; } continue; }
      if (depth === 1) { if (c === ',') { if (elemStart >= 0) { elems.push([elemStart, q]); elemStart = -1; } } else if (elemStart < 0 && !/\s/.test(c)) elemStart = q; }
    }
    return { name: m[1], elems: elems.map(([a, b]) => [base + a, base + b]) };
  }
  function scan(a, b, prefix, inClass) {
    const out = [];
    let k = a;
    while (k < b) {
      const ln = L[k];
      const t = ln.text;
      if (/^(import|from)\s/.test(t) && /^(import\s+[\w.]|from\s+[\w.]+\s+import\b)/.test(t)) { imports.push([ln.s, ln.e]); k++; continue; }
      // decorators
      let decStart = ln.s, kk = k;
      if (t.startsWith('@')) {
        while (kk < b && L[kk].text.startsWith('@')) kk++;
        if (kk >= b) { k = kk; continue; }
      }
      const dl = L[kk];
      const m = /^(?:async\s+)?def\s+([A-Za-z_]\w*)/.exec(dl.text) || null;
      const mc = /^class\s+([A-Za-z_]\w*)/.exec(dl.text) || null;
      if (m || mc) {
        const end = blockEnd(kk, dl.indent);
        const e = L[end - 1].e;
        const nm = (m || mc)[1];
        const key = prefix + nm;
        const hdrEnd = headerEnd(dl);
        const nameOff = dl.s + dl.text.indexOf(nm, m ? 3 : 5);
        if (m) {
          out.push({ key, kind: 'func', name: nm, s: decStart, e, children: [], nameOff, parts: [{ part: 'face', s: decStart, e: hdrEnd }, { part: 'body', s: hdrEnd, e }] });
        } else {
          const d = { key, kind: 'class', name: nm, s: decStart, e, nameOff, parts: [{ part: 'shape', s: decStart, e }], children: [] };
          d.children = scan(kk + 1, end, key + '.', true);
          out.push(d);
        }
        k = end; continue;
      }
      if (PY_COMPOUND.test(t) && /:\s*(#.*)?$/.test(t.replace(/\s+$/, '')) ) {
        // descend into compound statements at module/class level to find definitions
        const end = blockEnd(k, ln.indent);
        out.push(...scan(k + 1, end, prefix, inClass));
        k = k + 1; // header stays in own text; block lines handled recursively, skip them here
        k = end; continue;
      }
      if (prefix === '' || inClass === false) {
        const lc = (ln.indent === 0 && /\n/.test(t)) ? listChildren(ln, null) : null;
        if (lc && lc.elems.length >= 2 && ln.indent === 0) {
          const key = prefix + lc.name; const seen = new Map();
          const children = lc.elems.map(([x, y]) => { let ek = text.slice(x, y).replace(/\s+/g, ' ').slice(0, 40); let kk2 = `${key}[${ek}]`, c = seen.get(kk2) || 0; seen.set(kk2, c + 1); if (c) kk2 += '#' + (c + 1); return { key: kk2, kind: 'entry', name: ek, s: x, e: y, parts: [{ part: 'entry', s: x, e: y }], children: [], nameOff: x }; });
          out.push({ key, kind: 'list', name: lc.name, s: ln.s, e: ln.e, children, nameOff: ln.s, parts: [{ part: 'shape', s: ln.s, e: ln.e }] });
        } else if (ln.indent === 0) {
          const am = /^([A-Za-z_]\w*)\s*(?::[^=]+)?=[^=]/.exec(t);
          if (am) out.push({ key: prefix + am[1], kind: 'var', name: am[1], s: ln.s, e: ln.e, children: [], nameOff: ln.s, parts: [{ part: 'body', s: ln.s, e: ln.e }] });
        }
      }
      k++;
    }
    return out;
  }
  const top = scan(0, L.length, '', false);
  return finishParse('py', file, text, top, imports);
}

export function parseFile(file, text, cls) {
  try {
    if (cls === 'ts') return parseTS(file, text);
    if (cls === 'py') return parsePy(file, text);
  } catch (e) { return { error: String(e && e.message || e), file, lang: cls }; }
  return null;
}

// ---------- the places a change touched ----------
function normOf(parsed, def, part) {
  return tokenize(partText(parsed, def, part)).toks;
}
const KIND_OF_PART = { face: 'face', body: 'body', shape: 'shape', entry: 'entry', test: 'test' };

// hunks: [{os, oc, ns, nc, rem:[lines], add:[lines]}] (1-based starts, -U0 convention)
export function filePlaces(file, oldFile, oldText, newText, hunks, cls) {
  const places = [];
  if (cls === 'conf') return confPlaces(file, oldFile, oldText, newText, hunks);
  const oldP = oldText == null ? null : parseFile(oldFile, oldText, cls);
  const newP = newText == null ? null : parseFile(file, newText, cls);
  if ((oldP && oldP.error) || (newP && newP.error)) return { places: [], oldP, newP, error: (oldP && oldP.error) || (newP && newP.error) };
  const oldD = oldP ? oldP.byKey : new Map(), newD = newP ? newP.byKey : new Map();
  const keys = new Set([...oldD.keys(), ...newD.keys()]);
  const idx = new Map();
  const mk = (key, kind, part) => {
    const id = `${file}::${key}|${kind}`;
    let pl = idx.get(id);
    if (!pl) { pl = { id, file, oldFile, key, kind, part, add: 0, rem: 0, oldIds: null, newIds: null, name: null, nameOld: null, nameNew: null, defKind: null }; idx.set(id, pl); places.push(pl); }
    return pl;
  };
  for (const key of keys) {
    const od = oldD.get(key), nd = newD.get(key);
    if (od && !nd) { const pl = mk(key, 'delete', 'all'); pl.nameOld = od.name; pl.defKind = od.kind; pl.oldText = od.own.map(o => oldP.text.slice(o.s, o.e)).join('\n'); }
    else if (!od && nd) { const pl = mk(key, 'new', 'all'); pl.nameNew = nd.name; pl.defKind = nd.kind; pl.newText = nd.own.map(o => newP.text.slice(o.s, o.e)).join('\n'); }
    else {
      const parts = new Set([...od.own.map(o => o.part), ...nd.own.map(o => o.part)]);
      for (const part of parts) {
        const a = normOf(oldP, od, part), b = normOf(newP, nd, part);
        if (a.length === b.length && a.every((x, i) => x === b[i])) continue;
        const kind = od.kind === 'module' ? 'body' : (KIND_OF_PART[part] || part);
        const pl = mk(key, kind, part);
        pl.defKind = nd.kind; pl.nameOld = od.name; pl.nameNew = nd.name;
        pl.oldText = partText(oldP, od, part); pl.newText = partText(newP, nd, part);
      }
    }
  }
  // line attribution
  const lineOwner = (P, line1) => { if (!P) return null; const sg = ownerOfLine(P, line1 - 1); return sg && sg.def ? sg : null; };
  for (const h of hunks) {
    for (let i = 0; i < h.oc; i++) {
      const sg = lineOwner(oldP, h.os + i); if (!sg) continue;
      const pl = findPlace(idx, file, sg.def.key, sg.part); if (pl) pl.rem++;
    }
    for (let i = 0; i < h.nc; i++) {
      const sg = lineOwner(newP, h.ns + i); if (!sg) continue;
      const pl = findPlace(idx, file, sg.def.key, sg.part); if (pl) pl.add++;
    }
  }
  return { places, oldP, newP };
}
function findPlace(idx, file, key, part) {
  for (const k of ['new', 'delete', KIND_OF_PART[part], 'body']) { const pl = idx.get(`${file}::${key}|${k}`); if (pl) return pl; }
  return null;
}

// conf: one place per changed key
function confChains(text, ext) {
  const lines = text.split('\n');
  const chains = new Array(lines.length).fill('');
  const stack = [];
  let section = '';
  for (let i = 0; i < lines.length; i++) {
    const l = lines[i];
    if (/^\s*(#|\/\/|;)/.test(l) || !l.trim()) { chains[i] = null; continue; }
    if (ext === '.toml' || ext === '.ini' || ext === '.cfg') { const m = /^\s*\[+([^\]]+)\]+/.exec(l); if (m) { section = m[1].trim(); stack.length = 0; chains[i] = section; continue; } }
    const ind = l.search(/\S/);
    const km = /^\s*(?:-\s+)?"?([A-Za-z0-9_.@\/\-$: ]+?)"?\s*[:=]/.exec(l);
    while (stack.length && stack[stack.length - 1].ind >= ind) stack.pop();
    if (km) { stack.push({ ind, key: km[1].trim() }); }
    const chain = [section, ...stack.map(x => x.key)].filter(Boolean).slice(0, 3).join('.');
    chains[i] = chain || '(root)';
  }
  return { lines, chains };
}
function confPlaces(file, oldFile, oldText, newText, hunks) {
  const ext = path.extname(file).toLowerCase();
  const o = oldText != null ? confChains(oldText, ext) : null, n = newText != null ? confChains(newText, ext) : null;
  const byKey = new Map();
  const norm = s => s.trim().replace(/,$/, '').replace(/\s+/g, ' ');
  const get = k => { let v = byKey.get(k); if (!v) { v = { rem: [], add: [] }; byKey.set(k, v); } return v; };
  for (const h of hunks) {
    for (let i = 0; i < h.oc; i++) { const c = o && o.chains[h.os + i - 1]; if (c != null && o) get(c).rem.push(norm(o.lines[h.os + i - 1])); }
    for (let i = 0; i < h.nc; i++) { const c = n && n.chains[h.ns + i - 1]; if (c != null && n) get(c).add.push(norm(n.lines[h.ns + i - 1])); }
  }
  const places = [];
  for (const [k, v] of byKey) {
    if (v.rem.length === v.add.length && v.rem.slice().sort().join('\n') === v.add.slice().sort().join('\n')) continue;
    const kind = oldText == null ? 'new' : newText == null ? 'delete' : 'conf';
    places.push({ id: `${file}::${k}|conf`, file, oldFile, key: k, kind: 'conf', part: 'conf', add: v.add.length, rem: v.rem.length, defKind: 'conf', nameOld: k.split('.').pop(), nameNew: k.split('.').pop(), oldText: v.rem.join('\n'), newText: v.add.join('\n') });
  }
  return { places, oldP: null, newP: null };
}

// ---------- renames and adaptations ----------
// A deleted and a new definition whose text is equal after one name substitution are one place of kind 'rename'.
// A place whose text is equal after the change's substitutions is 'adapt'.
export function applyRenames(places) {
  const dels = places.filter(p => p.kind === 'delete'), news = places.filter(p => p.kind === 'new');
  const mapping = new Map();
  const used = new Set();
  const sig = (t, nm) => tokenize(t || '').toks.map(x => x === nm ? '\u0001' : x).join(' ');
  const newBy = new Map();
  for (const nw of news) { const s = sig(nw.newText, nw.nameNew); const a = newBy.get(s) || []; a.push(nw); newBy.set(s, a); }
  for (const d of dels) {
    const s = sig(d.oldText, d.nameOld);
    const cand = (newBy.get(s) || []).find(nw => !used.has(nw.id) && nw.defKind === d.defKind);
    if (cand && tokenize(d.oldText || '').toks.length >= 3) {
      used.add(cand.id);
      d.kind = 'rename'; d.renameTo = cand.id; d.add = cand.add; d.newText = cand.newText; d.nameNew = cand.nameNew; d.newFile = cand.file; d.newKey = cand.key;
      cand.merged = true;
      if (d.nameOld !== cand.nameNew) mapping.set(d.nameOld, cand.nameNew);
    }
  }
  const kept = places.filter(p => !p.merged);
  // adapt: a body/face/shape/entry place that differs only by renamed identifiers
  if (mapping.size) {
    for (const p of kept) {
      if (['body', 'face', 'shape', 'entry', 'test'].includes(p.kind) && p.oldText != null && p.newText != null) {
        const a = tokenize(p.oldText).toks.map(x => mapping.has(x) ? mapping.get(x) : x), b = tokenize(p.newText).toks;
        if (a.length === b.length && a.every((x, i) => x === b[i])) p.kind = 'adapt';
      }
    }
  }
  return { places: kept, mapping };
}
var DONE
DONE
