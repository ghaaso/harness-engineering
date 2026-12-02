"""Resolving an import statement to files of the tree, by name (PD 58, 173: "resolved by name"; no type checker, no build).

An import statement is cut into *units*, each a module name (Python: dotted, with leading dots for a relative one; JS and
TS: the quoted specifier). A unit resolves against the paths of the tree the question sees:
- status `resolved`: exactly one file matches;
- status `ambiguous`: two or more files match (the link kinds make a "name matched but unresolved" edge to each);
- status `none`: no file matches (the standard library, a package, an alias): a row is kept, no edge is made;
- status `unsupported`: the file's language has no resolution rule here (kept as a row, not dropped).

Rules, each the plain reading of "by name" (the points the text leaves open are handed back in NOTES.md):
- Python, absolute `a.b.c`: the files `a/b/c.py` or `a/b/c/__init__.py`, whole or as the tail of a path (`src/a/b/c.py`).
  `from a.b import n`: also the unit `a.b.n`, kept only when it matches a file (n may be a name, not a module).
- Python, relative (one dot per level, the first is the importing file's folder): exact paths from that folder.
- JS and TS, relative specifiers only (`./x`, `../x`): the exact path if it names a file, else the specifier with each of
  the extensions `.ts .tsx .js .jsx .mjs .cjs .mts .cts`, else `index` with each of them in the folder it names.
  A bare specifier (a package or an alias) is `none`.
"""
from __future__ import annotations

import posixpath
import re
from dataclasses import dataclass

JS_EXT = ('.ts', '.tsx', '.js', '.jsx', '.mjs', '.cjs', '.mts', '.cts')
RESOLVED, AMBIGUOUS, NONE, UNSUPPORTED = 'resolved', 'ambiguous', 'none', 'unsupported'


@dataclass(frozen=True)
class ImportUnit:
    module: str      # as written (dots included for a relative Python import)
    status: str
    targets: tuple   # sorted paths


def _status(targets) -> tuple:
    t = tuple(sorted(set(targets)))
    return (RESOLVED if len(t) == 1 else AMBIGUOUS if len(t) > 1 else NONE), t


def _clean_python(text: str) -> str:
    text = re.sub(r'\\\n', ' ', text)
    text = re.sub(r'#[^\n]*', '', text)
    text = text.replace('(', ' ').replace(')', ' ')
    return ' '.join(text.split())


class PathIndex:
    """The paths of the tree, indexed once: the set, and the paths by their last component."""

    def __init__(self, paths):
        self.set = set(paths)
        self.by_base = {}
        for p in sorted(self.set):
            self.by_base.setdefault(p.rsplit('/', 1)[-1], []).append(p)

    def tail_match(self, rel: str) -> list:
        base = rel.rsplit('/', 1)[-1]
        return [p for p in self.by_base.get(base, ()) if p == rel or p.endswith('/' + rel)]


def _py_absolute(ix, module: str) -> list:
    base = module.replace('.', '/')
    return ix.tail_match(base + '.py') + ix.tail_match(base + '/__init__.py')


def _py_relative(ix, importer: str, dots: int, module: str):
    """Exact paths from the importer's folder; None when the dots climb above the root."""
    d = importer.rsplit('/', 1)[0] if '/' in importer else ''
    for _ in range(dots - 1):
        if d == '':
            return None
        d = d.rsplit('/', 1)[0] if '/' in d else ''
    base = posixpath.join(d, *module.split('.')) if module else d
    cands = [base + '.py', posixpath.join(base, '__init__.py')] if module else [posixpath.join(base, '__init__.py')]
    return [c for c in cands if c in ix.set]


def _python_units(importer, text, ix) -> list:
    t = _clean_python(text)
    out = []
    m = re.fullmatch(r'from\s+(\.*)([\w.]*)\s+import\s+(.*)', t)
    if m:
        dots, module, names = len(m.group(1)), m.group(2), m.group(3)
        if module == '__future__' and not dots:
            return out
        names = [n.split()[0] for n in names.split(',') if n.strip() and n.split()[0] != '*']
        written = '.' * dots + module
        if dots:
            base = _py_relative(ix, importer, dots, module)
            st, tg = _status(base or [])
            out.append(ImportUnit(written, st, tg))
            for n in names:
                sub = _py_relative(ix, importer, dots, (module + '.' + n) if module else n)
                if sub:
                    st, tg = _status(sub)
                    out.append(ImportUnit(written + ('.' if module else '') + n, st, tg))
        else:
            st, tg = _status(_py_absolute(ix, module))
            out.append(ImportUnit(written, st, tg))
            for n in names:
                sub = _py_absolute(ix, module + '.' + n)
                if sub:
                    st, tg = _status(sub)
                    out.append(ImportUnit(written + '.' + n, st, tg))
        return out
    m = re.fullmatch(r'import\s+(.*)', t)
    if m:
        for part in m.group(1).split(','):
            part = part.split()
            if not part:
                continue
            module = part[0]
            st, tg = _status(_py_absolute(ix, module))
            out.append(ImportUnit(module, st, tg))
        return out
    return [ImportUnit(t, NONE, ())]   # a statement of a form not read: kept as a row, no edge


def _js_units(importer, text, ix) -> list:
    quoted = re.findall(r'''(['"])(.*?)\1''', text, flags=re.S)
    if not quoted:
        return [ImportUnit(' '.join(text.split()), NONE, ())]
    spec = quoted[-1][1]
    if not (spec.startswith('./') or spec.startswith('../') or spec in ('.', '..')):
        return [ImportUnit(spec, NONE, ())]
    d = importer.rsplit('/', 1)[0] if '/' in importer else ''
    base = posixpath.normpath(posixpath.join(d, spec))
    if base.startswith('..'):
        return [ImportUnit(spec, NONE, ())]
    if base in ix.set:
        return [ImportUnit(spec, RESOLVED, (base,))]
    cands = [base + e for e in JS_EXT if base + e in ix.set]
    if not cands:
        cands = [posixpath.join(base, 'index' + e) for e in JS_EXT if posixpath.join(base, 'index' + e) in ix.set]
    st, tg = _status(cands)
    return [ImportUnit(spec, st, tg)]


def resolve_import(importer: str, language, text: str, paths) -> list:
    """The units of one import statement of `importer` (its path), against `paths` (every file path of the tree, or a PathIndex of them)."""
    ix = paths if isinstance(paths, PathIndex) else PathIndex(paths)
    if language == 'python':
        return _python_units(importer, text, ix)
    if language in ('javascript', 'typescript', 'tsx'):
        return _js_units(importer, text, ix)
    return [ImportUnit(' '.join(text.split()), UNSUPPORTED, ())]
