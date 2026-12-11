# spans.py (stdlib ast only): reads JSON lines {id, text} on stdin (or the file given as argv[1]); writes JSON lines
# {id, ok, error, items:[{qname, kind, first, last, bodyLine, bodyCol}]}.  kind: func (module-level def), method (def directly
# in a class), nested (def in a function), class, var.  Lines 1-based, inclusive; a def's first line is its first decorator.
import ast, sys, json

def chars_col(lines, lineno, col):
    try:
        return len(lines[lineno - 1].encode('utf-8')[:col].decode('utf-8', 'ignore'))
    except Exception:
        return col

def spans(text):
    tree = ast.parse(text)
    lines = text.split('\n')
    items = []
    def first_of(n):
        f = n.lineno
        for d in getattr(n, 'decorator_list', []):
            f = min(f, d.lineno)
        return f
    def names_of(t):
        if isinstance(t, ast.Name): return [t.id]
        if isinstance(t, (ast.Tuple, ast.List)): return [x for e in t.elts for x in names_of(e)]
        return []
    def walk(body, prefix, scope):
        for n in body:
            if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef)):
                kind = {'module': 'func', 'class': 'method', 'func': 'nested'}[scope]
                q = prefix + n.name
                b = n.body[0]
                items.append({'qname': q, 'kind': kind, 'first': first_of(n), 'last': n.end_lineno, 'bodyLine': b.lineno, 'bodyCol': chars_col(lines, b.lineno, b.col_offset)})
                walk(n.body, q + '.', 'func')
            elif isinstance(n, ast.ClassDef):
                q = prefix + n.name
                items.append({'qname': q, 'kind': 'class', 'first': first_of(n), 'last': n.end_lineno})
                walk(n.body, q + '.', 'class')
            elif isinstance(n, (ast.Assign, ast.AnnAssign, ast.AugAssign)) and scope in ('module', 'class'):
                ts = n.targets if isinstance(n, ast.Assign) else [n.target]
                for t in ts:
                    for nm in names_of(t):
                        items.append({'qname': prefix + nm, 'kind': 'var', 'first': n.lineno, 'last': n.end_lineno})
            elif scope != 'func' and isinstance(n, (ast.If, ast.Try, ast.With, ast.For, ast.While, ast.AsyncWith, ast.AsyncFor)):
                for fld in ('body', 'orelse', 'finalbody'):
                    walk(getattr(n, fld, []) or [], prefix, scope)
                for h in getattr(n, 'handlers', []) or []:
                    walk(h.body, prefix, scope)
    walk(tree.body, '', 'module')
    return items

def main():
    src = open(sys.argv[1], encoding='utf-8') if len(sys.argv) > 1 else sys.stdin
    out = open(sys.argv[2], 'w', encoding='utf-8') if len(sys.argv) > 2 else sys.stdout
    for ln in src:
        ln = ln.strip()
        if not ln: continue
        r = json.loads(ln)
        try:
            out.write(json.dumps({'id': r['id'], 'ok': True, 'items': spans(r['text'])}) + '\n')
        except Exception as e:
            out.write(json.dumps({'id': r['id'], 'ok': False, 'error': type(e).__name__ + ': ' + str(e)[:200], 'items': []}) + '\n')
main()
