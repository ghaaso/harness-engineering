// Facts from JavaScript and TypeScript content, read by TypeScript's own parser (syntax only, no type checking).
// Usage: node --permission --allow-fs-read=TS_DIR --allow-fs-read=THIS_FILE ts_facts.js TS_DIR
// stdin: one JSON line per content, {"t": text, "x": "ts" | "js"}. stdout: one JSON line per content, in order,
// {"f": [[kind, value], ...], "e": error or null, "d": "failed" when nothing could be read}.
// Kinds match the Python parser's: define (top-level names), use, import, comment; and "str", every string literal
// that is not a module name, which store.py turns into a path fact with its own PATHLIKE rule.
'use strict';
const ts = require(process.argv[2]);

// .ts may hold old-style casts (<T>x) that .tsx refuses, and .tsx holds JSX that .ts refuses: try both.
const KINDS = {ts: [ts.ScriptKind.TS, ts.ScriptKind.TSX], js: [ts.ScriptKind.JSX]};

function parse(text, x) {
  let best;
  for (const kind of KINDS[x]) {
    const sf = ts.createSourceFile('f', text, ts.ScriptTarget.Latest, true, kind);
    if (!best || sf.parseDiagnostics.length < best.parseDiagnostics.length) best = sf;
    if (!best.parseDiagnostics.length) break;
  }
  return best;
}

function facts(sf, text) {
  const out = new Map();
  const add = (k, v) => out.set(k + '\0' + v, [k, v]);
  const name = d => (d.name && ts.isIdentifier(d.name) ? d.name.text : null);
  for (const st of sf.statements) {  // module-level names, as Python's define
    if (ts.isVariableStatement(st)) {
      for (const d of st.declarationList.declarations) if (name(d)) add('define', name(d));
    } else if (ts.isFunctionDeclaration(st) || ts.isClassDeclaration(st) || ts.isInterfaceDeclaration(st) ||
               ts.isTypeAliasDeclaration(st) || ts.isEnumDeclaration(st) || ts.isModuleDeclaration(st)) {
      if (name(st)) add('define', name(st));
    } else if (ts.isExpressionStatement(st) && ts.isBinaryExpression(st.expression) &&
               st.expression.operatorToken.kind === ts.SyntaxKind.EqualsToken &&
               ts.isPropertyAccessExpression(st.expression.left)) {  // exports.x = ... / module.exports.x = ...
      const left = st.expression.left, obj = left.expression.getText(sf);
      if (obj === 'exports' || obj === 'module.exports') add('define', left.name.text);
    }
  }
  const specifiers = new Set(), comments = new Set();
  const comment = ranges => {
    for (const r of ranges || []) {
      if (!comments.has(r.pos)) { comments.add(r.pos); add('comment', text.slice(r.pos, r.end)); }
    }
  };
  const module = (node) => {
    if (node && ts.isStringLiteralLike(node)) { specifiers.add(node); add('import', node.text); }
  };
  const stack = [sf];
  while (stack.length) {  // a loop, not recursion: minified files nest deeper than the call stack allows
    const node = stack.pop();
    comment(ts.getLeadingCommentRanges(text, node.pos));
    comment(ts.getTrailingCommentRanges(text, node.end));
    if (ts.isIdentifier(node)) {
      if (node.text.length >= 3 && !ts.isDeclarationName(node)) add('use', node.text);
    } else if (ts.isStringLiteralLike(node)) {
      if (!specifiers.has(node) && node.text.length <= 200) add('str', node.text);
    } else if (ts.isImportDeclaration(node) || ts.isExportDeclaration(node)) {
      module(node.moduleSpecifier);
    } else if (ts.isExternalModuleReference(node)) {
      module(node.expression);
    } else if (ts.isCallExpression(node) && node.arguments.length &&
               (node.expression.kind === ts.SyntaxKind.ImportKeyword ||
                (ts.isIdentifier(node.expression) && node.expression.text === 'require'))) {
      module(node.arguments[0]);
    } else if (ts.isImportTypeNode(node) && ts.isLiteralTypeNode(node.argument)) {
      module(node.argument.literal);
    }
    ts.forEachChild(node, child => { stack.push(child); });
  }
  return [...out.values()];
}

let input = '';
process.stdin.setEncoding('utf8');
process.stdin.on('data', chunk => { input += chunk; });
process.stdin.on('end', () => {
  const lines = [];
  for (const line of input.split('\n')) {
    if (!line) continue;
    const {t, x} = JSON.parse(line);
    try {
      const sf = parse(t, x), d = sf.parseDiagnostics;
      const e = d.length ? '%d syntax error(s); first at line %d: %s'.replace('%d', d.length)
        .replace('%d', sf.getLineAndCharacterOfPosition(d[0].start).line + 1)
        .replace('%s', ts.flattenDiagnosticMessageText(d[0].messageText, ' ').slice(0, 200)) : null;
      lines.push(JSON.stringify({f: facts(sf, t), e}));
    } catch (err) {
      lines.push(JSON.stringify({f: [], e: String(err && err.message || err).slice(0, 200), d: 'failed'}));
    }
  }
  process.stdout.write(lines.length ? lines.join('\n') + '\n' : '');
});
