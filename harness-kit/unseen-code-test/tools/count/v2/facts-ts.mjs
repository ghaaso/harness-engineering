// Facts of one TypeScript or JavaScript file at one state: format F1 of the recount's build brief (harness repository,
// research-tree/build/briefs/KIT-RECOUNT-BUILD.md, section 4). Syntax only: the compiler's parser, no type checker.
// Definitions, keys, parts and owners are those of lib/places.mjs (parseFile, ownerAt), so the recount stays comparable
// with the first count place for place. No model writes or judges anything here.
//
//   factsOf(file, text, occs, syms) -> F1
//     occs: the indexer's list for this file, [[startLine, startCol, endLine, endCol, symId, roles], ...] or null
//     syms: the symbol table the symIds index (array or object)
//   checkInvariants(file, text, occs, syms, facts?) -> the two invariants of section 4, counted, exceptions by construct
//   CLI: node scripts/v2/facts-ts.mjs --check <run name> <number of changes> [codebase dir]
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import { parseFile, ownerAt, fileClass } from '../lib/places.mjs';
import { symKind } from '../lib/scip.mjs';
const require = createRequire(import.meta.url);
import { PKGS } from '../pkgs.mjs';
const ts = require(path.join(PKGS, 'typescript'));
const SK = ts.SyntaxKind;

const THIS = { k: 'this' }, FRESH = { k: 'fresh' }, OTHER = { k: 'other' }, CALL = { k: 'call' };
const MAX_MEMBER_DEPTH = 3;

function scriptKindOf(file) {
  const ext = path.extname(file).toLowerCase();
  return ext === '.tsx' ? ts.ScriptKind.TSX : ext === '.jsx' ? ts.ScriptKind.JSX : (ext === '.js' || ext === '.mjs' || ext === '.cjs') ? ts.ScriptKind.JS : ts.ScriptKind.TS;
}
const isJsFile = file => /\.(js|jsx|mjs|cjs)$/i.test(file);

const isFnLike = n => !!n && (ts.isFunctionDeclaration(n) || ts.isFunctionExpression(n) || ts.isArrowFunction(n) || ts.isMethodDeclaration(n) || ts.isConstructorDeclaration(n) || ts.isGetAccessorDeclaration(n) || ts.isSetAccessorDeclaration(n));
const isFnInit = n => !!n && (ts.isArrowFunction(n) || ts.isFunctionExpression(n));
const isStrKey = e => !!e && (ts.isStringLiteral(e) || ts.isNoSubstitutionTemplateLiteral(e));
const isLitEA = n => ts.isElementAccessExpression(n) && isStrKey(n.argumentExpression);
const isMemberAccess = n => ts.isPropertyAccessExpression(n) || isLitEA(n);
const memberNameNode = n => ts.isPropertyAccessExpression(n) ? n.name : n.argumentExpression;
const isAssignOp = k => k >= SK.FirstAssignment && k <= SK.LastAssignment;
const LOGICAL_ASSIGN = new Set([SK.BarBarEqualsToken, SK.AmpersandAmpersandEqualsToken, SK.QuestionQuestionEqualsToken]);
const LOGICAL_OP = new Set([SK.BarBarToken, SK.AmpersandAmpersandToken, SK.QuestionQuestionToken]);
const BLOCK_SCOPED = ts.NodeFlags.Let | ts.NodeFlags.Const | (ts.NodeFlags.Using || 0);
const isPassThrough = n => ts.isParenthesizedExpression(n) || ts.isNonNullExpression(n) || ts.isAsExpression(n) || ts.isSatisfiesExpression(n) || ts.isTypeAssertionExpression(n);

function skipOuter(n) { // climb through parentheses, `!`, `as`, `satisfies`, `<T>` while n is their operand
  while (n.parent && isPassThrough(n.parent) && n.parent.expression === n) n = n.parent;
  return n;
}
function skipInner(e) {
  while (e && isPassThrough(e)) e = e.expression;
  return e;
}
function propNameText(nm) {
  if (!nm) return null;
  if (ts.isIdentifier(nm) || ts.isPrivateIdentifier(nm)) return nm.text;
  if (ts.isStringLiteral(nm) || ts.isNumericLiteral(nm) || ts.isNoSubstitutionTemplateLiteral(nm)) return nm.text;
  return null;
}
function cutDen(d, n) {
  if (!d || d.k !== 'member') return d;
  if (n === 0) return OTHER;
  return { ...d, of: cutDen(d.of, n - 1) };
}
function memberDen(name, sym, of) {
  if (name == null) return OTHER;
  return cutDen({ k: 'member', name, sym: sym ?? null, of: of || OTHER }, MAX_MEMBER_DEPTH);
}
const denKey = d => JSON.stringify(d);
// one den for an expression that may denote several: a fresh value is masked (nothing outside sees writes to it), so
// it drops out when another remains; two different others give {k:"other"}
function oneDen(ds) {
  const r = ds.filter(d => d.k !== "fresh");
  if (!r.length) return ds.length ? FRESH : OTHER;
  return r.every(d => denKey(d) === denKey(r[0])) ? r[0] : OTHER;
}
function pushDens(arr, dens) { for (const d of dens) if (!arr.some(x => denKey(x) === denKey(d))) arr.push(d); }

