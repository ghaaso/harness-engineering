// plant.mjs: one planted fault in a place's text.  usage: node tools/plant.mjs --lang ts|py --seed N [--file path]   (text on stdin if no --file)
// prints JSON {operator, line, before, after, text}; exit 2 with {error} when no operator applies.
// operators: flipped comparison, changed number, flipped boolean, dropped error check, flipped sign.  Never inside a string or comment.
import fs from 'node:fs'; import { createRequire } from 'node:module';
const TSP = 'C:/Users/User/Documents/projects/kit-sandbox/tools/node_modules/typescript';
const CMP = { '<': '>=', '>': '<=', '<=': '>', '>=': '<', '===': '!==', '!==': '===', '==': '!=', '!=': '==' };
function mulberry32(a) { return () => { a |= 0; a = (a + 0x6D2B79F5) | 0; let t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; }; }
const lineOf = (text, pos) => { let n = 1; for (let i = 0; i < pos; i++) if (text[i] === '\n') n++; return n; };
const lineSpan = (text, a, b) => { const s = text.lastIndexOf('\n', a - 1) + 1; let e = text.indexOf('\n', b); if (e < 0) e = text.length; return [s, e]; };

// ----- TypeScript candidates from the AST (strings, comments and templates are never nodes of these kinds) -----
function candidatesTS(text, ts) {
  const parseOk = (t, wrap) => { const src = wrap ? 'class __W {\n' + t + '\n}' : t; const sf = ts.createSourceFile('x.ts', src, ts.ScriptTarget.ESNext, true, ts.ScriptKind.TS); return { sf, bad: sf.parseDiagnostics.length, off: wrap ? 'class __W {\n'.length : 0 }; };
  let P = parseOk(text, false); if (P.bad) { const Q = parseOk(text, true); if (Q.bad < P.bad) P = Q; }
  const { sf, off } = P; const C = { cmp: [], num: [], bool: [], err: [], sign: [] };
  const at = (n) => [n.getStart(sf) - off, n.end - off];
  const visit = (n) => {
    if (ts.isBinaryExpression(n)) { const k = n.operatorToken.kind, o = ts.tokenToString(k);
      if (CMP[o]) C.cmp.push({ r: [n.operatorToken.getStart(sf) - off, n.operatorToken.end - off], to: CMP[o] });
      else if (k === ts.SyntaxKind.PlusToken || k === ts.SyntaxKind.MinusToken) C.sign.push({ r: [n.operatorToken.getStart(sf) - off, n.operatorToken.end - off], to: k === ts.SyntaxKind.PlusToken ? '-' : '+' }); }
    else if (ts.isPrefixUnaryExpression(n) && n.operator === ts.SyntaxKind.MinusToken && ts.isNumericLiteral(n.operand)) C.sign.push({ r: [n.getStart(sf) - off, n.operand.getStart(sf) - off], to: '' });
    else if (ts.isNumericLiteral(n) && /^\d+(\.\d+)?$/.test(n.text) && !(n.parent && ts.isPrefixUnaryExpression(n.parent) && false)) C.num.push({ r: at(n), to: String(Number(n.text) + 1) });
    else if (n.kind === ts.SyntaxKind.TrueKeyword || n.kind === ts.SyntaxKind.FalseKeyword) C.bool.push({ r: at(n), to: n.kind === ts.SyntaxKind.TrueKeyword ? 'false' : 'true' });
    if (ts.isIfStatement(n) && !n.elseStatement) { const t = n.thenStatement; const only = ts.isThrowStatement(t) || (ts.isBlock(t) && t.statements.length === 1 && ts.isThrowStatement(t.statements[0]));
      if (only) { const solo = n.parent && (ts.isBlock(n.parent) || ts.isSourceFile(n.parent)); C.err.push({ r: at(n), to: solo ? null : ';', stmt: true }); } }
    else if (ts.isThrowStatement(n)) { const p = n.parent; if (p && ts.isBlock(p)) C.err.push({ r: at(n), to: null, stmt: true, inBlock: p.statements.length === 1 ? 'only' : '' }); }
    ts.forEachChild(n, visit);
  };
  visit(sf); C.err = C.err.filter((c) => c.r[0] >= 0 && c.r[1] <= text.length && (c.inBlock !== 'only')); // a block with only a throw is the if-block case or left alone
  for (const k of Object.keys(C)) C[k] = C[k].filter((c) => c.r[0] >= 0 && c.r[1] <= text.length);
  return C;
}
function validTS(text, ts) { const t = (w) => { const src = w ? 'class __W {\n' + text + '\n}' : text; return ts.createSourceFile('x.ts', src, ts.ScriptTarget.ESNext, true, ts.ScriptKind.TS).parseDiagnostics.length; }; return Math.min(t(false), t(true)); }

