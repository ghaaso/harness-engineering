# fastcheck-py.py (stdlib only): a worker kept up.  Reads JSON lines on stdin; answers one JSON line each.
#   {"file": f, "base_text": t}  -> the authors' text of f, given once: {"ok": true, "base_errors": n}
#   {"file": f, "text": t}       -> {"ok": bool, "errors": [...], "ms": float}
# Checks: the text parses; each name loaded resolves to a local, parameter, global, import, class attribute or builtin (symtable).
# Verdict relative to the authors' text: an error counts only when the same check on the authors' text of that file lacks it.
import sys, json, time, ast, symtable, builtins

SPECIAL = {'__file__', '__name__', '__doc__', '__package__', '__spec__', '__loader__', '__builtins__', '__path__', '__class__', '__module__', '__qualname__', '__annotations__', '__debug__', '__dict__'}
BUILTINS = set(dir(builtins)) | SPECIAL

def check(file, text):
    errs = []
    try:
        ast.parse(text, file)
        top = symtable.symtable(text, file, 'exec')
    except SyntaxError as e:
        return ['SyntaxError: ' + str(e.msg)]
    except Exception as e:
        return ['CheckFailed: ' + type(e).__name__]
    defs = set(); star = [False]
    def collect(t, is_module):
        for s in t.get_symbols():
            n = s.get_name()
            if is_module:
                if s.is_assigned() or s.is_imported() or s.is_namespace() or s.is_parameter(): defs.add(n)
            elif s.is_declared_global() and (s.is_assigned() or s.is_imported() or s.is_namespace()): defs.add(n)
        for c in t.get_children(): collect(c, False)
    collect(top, True)
    for node in ast.walk(ast.parse(text)):
        if isinstance(node, ast.ImportFrom) and any(a.name == '*' for a in node.names): star[0] = True
    seen = set()
    def visit(t, is_module):
        for s in t.get_symbols():
            n = s.get_name()
            if not s.is_referenced(): continue
            local = s.is_assigned() or s.is_imported() or s.is_namespace() or s.is_parameter() or s.is_free()
            if local: continue
            if not is_module and not s.is_global(): continue
            if n in defs or n in BUILTINS or star[0]: continue
            if n not in seen:
                seen.add(n); errs.append('undefined name ' + n)
        for c in t.get_children(): visit(c, False)
    visit(top, True)
    return errs

base = {}
for line in sys.stdin:
    line = line.strip()
    if not line: continue
    try:
        m = json.loads(line)
        t0 = time.perf_counter()
        if 'base_text' in m:
            base[m['file']] = set(check(m['file'], m['base_text']))
            sys.stdout.write(json.dumps({'ok': True, 'base_errors': len(base[m['file']])}) + '\n')
        else:
            if m['file'] not in base: base[m['file']] = set()
            errs = [e for e in check(m['file'], m['text']) if e not in base[m['file']]]
            sys.stdout.write(json.dumps({'ok': not errs, 'errors': errs, 'ms': round((time.perf_counter() - t0) * 1000, 2)}) + '\n')
    except Exception as e:
        sys.stdout.write(json.dumps({'ok': False, 'errors': ['worker error: ' + type(e).__name__ + ' ' + str(e)[:100]], 'ms': 0}) + '\n')
    sys.stdout.flush()