// a scip symbol that names a member of something (more than one descriptor after the file part)
function propLikeSym(sym) {
  if (!sym || sym.startsWith('local ')) return false;
  const tail = sym.slice(sym.lastIndexOf('`') + 1).replace(/^\//, '');
  return /[#.(]./.test(tail.replace(/\.$/, '').replace(/\(\)$/, ''));
}

export function factsOf(file, text, occs, syms) {
  const P = parseFile(file, text, 'ts');
  if (!P || P.error) return { v: 1, file, lang: 'ts', parseErrors: 1, error: P ? P.error : 'no parse', defs: {}, uses: [], locals: {} };
  const js = isJsFile(file);
  const sf = ts.createSourceFile(file, text, ts.ScriptTarget.Latest, true, scriptKindOf(file));
  const st = n => n.getStart(sf);
  const owner = off => { const sg = ownerAt(P, off); return sg && sg.def ? sg : null; };

  // ---------- occurrences by range ----------
  const occAt = new Map(); // "off:end" -> [{sym, roles}]
  if (occs) for (const o of occs) {
    const [sl, sc, el, ec, sid, roles] = o;
    if (P.ls[sl] == null || P.ls[el] == null) continue;
    const off = P.ls[sl] + sc, end = P.ls[el] + ec;
    const sym = syms[sid];
    if (sym == null) continue;
    const k = off + ':' + end;
    let a = occAt.get(k); if (!a) occAt.set(k, a = []);
    const prev = a.find(x => x.sym === sym);
    if (prev) prev.roles |= roles; else a.push({ sym, roles });
  }

  // ---------- one walk: scopes, def nodes, name nodes, subscript stores ----------
  const scopes = new Map();     // scope node -> Map(name -> binding)
  const bindings = [];
  const defNodeIdx = new Map(); // "s:e" -> [node]
  const names = [];             // [{node, inDoc}]
  const mutBase = new Map();    // base node of a subscript store -> store
  const pseudo = [];            // subscript stores whose base is not a name: [{node, store}]
  const declare = (scope, nameNode, info) => {
    if (!scope || !nameNode || !(ts.isIdentifier(nameNode))) return;
    let m = scopes.get(scope); if (!m) scopes.set(scope, m = new Map());
    const b = { name: nameNode.text, nameNode, ...info };
    m.set(b.name, b); bindings.push(b);
  };
  const nearestBlock = n => { for (let p = n; p; p = p.parent) if (ts.isBlock(p) || ts.isSourceFile(p) || ts.isModuleBlock(p) || ts.isCaseBlock(p) || isFnLike(p) || ts.isForStatement(p) || ts.isForInStatement(p) || ts.isForOfStatement(p) || ts.isClassStaticBlockDeclaration(p)) return p; return sf; };
  const nearestFn = n => { for (let p = n; p; p = p.parent) if (ts.isSourceFile(p) || ts.isModuleBlock(p) || isFnLike(p) || ts.isClassStaticBlockDeclaration(p)) return p; return sf; };
  function bindNames(nameNode, cb, be = null) {
    if (ts.isIdentifier(nameNode)) cb(nameNode, be);
    else if (ts.isObjectBindingPattern(nameNode) || ts.isArrayBindingPattern(nameNode)) for (const el of nameNode.elements) if (ts.isBindingElement(el)) bindNames(el.name, cb, el);
  }
  const paramIndex = prm => { const ps = prm.parent.parameters.filter(x => !isThisParam(x)); return ps.indexOf(prm); };
  function registerDecl(n) {
    if (ts.isVariableDeclaration(n)) {
      if (ts.isCatchClause(n.parent)) { bindNames(n.name, (id, be) => declare(n.parent, id, { kind: 'catch', decl: n, be })); return; }
      const list = n.parent;
      const blockScoped = !!(list.flags & BLOCK_SCOPED);
      const lp = list.parent;
      const forLike = lp && (ts.isForStatement(lp) || ts.isForInStatement(lp) || ts.isForOfStatement(lp));
      const scope = blockScoped ? (forLike ? lp : nearestBlock(lp)) : nearestFn(lp);
      bindNames(n.name, (id, be) => declare(scope, id, { kind: 'var', decl: n, be }));
    } else if (ts.isParameter(n)) {
      if (isThisParam(n)) return;
      bindNames(n.name, (id, be) => declare(n.parent, id, { kind: 'param', decl: n, be, fn: n.parent, direct: !be, i: paramIndex(n) }));
    } else if (ts.isFunctionDeclaration(n) && n.name) declare(nearestBlock(n.parent), n.name, { kind: 'func', decl: n });
    else if (ts.isFunctionExpression(n) && n.name) declare(n, n.name, { kind: 'func', decl: n });
    else if (ts.isClassDeclaration(n) && n.name) declare(nearestBlock(n.parent), n.name, { kind: 'class', decl: n });
    else if (ts.isClassExpression(n) && n.name) declare(n, n.name, { kind: 'class', decl: n });
    else if ((ts.isEnumDeclaration(n) || ts.isModuleDeclaration(n)) && n.name && ts.isIdentifier(n.name)) declare(nearestBlock(n.parent), n.name, { kind: 'enum', decl: n });
    else if ((ts.isImportClause(n) || ts.isNamespaceImport(n) || ts.isImportSpecifier(n) || ts.isImportEqualsDeclaration(n)) && n.name) declare(sf, n.name, { kind: 'import', decl: n });
  }
  const DEF_NODE = n => ts.isFunctionDeclaration(n) || ts.isMethodDeclaration(n) || ts.isConstructorDeclaration(n) || ts.isGetAccessorDeclaration(n) || ts.isSetAccessorDeclaration(n) || ts.isPropertyDeclaration(n) || ts.isVariableStatement(n) || ts.isVariableDeclaration(n) || ts.isClassDeclaration(n) || ts.isClassExpression(n) || ts.isInterfaceDeclaration(n) || ts.isTypeAliasDeclaration(n) || ts.isEnumDeclaration(n) || ts.isExpressionStatement(n) || (n.parent && (ts.isArrayLiteralExpression(n.parent) || ts.isObjectLiteralExpression(n.parent)));
  function isNameLiteral(n) {
    const p = n.parent;
    if (!p) return false;
    if (ts.isStringLiteral(n) || ts.isNoSubstitutionTemplateLiteral(n)) { if (ts.isElementAccessExpression(p) && p.argumentExpression === n) return true; }
    if (ts.isStringLiteral(n) || ts.isNumericLiteral(n) || ts.isNoSubstitutionTemplateLiteral(n)) {
      if (p.name === n && (ts.isPropertyAssignment(p) || ts.isPropertyDeclaration(p) || ts.isMethodDeclaration(p) || ts.isPropertySignature(p) || ts.isMethodSignature(p) || ts.isEnumMember(p) || ts.isGetAccessorDeclaration(p) || ts.isSetAccessorDeclaration(p))) return true;
      if (ts.isBindingElement(p) && p.propertyName === n) return true;
    }
    return false;
  }
  function noteSubscriptStore(ea) { // ea: an element access with a computed key; if it is written, record its base
    const outer = skipOuter(ea);
    const t = assignTarget(outer);
    if (!t) return;
    let b = skipInner(ea.expression);
    while (b && ts.isElementAccessExpression(b) && !isStrKey(b.argumentExpression)) b = skipInner(b.expression);
    const store = t.store === 'del' ? 'del' : t.store === 'destructure' || t.store === 'loopvar' ? t.store : 'subscript';
    if (b && (ts.isIdentifier(b) || ts.isPrivateIdentifier(b) || isMemberAccess(b))) mutBase.set(b, store);
    else if (b) pseudo.push({ node: b, store });
  }
  function visit(n, inDoc) {
    if (!inDoc) {
      registerDecl(n);
      if (DEF_NODE(n)) { const k = st(n) + ':' + n.end; let a = defNodeIdx.get(k); if (!a) defNodeIdx.set(k, a = []); a.push(n); }
      if (ts.isElementAccessExpression(n) && !isStrKey(n.argumentExpression)) noteSubscriptStore(n);
      if (ts.isConstructorDeclaration(n)) { const kw = n.getChildren(sf).find(c => c.kind === SK.ConstructorKeyword); if (kw) names.push({ node: kw, inDoc: false }); }
    }
    if (ts.isIdentifier(n) || ts.isPrivateIdentifier(n) || (!inDoc && isNameLiteral(n))) names.push({ node: n, inDoc });
    if (INCLUDE_JSDOC && n.jsDoc) for (const d of n.jsDoc) visit(d, true);
    ts.forEachChild(n, c => visit(c, inDoc));
  }
  visit(sf, false);

  // ---------- which definition owns which function, and the reverse ----------
  const defs = P.defs;
  const defInfo = new Map(); // key -> {d, node, fn, decl}
  for (const d of defs) {
    if (d.kind === 'module') { defInfo.set(d.key, { d, node: sf, fn: null, decl: null }); continue; }
    const cands = defNodeIdx.get(d.s + ':' + d.e) || [];
    let node = null, fn = null, decl = null;
    const declByName = () => {
      for (const c of cands) {
        const ds = ts.isVariableStatement(c) ? c.declarationList.declarations : ts.isVariableDeclaration(c) ? [c] : [];
        for (const x of ds) if (st(x.name) === d.nameOff) return x;
      }
      return null;
    };
    if (d.kind === 'func') {
      node = cands.find(c => ts.isMethodDeclaration(c) || ts.isConstructorDeclaration(c) || ts.isGetAccessorDeclaration(c) || ts.isSetAccessorDeclaration(c) || ts.isFunctionDeclaration(c) || ts.isPropertyDeclaration(c)) || null;
      if (node) fn = ts.isPropertyDeclaration(node) ? node.initializer : node;
      else { decl = declByName(); if (decl) { node = decl; fn = decl.initializer; } }
    } else if (d.kind === 'class') node = cands.find(c => ts.isClassDeclaration(c) || ts.isClassExpression(c)) || null;
    else if (d.kind === 'type') node = cands.find(c => ts.isInterfaceDeclaration(c) || ts.isTypeAliasDeclaration(c) || ts.isEnumDeclaration(c)) || null;
    else if (d.kind === 'var' || d.kind === 'list') { decl = declByName(); node = decl; }
    else if (d.kind === 'entry') node = cands.find(c => c.parent && (ts.isArrayLiteralExpression(c.parent) || ts.isObjectLiteralExpression(c.parent))) || null;
    else if (d.kind === 'test' || d.kind === 'suite') node = cands.find(c => ts.isExpressionStatement(c)) || null;
    if (fn && !isFnLike(fn)) fn = null;
    defInfo.set(d.key, { d, node, fn, decl });
  }
  const fnOwner = new Map(); // function node -> def key
  for (const [k, v] of defInfo) if (v.fn) fnOwner.set(v.fn, k);
  const ownFnOf = key => { const v = defInfo.get(key); return v ? v.fn : null; };

  // ---------- roles: facets of each name node ----------
  const facetsOf = new Map(); // node -> [facet]
  const allFacets = [];
  const F = (node, kind, role, via, extra = {}) => ({ node, kind, role, via, sym: null, ...extra });
  function typeCtx(n) {
    for (let a = n.parent; a && !ts.isSourceFile(a); a = a.parent) {
      if (ts.isExpressionWithTypeArguments(a)) {
        if (a.typeArguments && a.typeArguments.some(t => t.pos <= n.pos && n.end <= t.end)) return 'type';
        return null; // the expression part: a value (or a base, decided by the access)
      }
      if (ts.isTypeNode(a)) return 'type';
      if (ts.isBlock(a) || isFnLike(a) && a.body && a.body.pos <= n.pos && n.end <= a.body.end) return null;
    }
    return null;
  }
  function isTargetLiteral(L) {
    if (!L || !(ts.isArrayLiteralExpression(L) || ts.isObjectLiteralExpression(L))) return false;
    const c = skipOuter(L), p = c.parent;
    if (!p) return false;
    if (ts.isBinaryExpression(p) && p.operatorToken.kind === SK.EqualsToken && p.left === c) return true;
    if ((ts.isForOfStatement(p) || ts.isForInStatement(p)) && p.initializer === c) return true;
    if (ts.isArrayLiteralExpression(p)) return isTargetLiteral(p);
    if (ts.isSpreadElement(p)) return ts.isArrayLiteralExpression(p.parent) && isTargetLiteral(p.parent);
    if (ts.isPropertyAssignment(p) && p.initializer === c) return isTargetLiteral(p.parent);
    if (ts.isSpreadAssignment(p)) return isTargetLiteral(p.parent);
    return false;
  }
  function inPatternDefault(B) { // B: `x = d` inside a destructuring target
    const c = skipOuter(B), p = c.parent;
    if (!p) return false;
    if (ts.isArrayLiteralExpression(p)) return isTargetLiteral(p);
    if (ts.isPropertyAssignment(p) && p.initializer === c) return isTargetLiteral(p.parent);
    return false;
  }
  function patStore(L) {
    const c = skipOuter(L), p = c.parent;
    if (!p) return 'destructure';
    if (ts.isBinaryExpression(p) && p.left === c) return inPatternDefault(p) ? patStore(ts.isPropertyAssignment(skipOuter(p).parent) ? skipOuter(p).parent.parent : skipOuter(p).parent) : 'destructure';
    if (ts.isForOfStatement(p) || ts.isForInStatement(p)) return 'loopvar';
    if (ts.isArrayLiteralExpression(p)) return patStore(p);
    if (ts.isSpreadElement(p) || ts.isPropertyAssignment(p) || ts.isSpreadAssignment(p)) return patStore(p.parent);
    return 'destructure';
  }
  function assignTarget(outer) {
    const q = outer.parent;
    if (!q) return null;
    if (ts.isBinaryExpression(q) && q.left === outer && isAssignOp(q.operatorToken.kind)) {
      if (q.operatorToken.kind === SK.EqualsToken) return inPatternDefault(q) ? { store: patStore(skipOuter(q).parent.kind === SK.PropertyAssignment ? skipOuter(q).parent.parent : skipOuter(q).parent), elem: outer } : { store: 'assign', rhs: q.right };
      return { store: 'aug', rhs: q.right, logical: LOGICAL_ASSIGN.has(q.operatorToken.kind) };
    }
    if ((ts.isPrefixUnaryExpression(q) || ts.isPostfixUnaryExpression(q)) && (q.operator === SK.PlusPlusToken || q.operator === SK.MinusMinusToken)) return { store: 'update' };
    if (ts.isDeleteExpression(q)) return { store: 'del' };
    if ((ts.isForOfStatement(q) || ts.isForInStatement(q)) && q.initializer === outer) return { store: 'loopvar', forIn: ts.isForInStatement(q) };
    if (ts.isArrayLiteralExpression(q) && isTargetLiteral(q)) return { store: patStore(q), elem: outer };
    if (ts.isSpreadElement(q) && ts.isArrayLiteralExpression(q.parent) && isTargetLiteral(q.parent)) return { store: patStore(q.parent), rest: true };
    if (ts.isPropertyAssignment(q) && q.initializer === outer && isTargetLiteral(q.parent)) return { store: patStore(q.parent), elem: outer };
    if (ts.isSpreadAssignment(q) && isTargetLiteral(q.parent)) return { store: patStore(q.parent), rest: true };
    return null;
  }
  function access(n, E, kind, via, recvExpr) { // E: the identifier (bare) or the member access whose name is n
    const outer = skipOuter(E), q = outer.parent;
    const base = { recvExpr };
    if (mutBase.has(E)) return [F(n, kind, 'mut', via, { ...base, store: mutBase.get(E), bareDen: kind === 'var' })];
    if (ts.isCallExpression(q) && q.expression === outer) return [F(n, kind, ts.isDecorator(q.parent) ? 'decor' : 'call', via, { ...base, call: q, bareDen: kind === 'var' })];
    if (ts.isDecorator(q)) return [F(n, kind, 'decor', via, { ...base, bareDen: kind === 'var' })];
    if (ts.isNewExpression(q) && q.expression === outer) return [F(n, kind, 'new', via, { ...base, call: q, bareDen: kind === 'var' })];
    if (ts.isTaggedTemplateExpression(q) && q.tag === outer) return [F(n, kind, 'call', via, { ...base, call: q, bareDen: kind === 'var' })];
    if ((ts.isJsxOpeningElement(q) || ts.isJsxSelfClosingElement(q)) && q.tagName === outer) return [F(n, kind, 'call', via, { ...base, call: q, bareDen: kind === 'var' })];
    if (ts.isJsxClosingElement(q)) return [F(n, kind, 'other', via, base)];
    if (ts.isExpressionWithTypeArguments(q) && ts.isHeritageClause(q.parent)) return [F(n, kind, 'base', via, { ...base, bareDen: kind === 'var' })];
    const t = assignTarget(outer);
    if (t) return [F(n, kind, t.store === 'aug' || t.store === 'update' ? 'rw' : 'write', via, { ...base, store: t.store, tgt: t, bareDen: kind === 'var' })];
    const receiverOf = (ts.isPropertyAccessExpression(q) || isLitEA(q)) && q.expression === outer ? q : null;
    return [F(n, kind, 'read', via, { ...base, valueRead: true, receiverOf, bareDen: kind === 'var' })];
  }
  function classify(n, inDoc) {
    const p = n.parent;
    if (inDoc) {
      for (let a = p; a; a = a.parent) if (a.kind === SK.JSDocTypeExpression) return [F(n, 'var', 'type', 'bare')];
      return [F(n, 'var', 'other', 'bare')];
    }
    if (n.kind === SK.ConstructorKeyword) return [F(n, 'prop', 'def', 'member', { recvDen: THIS })];
    if (p.label === n && (ts.isLabeledStatement(p) || ts.isBreakOrContinueStatement(p))) return [F(n, 'var', 'other', 'bare')];
    if (ts.isPropertyAccessExpression(p) && p.name === n) return access(n, p, 'prop', 'member', p.expression);
    if (ts.isElementAccessExpression(p) && p.argumentExpression === n && isStrKey(n)) return access(n, p, 'prop', 'member', p.expression);
    if (ts.isBindingElement(p) && p.propertyName === n) return [F(n, 'prop', 'read', 'member', { srcPat: p.parent })];
    if (ts.isMetaProperty(p) || ts.isJsxNamespacedName(p) || ts.isJsxClosingElement(p)) return [F(n, 'var', 'other', 'bare')];
    if ((ts.isJsxOpeningElement(p) || ts.isJsxSelfClosingElement(p)) && p.tagName === n) return access(n, n, 'var', 'bare', null);
    if (p.name === n) {
      if (ts.isParameter(p)) return [F(n, 'var', 'param', 'bare')];
      if (ts.isMethodDeclaration(p) || ts.isPropertyDeclaration(p) || ts.isGetAccessorDeclaration(p) || ts.isSetAccessorDeclaration(p))
        return [F(n, 'prop', 'def', 'member', { recvDen: ts.isObjectLiteralExpression(p.parent) ? FRESH : THIS })];
      if (ts.isPropertySignature(p) || ts.isMethodSignature(p) || ts.isEnumMember(p)) return [F(n, 'prop', 'def', 'member', { recvDen: OTHER })];
      if (ts.isJsxAttribute(p)) return [F(n, 'prop', 'def', 'member', { recvDen: FRESH })];
      if (ts.isPropertyAssignment(p)) {
        if (isTargetLiteral(p.parent)) return [F(n, 'prop', 'read', 'member', { srcLit: p.parent })];
        return [F(n, 'prop', 'def', 'member', { recvDen: FRESH })];
      }
      if (ts.isShorthandPropertyAssignment(p)) {
        if (isTargetLiteral(p.parent)) {
          const store = patStore(p.parent);
          return [F(n, 'var', 'write', 'bare', { store, tgt: { store, shorthand: p }, bareDen: true }), F(n, 'prop', 'read', 'member', { srcLit: p.parent })];
        }
        return [F(n, 'var', 'read', 'bare', { valueRead: true, bareDen: true }), F(n, 'prop', 'def', 'member', { recvDen: FRESH })];
      }
      if (ts.isBindingElement(p)) {
        let root = p; while (root && !ts.isParameter(root) && !ts.isVariableDeclaration(root)) root = root.parent;
        const role = root && ts.isParameter(root) ? 'param' : 'def';
        if (!p.propertyName && ts.isObjectBindingPattern(p.parent)) return [F(n, 'var', role, 'bare'), F(n, 'prop', 'read', 'member', { srcPat: p.parent })];
        return [F(n, 'var', role, 'bare')];
      }
      if (ts.isMetaProperty(p)) return [F(n, 'var', 'other', 'bare')];
      return [F(n, 'var', 'def', 'bare')]; // variable, function, class, interface, type, enum, namespace, type parameter, import names, tuple member
    }
    if (ts.isShorthandPropertyAssignment(p) && p.objectAssignmentInitializer && n !== p.name) { /* value in the initializer: falls through */ }
    if (ts.isQualifiedName(p) || ts.isTypeQueryNode(p)) return [F(n, 'var', typeCtx(n) ? 'type' : 'other', 'bare')];
    if (typeCtx(n) === 'type') return [F(n, 'var', 'type', 'bare')];
    if (ts.isImportSpecifier(p) || ts.isExportSpecifier(p)) return [F(n, 'var', 'other', 'bare')];
    return access(n, n, 'var', 'bare', null);
  }
  for (const { node, inDoc } of names) {
    const off = st(node);
    const sg = owner(off);
    if (!sg) continue;
    const fs_ = classify(node, inDoc);
    for (const f of fs_) { f.off = off; f.end = node.end; f.sg = sg; allFacets.push(f); }
    facetsOf.set(node, fs_);
  }
  const rangeFacets = new Map();
  for (const f of allFacets) { const k = f.off + ':' + f.end; let a = rangeFacets.get(k); if (!a) rangeFacets.set(k, a = []); a.push(f); }

  // ---------- the indexer's symbols on the facets ----------
  const extras = [];
  for (const [k, os] of occAt) {
    const [off, end] = k.split(':').map(Number);
    const sg = owner(off);
    if (!sg) continue;
    const fsx = rangeFacets.get(k) || [];
    const order = os.slice().sort((a, b) => ((b.roles & 1) - (a.roles & 1)) || (propLikeSym(b.sym) - propLikeSym(a.sym)));
    for (const o of order) {
      let f = null;
      if (fsx.length === 1) f = fsx[0].sym == null ? fsx[0] : null;
      else if (fsx.length > 1) {
        const free = fsx.filter(x => x.sym == null);
        if (o.roles & 1) f = free.find(x => x.role === 'def' || x.role === 'param');
        if (!f && propLikeSym(o.sym)) f = free.find(x => x.kind === 'prop');
        if (!f && !propLikeSym(o.sym)) f = free.find(x => x.kind === 'var');
        if (!f) f = free[0];
      }
      if (f) { f.sym = o.sym; continue; }
      if (fsx.length) {
        // a second symbol at one name (merged declarations, a member of a union, overloads across library files):
        // the same use again with that symbol, marked as an alternative of the one name
        const like = (propLikeSym(o.sym) && fsx.find(x => x.kind === 'prop')) || fsx.find(x => x.kind === 'var') || fsx[0];
        allFacets.push({ ...like, sym: o.sym, alt: 'second-symbol:' + SK[like.node.parent ? like.node.parent.kind : like.node.kind] });
        continue;
      }
      const node = nodeAt(sf, off, end);
      extras.push({ off, end, sym: o.sym, sg, node, role: node && typeCtx(node) ? 'type' : node && node.parent && ts.isComputedPropertyName(node.parent) ? 'def' : 'other', why: fsx.length ? 'second-symbol:' + SK[node.parent ? node.parent.kind : node.kind] : 'no-name-node:' + (node ? SK[node.kind] + '<' + SK[node.parent ? node.parent.kind : 0] : 'none') });
    }
  }
  const symOf = (node, kind) => { const fsx = facetsOf.get(node); if (!fsx) return null; const f = fsx.find(x => x.kind === kind) || fsx[0]; return f.sym; };

  // ---------- what an expression may denote ----------
  const defKeyAt = node => { const sg = owner(st(node)); return sg ? sg.def.key : null; };
  function resolve(id) {
    const name = id.text;
    for (let p = id.parent; p; p = p.parent) { const m = scopes.get(p); if (m && m.has(name)) return m.get(name); }
    return null;
  }
  const reassigned = new Set();
  for (const f of allFacets) if (f.kind === 'var' && (f.role === 'write' || f.role === 'rw') && ts.isIdentifier(f.node)) {
    const b = resolve(f.node); if (b && b.kind === 'param' && b.direct) reassigned.add(b);
  }
  const bindingOwner = new Map();
  const ownerKeyOf = b => { if (!bindingOwner.has(b)) bindingOwner.set(b, defKeyAt(b.nameNode)); return bindingOwner.get(b); };
  function denOfIdent(id, D) {
    if (id.text === 'undefined' && !resolve(id)) return FRESH;
    const b = resolve(id);
    const sym = symOf(id, 'var');
    if (b) {
      if (b.kind === 'param' && b.direct && ownFnOf(D) === b.fn && !reassigned.has(b)) return { k: 'param', i: b.i };
      if (ownerKeyOf(b) === D && b.kind !== 'import') return { k: 'local', name: id.text };
    }
    return sym ? { k: 'sym', sym } : OTHER;
  }
  function thisDen(node, D) {
    const own = ownFnOf(D);
    for (let a = node.parent; a; a = a.parent) {
      if (ts.isArrowFunction(a)) continue;
      if (isFnLike(a)) return a === own ? THIS : OTHER;
      if (ts.isPropertyDeclaration(a) || ts.isClassStaticBlockDeclaration(a) || ts.isClassLike(a)) return THIS;
      if (ts.isSourceFile(a)) return OTHER;
    }
    return OTHER;
  }
  function den(expr, D) {
    const e = skipInner(expr);
    if (!e) return OTHER;
    if (ts.isIdentifier(e)) return denOfIdent(e, D);
    if (e.kind === SK.ThisKeyword) return thisDen(e, D);
    if (e.kind === SK.SuperKeyword) { const t = thisDen(e, D); return t.k === 'this' ? { k: 'this', super: true } : t; }
    if (isMemberAccess(e)) { const nm = memberNameNode(e); return memberDen(propNameText(nm), symOf(nm, 'prop'), den(e.expression, D)); }
    if (ts.isElementAccessExpression(e)) return OTHER;
    if (ts.isCallExpression(e) || ts.isTaggedTemplateExpression(e)) return CALL;
    if (ts.isAwaitExpression(e)) { const i = skipInner(e.expression); return i && (ts.isCallExpression(i) || ts.isTaggedTemplateExpression(i)) ? CALL : OTHER; }
    if (ts.isNewExpression(e) || ts.isObjectLiteralExpression(e) || ts.isArrayLiteralExpression(e) || ts.isStringLiteral(e) || ts.isNoSubstitutionTemplateLiteral(e) || ts.isTemplateExpression(e) || ts.isNumericLiteral(e) || ts.isBigIntLiteral(e) || ts.isRegularExpressionLiteral(e)
      || isFnInit(e) || ts.isClassExpression(e) || ts.isJsxElement(e) || ts.isJsxSelfClosingElement(e) || ts.isJsxFragment(e)
      || e.kind === SK.TrueKeyword || e.kind === SK.FalseKeyword || e.kind === SK.NullKeyword
      || ts.isPrefixUnaryExpression(e) || ts.isPostfixUnaryExpression(e) || ts.isTypeOfExpression(e) || ts.isVoidExpression(e) || ts.isDeleteExpression(e)) return FRESH;
    if (ts.isConditionalExpression(e) || (ts.isBinaryExpression(e) && LOGICAL_OP.has(e.operatorToken.kind))) {
      return oneDen(densOf(e, D));
    }
    if (ts.isBinaryExpression(e)) {
      const k = e.operatorToken.kind;
      if (k === SK.EqualsToken || k === SK.CommaToken) return den(e.right, D);
      if (LOGICAL_ASSIGN.has(k)) return OTHER;
      return FRESH; // arithmetic, comparison, `in`, `instanceof`, compound assignment: a primitive
    }
    return OTHER;
  }
  function densOf(expr, D) {
    const e = skipInner(expr);
    if (!e) return [OTHER];
    if (ts.isConditionalExpression(e)) return [...densOf(e.whenTrue, D), ...densOf(e.whenFalse, D)];
    if (ts.isBinaryExpression(e)) {
      const k = e.operatorToken.kind;
      if (LOGICAL_OP.has(k)) return [...densOf(e.left, D), ...densOf(e.right, D)];
      if (k === SK.EqualsToken || k === SK.CommaToken) return densOf(e.right, D);
    }
    return [den(e, D)];
  }
  // sources of destructuring
  function srcDenOfLit(L, D) {
    const c = skipOuter(L), p = c.parent;
    if (!p) return OTHER;
    if (ts.isBinaryExpression(p) && p.left === c) { if (inPatternDefault(p)) return oneDen(elemSrcDens(p, D)); return den(p.right, D); }
    if (ts.isForOfStatement(p)) return OTHER;
    if (ts.isForInStatement(p)) return FRESH;
    if (ts.isArrayLiteralExpression(p)) return OTHER;
    if (ts.isSpreadElement(p) || ts.isSpreadAssignment(p)) return FRESH;
    if (ts.isPropertyAssignment(p)) return memberDen(propNameText(p.name), symOf(p.name, 'prop'), srcDenOfLit(p.parent, D));
    return OTHER;
  }
  function elemSrcDens(elem, D) {
    const c = skipOuter(elem), p = c.parent;
    if (!p) return [OTHER];
    if (ts.isBinaryExpression(p) && p.left === c && inPatternDefault(p)) return [...elemSrcDens(p, D), ...densOf(p.right, D)];
    if (ts.isArrayLiteralExpression(p)) return [OTHER];
    if (ts.isSpreadElement(p) || ts.isSpreadAssignment(p)) return [FRESH];
    if (ts.isPropertyAssignment(p)) return [memberDen(propNameText(p.name), symOf(p.name, 'prop'), srcDenOfLit(p.parent, D))];
    if (ts.isForOfStatement(p)) return [OTHER];
    if (ts.isForInStatement(p)) return [FRESH];
    return [OTHER];
  }
  function srcDenOfPat(BP, D) {
    const p = BP.parent;
    if (ts.isVariableDeclaration(p)) {
      const lp = p.parent && p.parent.parent;
      if (lp && ts.isForOfStatement(lp)) return OTHER;
      if (lp && ts.isForInStatement(lp)) return FRESH;
      if (ts.isCatchClause(p.parent)) return OTHER;
      return p.initializer ? den(p.initializer, D) : OTHER;
    }
    if (ts.isParameter(p)) return p.parent === ownFnOf(D) ? { k: 'param', i: paramIndex(p) } : OTHER;
    if (ts.isBindingElement(p)) return oneDen(bindingElemDens(p, D));
    return OTHER;
  }
  function bindingElemDens(BE, D) {
    const BP = BE.parent;
    const out = [];
    if (BE.dotDotDotToken) out.push(FRESH);
    else if (ts.isObjectBindingPattern(BP)) {
      const nm = BE.propertyName || BE.name;
      out.push(memberDen(propNameText(nm), symOf(nm, 'prop'), srcDenOfPat(BP, D)));
    } else out.push(OTHER);
    if (BE.initializer) pushDens(out, densOf(BE.initializer, D));
    return out;
  }

  // ---------- uses ----------
  const funcSym = s => !!s && (symKind(s) === 'func' || symKind(s) === 'type');
  function denotesFunction(f) {
    if (funcSym(f.sym)) return true;
    if (f.kind !== 'var' || !ts.isIdentifier(f.node)) return false;
    const b = resolve(f.node);
    if (!b) return false;
    if (b.kind === 'func' || b.kind === 'class') return true;
    if (b.kind === 'var' && !b.be && b.decl.initializer) { const i = skipInner(b.decl.initializer); return isFnInit(i) || ts.isClassExpression(i); }
    return false;
  }
  const BIND_CALLS = new Set(['call', 'apply', 'bind']);
  function callInfo(c, D) {
    if (!c) return { argc: null, kw: null, spread: null, args: null };
    if (ts.isCallExpression(c) || ts.isNewExpression(c)) {
      const a = c.arguments || [];
      return { argc: a.length, kw: [], spread: a.some(x => ts.isSpreadElement(x)), args: a.map(x => ts.isSpreadElement(x) ? OTHER : den(x, D)) };
    }
    if (ts.isTaggedTemplateExpression(c)) {
      const spans = ts.isTemplateExpression(c.template) ? c.template.templateSpans : [];
      return { argc: 1 + spans.length, kw: [], spread: false, args: [FRESH, ...spans.map(s => den(s.expression, D))] };
    }
    return { argc: 1, kw: [], spread: false, args: [FRESH] }; // JSX: one props object
  }
  const uses = [];
  for (const f of allFacets) {
    const D = f.sg.def.key;
    let role = f.role;
    if (f.valueRead) {
      const fn = denotesFunction(f);
      const r = f.receiverOf;
      role = fn && (!r || (ts.isPropertyAccessExpression(r) && BIND_CALLS.has(r.name.text))) ? 'ref' : 'read';
    }
    let recv = null;
    if (f.via === 'member') {
      if (f.recvDen) recv = f.recvDen;
      else if (f.srcPat) recv = srcDenOfPat(f.srcPat, D);
      else if (f.srcLit) recv = srcDenOfLit(f.srcLit, D);
      else if (f.recvExpr) recv = den(f.recvExpr, D);
      else recv = OTHER;
    }
    const isCallish = role === 'call' || role === 'new' || role === 'decor';
    const ci = isCallish ? callInfo(f.call, D) : callInfo(null, D);
    const u = { off: f.off, end: f.end, name: f.node.kind === SK.ConstructorKeyword ? 'constructor' : f.node.text, sym: f.sym, key: D, part: f.sg.part, role, via: f.via, recv,
      den: f.bareDen && ts.isIdentifier(f.node) ? denOfIdent(f.node, D) : null,
      argc: ci.argc, kw: ci.kw, spread: ci.spread, args: ci.args, store: f.store || null };
    if (f.alt) u.alt = f.alt;
    uses.push(u);
  }
  for (const x of extras) uses.push({ off: x.off, end: x.end, name: text.slice(x.off, x.end), sym: x.sym, key: x.sg.def.key, part: x.sg.part, role: x.role, via: 'bare', recv: null, den: null, argc: null, kw: null, spread: null, args: null, store: null, extra: x.why });
  for (const ps of pseudo) {
    const off = st(ps.node), sg = owner(off);
    if (!sg) continue;
    uses.push({ off, end: ps.node.end, name: null, sym: null, key: sg.def.key, part: sg.part, role: 'mut', via: 'bare', recv: null, den: den(ps.node, sg.def.key), argc: null, kw: null, spread: null, args: null, store: ps.store, extra: 'subscript-store-base' });
  }
  uses.sort((a, b) => a.off - b.off || a.end - b.end);

  // ---------- locals ----------
  const locals = Object.create(null);
  const localsOf = (D, name) => { const t = Object.hasOwn(locals, D) ? locals[D] : (locals[D] = Object.create(null)); return Object.hasOwn(t, name) ? t[name] : (t[name] = []); };
  for (const b of bindings) {
    if (b.kind === 'import') continue;
    const D = ownerKeyOf(b);
    if (!D) continue;
    if (b.kind === 'param') {
      const own = ownFnOf(D) === b.fn;
      if (own && b.direct && !reassigned.has(b)) continue;
      if (own && b.direct) pushDens(localsOf(D, b.name), [{ k: 'param', i: b.i }]);
      else if (own && b.be) pushDens(localsOf(D, b.name), bindingElemDens(b.be, D));
      else pushDens(localsOf(D, b.name), [OTHER]);
    } else if (b.kind === 'var') {
      const lp = b.decl.parent && b.decl.parent.parent;
      if (b.be) pushDens(localsOf(D, b.name), bindingElemDens(b.be, D));
      else if (lp && ts.isForOfStatement(lp)) pushDens(localsOf(D, b.name), [OTHER]);
      else if (lp && ts.isForInStatement(lp)) pushDens(localsOf(D, b.name), [FRESH]);
      else pushDens(localsOf(D, b.name), b.decl.initializer ? densOf(b.decl.initializer, D) : []);
    } else if (b.kind === 'catch') pushDens(localsOf(D, b.name), [OTHER]);
    else pushDens(localsOf(D, b.name), [FRESH]); // a function, class, enum or namespace declared here
  }
  for (const f of allFacets) {
    if (f.kind !== 'var' || !(f.role === 'write' || f.role === 'rw') || !ts.isIdentifier(f.node)) continue;
    const b = resolve(f.node);
    if (!b || b.kind === 'import') continue;
    const D = ownerKeyOf(b);
    if (!D) continue;
    if (b.kind === 'param' && b.direct && ownFnOf(D) === b.fn && !reassigned.has(b)) continue;
    const t = f.tgt || {}, U = f.sg.def.key;
    let ds = [];
    if (t.store === 'assign') ds = densOf(t.rhs, U);
    else if (t.store === 'aug') ds = t.logical ? densOf(t.rhs, U) : [FRESH];
    else if (t.store === 'update') ds = [FRESH];
    else if (t.store === 'loopvar' && !t.elem && !t.rest && !t.shorthand) ds = [t.forIn ? FRESH : OTHER];
    else if (t.rest) ds = [FRESH];
    else if (t.shorthand) { const sp = t.shorthand; ds = [memberDen(sp.name.text, symOf(sp.name, 'prop'), srcDenOfLit(sp.parent, U))]; if (sp.objectAssignmentInitializer) pushDens(ds, densOf(sp.objectAssignmentInitializer, U)); }
    else if (t.elem) ds = elemSrcDens(t.elem, U);
    pushDens(localsOf(D, b.name), ds);
  }

  // ---------- definitions ----------
  const exportedNames = new Set();
  for (const s of sf.statements) {
    if (ts.isExportDeclaration(s) && !s.moduleSpecifier && s.exportClause && ts.isNamedExports(s.exportClause)) for (const el of s.exportClause.elements) exportedNames.add((el.propertyName || el.name).text);
    if (ts.isExportAssignment(s) && ts.isIdentifier(s.expression)) exportedNames.add(s.expression.text);
  }
  const hasMod = (n, k) => !!(n && ts.canHaveModifiers(n) && (ts.getModifiers(n) || []).some(m => m.kind === k));
  const outDefs = Object.create(null);
  for (const d of defs) {
    const { node, fn, decl } = defInfo.get(d.key);
    const part = nm => d.parts.find(p => p.part === nm);
    const face = part('face'), body = part('body');
    const ownerKey = d.parent && d.parent.kind === 'class' ? d.parent.key : null;
    const o = { kind: d.kind, name: d.name, owner: ownerKey, s: d.s, e: d.e, faceS: face ? face.s : null, faceE: face ? face.e : null, bodyS: body ? body.s : null, bodyE: body ? body.e : null,
      params: [], minArgs: null, maxArgs: null, kwOnly: [], returnDeclared: null, decorators: [], bases: [], fields: [], accessor: null, exported: false };
    if (d.kind === 'module') { o.exported = true; outDefs[d.key] = o; continue; }
    // the declaring const or property that may give a function its type
    const holderTyped = !!((decl && decl.type) || (node && ts.isPropertyDeclaration(node) && node.type));
    if (fn) Object.assign(o, arity(fn, holderTyped));
    if (d.kind === 'func' && fn) {
      o.returnDeclared = !!fn.type || holderTyped || (!js && (ts.isConstructorDeclaration(fn) || ts.isSetAccessorDeclaration(fn)));
      o.accessor = ts.isGetAccessorDeclaration(fn) ? 'get' : ts.isSetAccessorDeclaration(fn) ? 'set' : null;
    } else if (d.kind === 'func') o.returnDeclared = holderTyped;
    if (d.kind === 'var' || d.kind === 'list') o.returnDeclared = !!(decl && decl.type);
    const decoHolder = node && (ts.isVariableDeclaration(node) ? null : node);
    if (decoHolder && ts.canHaveDecorators(decoHolder)) o.decorators = (ts.getDecorators(decoHolder) || []).map(x => x.getText(sf));
    if (node && (ts.isClassDeclaration(node) || ts.isClassExpression(node) || ts.isInterfaceDeclaration(node))) {
      for (const hc of node.heritageClauses || []) for (const t of hc.types) {
        const ex = skipInner(t.expression);
        const head = ts.isIdentifier(ex) ? ex : isMemberAccess(ex) ? memberNameNode(ex) : null;
        o.bases.push({ name: t.expression.getText(sf), sym: head ? (symOf(head, ts.isIdentifier(ex) ? 'var' : 'prop')) : null, rel: hc.token === SK.ExtendsKeyword ? 'extends' : 'implements' });
      }
    }
    if (node && (ts.isClassDeclaration(node) || ts.isClassExpression(node))) {
      const ctor = node.members.find(m => ts.isConstructorDeclaration(m) && m.body) || node.members.find(m => ts.isConstructorDeclaration(m));
      if (ctor) Object.assign(o, arity(ctor, false));
      else { o.params = []; o.minArgs = 0; o.maxArgs = js || (node.heritageClauses || []).some(h => h.token === SK.ExtendsKeyword) ? null : 0; }
      for (const m of node.members) {
        if (ts.isPropertyDeclaration(m) && propNameText(m.name) != null) {
          const fi = m.initializer && skipInner(m.initializer);
          const fnTyped = fi && isFnInit(fi) && !!fi.type && fi.parameters.every(x => !!x.type || isThisParam(x));
          o.fields.push({ name: propNameText(m.name), typed: !!m.type || !!fnTyped, s: st(m), e: m.end });
        }
        if (ts.isConstructorDeclaration(m)) for (const prm of m.parameters) if (ts.isIdentifier(prm.name) && ts.canHaveModifiers(prm) && (ts.getModifiers(prm) || []).some(x => x.kind === SK.PublicKeyword || x.kind === SK.PrivateKeyword || x.kind === SK.ProtectedKeyword || x.kind === SK.ReadonlyKeyword))
          o.fields.push({ name: prm.name.text, typed: !!prm.type, s: st(prm), e: prm.end });
      }
    }
    if (node && ts.isInterfaceDeclaration(node)) o.fields.push(...membersFields(node.members));
    if (node && ts.isTypeAliasDeclaration(node)) o.fields.push(...typeFields(node.type));
    if (node && ts.isEnumDeclaration(node)) for (const m of node.members) o.fields.push({ name: propNameText(m.name) ?? m.name.getText(sf), typed: true, s: st(m), e: m.end });
    // exported
    let ex = false;
    if (node) {
      const stmt = ts.isVariableDeclaration(node) ? node.parent && node.parent.parent : node;
      ex = hasMod(stmt, SK.ExportKeyword) || exportedNames.has(d.name);
    }
    if (ownerKey) { const ow = outDefs[ownerKey]; ex = !!(ow && ow.exported) && !hasMod(node, SK.PrivateKeyword) && !(node && node.name && ts.isPrivateIdentifier(node.name)); }
    if (d.kind === 'entry' && d.parent && outDefs[d.parent.key]) ex = outDefs[d.parent.key].exported;
    o.exported = ex;
    outDefs[d.key] = o;
  }
  function membersFields(members) {
    const out = [];
    for (const m of members) if ((ts.isPropertySignature(m) || ts.isMethodSignature(m)) && m.name) out.push({ name: propNameText(m.name) ?? m.name.getText(sf), typed: ts.isMethodSignature(m) ? true : !!m.type, s: st(m), e: m.end });
    return out;
  }
  function typeFields(t) {
    if (!t) return [];
    if (ts.isTypeLiteralNode(t)) return membersFields(t.members);
    if (ts.isIntersectionTypeNode(t) || ts.isUnionTypeNode(t)) return t.types.flatMap(typeFields);
    if (ts.isParenthesizedTypeNode(t)) return typeFields(t.type);
    return [];
  }
  function usesArguments(fn) {
    let found = false;
    const walk = n => { if (found) return; if (n !== fn && isFnLike(n) && !ts.isArrowFunction(n)) return; if (ts.isIdentifier(n) && n.text === 'arguments' && !(n.parent && ts.isPropertyAccessExpression(n.parent) && n.parent.name === n)) { found = true; return; } ts.forEachChild(n, walk); };
    if (fn.body) walk(fn.body);
    return found;
  }
  function arity(fn, holderTyped) {
    const ps = fn.parameters.filter(x => !isThisParam(x));
    const params = ps.map(x => ({ name: ts.isIdentifier(x.name) ? x.name.text : x.name.getText(sf), typed: !!x.type || holderTyped, hasDefault: !!x.initializer, rest: x.dotDotDotToken ? 'args' : false }));
    let minArgs = 0;
    for (const x of ps) { if (x.questionToken || x.initializer || x.dotDotDotToken) break; minArgs++; }
    let maxArgs = ps.some(x => x.dotDotDotToken) ? null : ps.length;
    // JavaScript checks no arity: any argument may be left out. A typed holder sets the callable arity, not the
    // literal's own list. A body that reads `arguments` takes any number.
    if (js || holderTyped) minArgs = 0;
    if (holderTyped || usesArguments(fn)) maxArgs = null;
    return { params, minArgs, maxArgs };
  }

  // ---------- import aliases and re-exports (top level and namespace blocks) ----------
  const imports = [], exports = [];
  const modText = m => (m && (ts.isStringLiteral(m) || ts.isNoSubstitutionTemplateLiteral(m)) ? m.text : m ? m.getText(sf) : null);
  const nm = x => x ? x.text : null; // Identifier or string literal (`import { "a-b" as x }`)
  const walkStmts = stmts => {
    for (const s of stmts) {
      if (ts.isImportDeclaration(s) && s.importClause) {
        const from = modText(s.moduleSpecifier), ic = s.importClause;
        if (ic.name) imports.push({ local: ic.name.text, imported: 'default', from, off: st(ic.name) });
        const nb = ic.namedBindings;
        if (nb && ts.isNamespaceImport(nb)) imports.push({ local: nb.name.text, imported: '*', from, off: st(nb.name) });
        else if (nb && ts.isNamedImports(nb)) for (const el of nb.elements) imports.push({ local: el.name.text, imported: nm(el.propertyName || el.name), from, off: st(el.name) });
      } else if (ts.isImportEqualsDeclaration(s) && ts.isExternalModuleReference(s.moduleReference)) {
        imports.push({ local: s.name.text, imported: '*', from: modText(s.moduleReference.expression), off: st(s.name) });
      } else if (ts.isExportDeclaration(s)) {
        const from = s.moduleSpecifier ? modText(s.moduleSpecifier) : null;
        if (!s.exportClause) exports.push({ local: '*', exported: '*', from });
        else if (ts.isNamespaceExport(s.exportClause)) exports.push({ local: '*', exported: nm(s.exportClause.name), from });
        else for (const el of s.exportClause.elements) exports.push({ local: nm(el.propertyName || el.name), exported: nm(el.name), from });
      } else if (ts.isModuleDeclaration(s) && s.body && ts.isModuleBlock(s.body)) walkStmts(s.body.statements);
    }
  };
  walkStmts(sf.statements);

  return { v: 1, file, lang: 'ts', parseErrors: (sf.parseDiagnostics || []).length, defs: outDefs, uses, locals, imports, exports };
}
const INCLUDE_JSDOC = false;
function isThisParam(p) { return ts.isParameter(p) && ts.isIdentifier(p.name) && p.name.text === 'this'; }
function nodeAt(sf, off, end) { // the deepest node starting at off and ending at end, tokens included
  let best = null;
  const walk = n => {
    if (n.pos > off || n.end < end) return;
    if (n.getStart(sf) === off && n.end === end) best = n;
    for (const c of n.getChildren(sf)) walk(c);
  };
  walk(sf);
  return best;
}

// ---------- the two invariants of section 4 ----------
// (a) every occurrence the indexer reports inside a definition's text appears as exactly one use with that sym;
// (b) every identifier node of the syntax tree inside a definition's text appears as a use.
export function checkInvariants(file, text, occs, syms, facts) {
  facts = facts || factsOf(file, text, occs, syms);
  const P = parseFile(file, text, 'ts');
  const r = { occIn: 0, occOk: 0, occByExtra: {}, occBad: {}, idents: 0, identsOk: 0, identsMissing: {}, parseErrors: facts.parseErrors };
  if (!P || P.error) { r.error = facts.error || (P && P.error); return r; }
  const byRange = new Map();
  for (const u of facts.uses) { const k = u.off + ':' + u.end; let a = byRange.get(k); if (!a) byRange.set(k, a = []); a.push(u); }
  const seen = new Set();
  if (occs) for (const [sl, sc, el, ec, sid] of occs) {
    if (P.ls[sl] == null || P.ls[el] == null) continue;
    const off = P.ls[sl] + sc, end = P.ls[el] + ec, sym = syms[sid];
    const sg = ownerAt(P, off);
    if (!sg || !sg.def) continue;
    const k = off + ':' + end + ':' + sym;
    if (seen.has(k)) continue; // the same symbol twice at one range (a definition and a reference): one use
    seen.add(k);
    r.occIn++;
    const hits = (byRange.get(off + ':' + end) || []).filter(u => u.sym === sym);
    if (hits.length === 1 && !hits[0].extra) { r.occOk++; if (hits[0].alt) { r.occAlt = (r.occAlt || {}); r.occAlt[hits[0].alt] = (r.occAlt[hits[0].alt] || 0) + 1; } }
    else if (hits.length === 1) { const w = hits[0].extra; r.occByExtra[w] = (r.occByExtra[w] || 0) + 1; }
    else { const w = (hits.length ? 'several uses' : 'no use') + ' at ' + text.slice(off, end).slice(0, 20); r.occBad[w] = (r.occBad[w] || 0) + 1; }
  }
  const sf = ts.createSourceFile(file, text, ts.ScriptTarget.Latest, true, scriptKindOf(file));
  const walk = n => {
    if (ts.isIdentifier(n) || ts.isPrivateIdentifier(n)) {
      const off = n.getStart(sf), sg = ownerAt(P, off);
      if (sg && sg.def) {
        r.idents++;
        if ((byRange.get(off + ':' + n.end) || []).some(u => !u.extra && !u.alt)) r.identsOk++;
        else { const w = SK[n.parent.kind]; r.identsMissing[w] = (r.identsMissing[w] || 0) + 1; }
      }
    }
    ts.forEachChild(n, walk);
  };
  walk(sf);
  return r;
}

// ---------- CLI: the invariants on the kept occ files of a run ----------
function mergeCounts(into, from) { for (const [k, v] of Object.entries(from)) into[k] = (into[k] || 0) + v; }
export function checkRun(sandbox, name, n, repo) {
  const dir = path.join(sandbox, 'runs', name);
  const sel = JSON.parse(fs.readFileSync(path.join(dir, 'selected.json'), 'utf8'));
  const tot = { changes: 0, files: 0, filesWithParseErrors: 0, occIn: 0, occOk: 0, occAlt: {}, occByExtra: {}, occBad: {}, idents: 0, identsOk: 0, identsMissing: {}, errors: [] };
  for (const s of sel) {
    if (tot.changes >= n) break;
    const occPath = path.join(dir, 'occ', s.sha + '.json');
    if (!fs.existsSync(occPath)) continue;
    const occ = JSON.parse(fs.readFileSync(occPath, 'utf8'));
    tot.changes++;
    for (const [f, list] of Object.entries(occ.files)) {
      if (fileClass(f) !== 'ts') continue;
      let text;
      try { text = execFileSync('git', ['-C', repo, 'show', `${s.sha}^:${f}`], { encoding: 'utf8', maxBuffer: 64 << 20, stdio: ['ignore', 'pipe', 'ignore'] }); }
      catch { continue; }
      const r = checkInvariants(f, text, list, occ.syms);
      if (r.error) { tot.errors.push(`${s.sha.slice(0, 8)} ${f}: ${r.error}`); continue; }
      tot.files++;
      if (r.parseErrors) tot.filesWithParseErrors++;
      tot.occIn += r.occIn; tot.occOk += r.occOk; tot.idents += r.idents; tot.identsOk += r.identsOk;
      mergeCounts(tot.occAlt, r.occAlt || {}); mergeCounts(tot.occByExtra, r.occByExtra); mergeCounts(tot.occBad, r.occBad); mergeCounts(tot.identsMissing, r.identsMissing);
    }
  }
  return tot;
}
export function printRun(name, t) {
  const lines = [];
  lines.push(`${name}: ${t.changes} changes, ${t.files} files (${t.filesWithParseErrors} with parse errors)`);
  lines.push(`  (a) occurrences inside a definition's text: ${t.occIn}; as exactly one use from the syntax: ${t.occOk}; as one use added for the indexer: ${Object.values(t.occByExtra).reduce((a, b) => a + b, 0)}; failing: ${Object.values(t.occBad).reduce((a, b) => a + b, 0)}`);
  for (const [k, v] of Object.entries(t.occAlt).sort((a, b) => b[1] - a[1])) lines.push(`      of these, a second symbol at one name, ${k}: ${v}`);
  for (const [k, v] of Object.entries(t.occByExtra).sort((a, b) => b[1] - a[1])) lines.push(`      added, ${k}: ${v}`);
  for (const [k, v] of Object.entries(t.occBad).sort((a, b) => b[1] - a[1]).slice(0, 30)) lines.push(`      FAIL ${k}: ${v}`);
  lines.push(`  (b) identifier nodes inside a definition's text: ${t.idents}; with a use: ${t.identsOk}; missing: ${t.idents - t.identsOk}`);
  for (const [k, v] of Object.entries(t.identsMissing).sort((a, b) => b[1] - a[1])) lines.push(`      missing under ${k}: ${v}`);
  for (const e of t.errors) lines.push(`  error ${e}`);
  return lines.join('\n');
}
var DONE
DONE