// ----- Python: a small lexer (strings, comments, numbers, names, operators, logical lines) -----
function lexPY(text) {
  const toks = []; let i = 0, depth = 0; const n = text.length; let lineStartTok = true; let ls = 0;
  while (i < n) {
    const c = text[i];
    if (c === '\n') { if (depth === 0 && toks.length && toks[toks.length - 1].t !== 'NL') toks.push({ t: 'NL', s: i, e: i + 1 }); i++; continue; }
    if (c === ' ' || c === '\t' || c === '\r' || c === '\f') { i++; continue; }
    if (c === '\\' && text[i + 1] === '\n') { i += 2; continue; }
    if (c === '#') { while (i < n && text[i] !== '\n') i++; continue; }
    const m = /^(?:[rRbBuUfF]{1,2})?('''|"""|'|")/.exec(text.slice(i, i + 5));
    if (m) { const q = m[1]; let j = i + m[0].length; const raw = /[rR]/.test(m[0].slice(0, m[0].length - q.length));
      while (j < n) { if (text[j] === '\\' && !raw) { j += 2; continue; } if (text[j] === '\\' && raw) { j += 2; continue; } if (text.startsWith(q, j)) { j += q.length; break; } if (q.length === 1 && text[j] === '\n') break; j++; }
      toks.push({ t: 'STR', s: i, e: j }); i = j; continue; }
    let r;
    if ((r = /^(?:0[xXoObB][0-9a-fA-F_]+|(?:\d[\d_]*\.?[\d_]*|\.\d[\d_]*)(?:[eE][+-]?\d+)?[jJ]?)/.exec(text.slice(i, i + 40))) && (/\d/.test(c) || (c === '.' && /\d/.test(text[i + 1] || '')))) { toks.push({ t: 'NUM', s: i, e: i + r[0].length, v: r[0] }); i += r[0].length; continue; }
    if ((r = /^[A-Za-z_\u0080-\uffff][\w\u0080-\uffff]*/.exec(text.slice(i, i + 200)))) { toks.push({ t: 'NAME', s: i, e: i + r[0].length, v: r[0] }); i += r[0].length; continue; }
    r = /^(?:\*\*=|\/\/=|>>=|<<=|\.\.\.|->|:=|==|!=|<=|>=|<>|\+=|-=|\*=|\/=|%=|&=|\|=|\^=|@=|\*\*|\/\/|<<|>>|[-+*/%@&|^~<>=!.,:;()\[\]{}])/.exec(text.slice(i, i + 3));
    if (!r) { i++; continue; }
    const op = r[0]; if ('([{'.includes(op)) depth++; else if (')]}'.includes(op)) depth = Math.max(0, depth - 1);
    toks.push({ t: 'OP', s: i, e: i + op.length, v: op }); i += op.length;
  }
  return toks;
}
function candidatesPY(text) {
  const T = lexPY(text); const C = { cmp: [], num: [], bool: [], err: [], sign: [] };
  const operand = (t) => t && (t.t === 'NAME' && !/^(and|or|not|in|is|if|else|return|yield|lambda|elif|while|for|assert|del|print|await|raise)$/.test(t.v) || t.t === 'NUM' || t.t === 'STR' || (t.t === 'OP' && ')]}'.includes(t.v)));
  const mid = new Set(); T.forEach((t, k) => { if (t.t === 'OP' && t.v === '<>') mid.add(k); });
  for (let k = 0; k < T.length; k++) { const t = T[k], prev = T[k - 1];
    if (t.t === 'OP' && CMP[t.v] && (t.v !== '===' && t.v !== '!==')) { if (t.v === '<' || t.v === '>') { /* not part of -> or generics in python */ } C.cmp.push({ r: [t.s, t.e], to: CMP[t.v] }); }
    else if (t.t === 'NUM' && /^\d+(\.\d+)?$/.test(t.v)) C.num.push({ r: [t.s, t.e], to: String(Number(t.v) + 1) });
    else if (t.t === 'NAME' && (t.v === 'True' || t.v === 'False')) C.bool.push({ r: [t.s, t.e], to: t.v === 'True' ? 'False' : 'True' });
    else if (t.t === 'OP' && (t.v === '+' || t.v === '-') && operand(prev)) C.sign.push({ r: [t.s, t.e], to: t.v === '+' ? '-' : '+' }); }
  // logical lines
  const lines = []; let cur = []; for (const t of T) { if (t.t === 'NL') { if (cur.length) lines.push(cur); cur = []; } else cur.push(t); } if (cur.length) lines.push(cur);
  const col = (t) => t.s - (text.lastIndexOf('\n', t.s - 1) + 1);
  const bodyEnd = (L) => L[L.length - 1].e;
  const stmtStart = (t) => text.lastIndexOf('\n', t.s - 1) + 1;
  for (let k = 0; k < lines.length; k++) { const L = lines[k], f = L[0]; const ind = col(f);
    const prevL = lines[k - 1], nextL = lines[k + 1];
    const soleInBlock = (endsPrev, nxt) => prevL && prevL[prevL.length - 1].v === ':' && (!nxt || col(nxt[0]) < ind);
    if (f.t === 'NAME' && f.v === 'raise') { const sole = soleInBlock(true, nextL); C.err.push({ r: [stmtStart(f), bodyEnd(L)], to: sole ? text.slice(stmtStart(f), f.s) + 'pass' : null, stmt: true }); }
    if (f.t === 'NAME' && f.v === 'if') { // if-block that only raises: header line then one raise statement at deeper indent, no else/elif after
      const lastTok = L[L.length - 1]; let blockEnd = null, ok = false;
      if (lastTok.v === ':' && nextL && nextL[0].v === 'raise' && col(nextL[0]) > ind) { const after = lines[k + 2]; if (!after || col(after[0]) <= ind) { ok = !(after && after[0].t === 'NAME' && (after[0].v === 'else' || after[0].v === 'elif') && col(after[0]) === ind); blockEnd = bodyEnd(nextL); } }
      else { const ci = L.findIndex((t, j) => t.v === ':' && t.t === 'OP' && L[j + 1] && L[j + 1].v === 'raise'); if (ci > 0) { const after = nextL; ok = !(after && after[0].t === 'NAME' && (after[0].v === 'else' || after[0].v === 'elif') && col(after[0]) === ind); blockEnd = bodyEnd(L); } }
      if (ok) { const endL = blockEnd; const nxt = lines.find((l) => l[0].s >= endL); const sole = prevL && prevL[prevL.length - 1].v === ':' && (!nxt || col(nxt[0]) < ind);
        C.err.push({ r: [stmtStart(f), endL], to: sole ? text.slice(stmtStart(f), f.s) + 'pass' : null, stmt: true }); } }
  }
  return C;
}
export function plant(text, lang, seed) {
  const rnd = mulberry32(seed >>> 0); let ts = null; if (lang === 'ts') ts = createRequire(import.meta.url)(TSP);
  const C = lang === 'ts' ? candidatesTS(text, ts) : candidatesPY(text);
  const names = { cmp: 'flipped comparison', num: 'changed number', bool: 'flipped boolean', err: 'dropped error check', sign: 'flipped sign' };
  const ops = Object.keys(C).filter((k) => C[k].length); const base = lang === 'ts' ? validTS(text, ts) : 0;
  while (ops.length) {
    const k = ops.splice(Math.floor(rnd() * ops.length), 1)[0]; const pool = C[k].slice();
    while (pool.length) { const c = pool.splice(Math.floor(rnd() * pool.length), 1)[0];
      let a = c.r[0], b = c.r[1], rep = c.to; let out;
      if (c.stmt) { const [s, e] = lineSpan(text, a, b); const lead = text.slice(s, a).trim() === ''; if (rep === null) { if (lead) { out = text.slice(0, s) + text.slice(e < text.length ? e + 1 : e); } else { out = text.slice(0, a) + text.slice(b); } } else out = text.slice(0, a) + rep + text.slice(b); }
      else out = text.slice(0, a) + rep + text.slice(b);
      if (out === text) continue; if (lang === 'ts' && validTS(out, ts) > base) continue;
      const line = lineOf(text, a); const before = lineSpan(text, a, b); const nb = c.stmt ? null : null;
      const bl = text.slice(before[0], before[1]); const oa = lineSpan(text, a, b); const aline = out.split('\n')[line - 1] ?? '';
      return { operator: names[k], line, before: bl, after: c.stmt && rep === null ? '(removed)' : aline, text: out };
    }
  }
  return null;
}
if (process.argv[1] && process.argv[1].replace(/\\/g, '/').endsWith('tools/plant.mjs')) {
  const a = process.argv.slice(2); const g = (f) => { const i = a.indexOf(f); return i >= 0 ? a[i + 1] : null; };
  const lang = g('--lang'), seed = +(g('--seed') ?? 1); const text = g('--file') ? fs.readFileSync(g('--file'), 'utf8') : fs.readFileSync(0, 'utf8');
  const r = plant(text.replace(/\r/g, ''), lang, seed); if (!r) { console.log(JSON.stringify({ error: 'no operator applies' })); process.exit(2); } console.log(JSON.stringify(r));
}
