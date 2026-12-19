"""Span parser (plan row C02; PD P1): one span per definition (function, method, class header), one skeleton span per
file (path, imports, signatures), line windows for files with no definitions.

Nothing here chooses a number: the window size, the window overlap and the token counter come in through ParseConfig,
which has no defaults (a missing one raises). Lines are 1-based and inclusive. Broken syntax never raises: tree-sitter
returns a tree with ERROR nodes and definitions in the valid parts are still found (the walk descends through ERROR
nodes); a file that yields no definition gets line windows.

Grammars: only those in the image offline (python, javascript, typescript, tsx). A file of another code language raises
GrammarUnavailable: the language pack downloads its other parsers on first use and the build has no network.
"""
from __future__ import annotations

import hashlib
from dataclasses import dataclass, field
from typing import Callable, Optional


class GrammarUnavailable(RuntimeError):
    pass


@dataclass(frozen=True)
class ParseConfig:
    window_lines: int
    window_overlap: int
    token_counter: Callable[[str], int]

    def __post_init__(self):
        if not isinstance(self.window_lines, int) or self.window_lines < 1:
            raise ValueError('window_lines must be an int >= 1')
        if not isinstance(self.window_overlap, int) or not 0 <= self.window_overlap < self.window_lines:
            raise ValueError('window_overlap must be an int with 0 <= overlap < window_lines')
        if not callable(self.token_counter):
            raise ValueError('token_counter must be callable')


@dataclass(frozen=True)
class Span:
    id: str
    file: str
    symbol: str          # qualified name ("Class.method"); '' for skeleton and windows
    kind: str            # function | method | class | interface | enum | type | skeleton | window
    start_line: int      # 1-based, inclusive
    end_line: int
    tokens: int
    content_hash: str    # sha256 of content
    content: str         # skeleton: synthetic text (path, imports, signatures); others: the lines verbatim


@dataclass
class ParsedFile:
    path: str
    language: Optional[str]          # None: no grammar applies (docs, config ...), line windows only
    n_lines: int
    has_errors: bool                 # the syntax tree holds ERROR or MISSING nodes
    spans: list = field(default_factory=list)
    imports: list = field(default_factory=list)   # (line, text)
    refs: list = field(default_factory=list)      # (span_id, name, line): call sites by name, unresolved


_EXT = {'py': 'python', 'pyi': 'python', 'js': 'javascript', 'jsx': 'javascript', 'mjs': 'javascript',
        'cjs': 'javascript', 'ts': 'typescript', 'mts': 'typescript', 'cts': 'typescript', 'tsx': 'tsx'}
# code languages the pack would serve after a download; offline there is no grammar for them: raise, never fall back.
_CODE_NO_GRAMMAR = {'go', 'rs', 'java', 'c', 'h', 'cc', 'cpp', 'hpp', 'cxx', 'rb', 'php', 'cs', 'kt', 'kts', 'swift',
                    'scala', 'lua', 'r', 'dart', 'ex', 'exs', 'erl', 'hs', 'ml', 'clj', 'vue', 'svelte', 'sh', 'bash',
                    'ps1', 'pl', 'm', 'mm', 'zig', 'jl'}


def _ext(path):
    base = path.rsplit('/', 1)[-1]
    return base.rsplit('.', 1)[-1].lower() if '.' in base else ''


def language_for(path):
    """'python' | 'javascript' | 'typescript' | 'tsx' | None (no grammar applies). Raises GrammarUnavailable for code in
    a language whose grammar is not installed."""
    e = _ext(path)
    if e in _EXT:
        return _EXT[e]
    if e in _CODE_NO_GRAMMAR:
        raise GrammarUnavailable(f'no offline grammar for .{e} ({path}); the language pack downloads parsers on first use')
    return None


_PARSERS = {}


def _parser(lang):
    if lang in _PARSERS:
        return _PARSERS[lang]
    import tree_sitter as ts
    if lang == 'python':
        import tree_sitter_python as m
        L = m.language()
    elif lang == 'javascript':
        import tree_sitter_javascript as m
        L = m.language()
    elif lang == 'typescript':
        import tree_sitter_typescript as m
        L = m.language_typescript()
    elif lang == 'tsx':
        import tree_sitter_typescript as m
        L = m.language_tsx()
    else:
        raise GrammarUnavailable(lang)
    _PARSERS[lang] = ts.Parser(ts.Language(L))
    return _PARSERS[lang]


# ---------------------------------------------------------------- definitions

_PY_FUNC = {'function_definition'}
_PY_CLASS = {'class_definition'}
_JS_FUNC = {'function_declaration', 'generator_function_declaration', 'function_signature'}
_JS_CLASS = {'class_declaration', 'abstract_class_declaration'}
_JS_OTHER = {'interface_declaration': 'interface', 'enum_declaration': 'enum', 'type_alias_declaration': 'type'}
_JS_METHOD = {'method_definition', 'abstract_method_signature', 'method_signature'}
_ARROW = {'arrow_function', 'function_expression', 'function', 'generator_function'}
_WRAPPERS = {'decorated_definition', 'export_statement'}
_IMPORTS = {'import_statement', 'import_from_statement', 'future_import_statement'}


class _Def:
    __slots__ = ('node', 'outer', 'kind', 'name', 'body', 'children')

    def __init__(self, node, outer, kind, name, body):
        self.node, self.outer, self.kind, self.name, self.body = node, outer, kind, name, body
        self.children = []


def _name(node, src):
    n = node.child_by_field_name('name')
    return src[n.start_byte:n.end_byte].decode('utf-8', 'replace') if n is not None else ''


def _classify(node, outer, src):
    """_Def if node is a definition, else None. outer: the wrapper node (decorators, export) whose start the span takes."""
    t = node.type
    if t in _PY_FUNC or t in _JS_FUNC:
        return _Def(node, outer, 'function', _name(node, src), node.child_by_field_name('body'))
    if t in _JS_METHOD:
        return _Def(node, outer, 'method', _name(node, src), node.child_by_field_name('body'))
    if t in _PY_CLASS or t in _JS_CLASS:
        return _Def(node, outer, 'class', _name(node, src), node.child_by_field_name('body'))
    if t in _JS_OTHER:
        return _Def(node, outer, _JS_OTHER[t], _name(node, src), node.child_by_field_name('body'))
    if t in ('lexical_declaration', 'variable_declaration'):
        for d in node.named_children:
            if d.type == 'variable_declarator':
                v = d.child_by_field_name('value')
                if v is not None and v.type in _ARROW:
                    return _Def(node, outer, 'function', _name(d, src), v.child_by_field_name('body'))
    return None


def _find(node, src, out, imports):
    """Collect definitions below node, not descending into function bodies; classes collect their members."""
    for c in node.named_children:
        if c.type in _IMPORTS:
            imports.append(c)
            continue
        if c.type in _WRAPPERS:
            inner = [x for x in c.named_children if _classify(x, c, src) is not None]
            if inner:
                _fill(_classify(inner[0], c, src), src, out, imports)
            else:
                _find(c, src, out, imports)
            continue
        d = _classify(c, None, src)
        if d is not None:
            _fill(d, src, out, imports)
        else:
            _find(c, src, out, imports)


def _fill(d, src, out, imports):
    out.append(d)
    if d.kind in ('class', 'interface') and d.body is not None:
        sub = []
        _find(d.body, src, sub, [])
        for s in sub:
            if s.kind == 'function':     # a function inside a class body is a method
                s.kind = 'method'
        d.children = sub


# ---------------------------------------------------------------- text helpers

def _lines(text):
    ls = text.split('\n')
    return [l[:-1] if l.endswith('\r') else l for l in ls]


def _rows(node):
    s = node.start_point[0]
    e = node.end_point[0]
    if node.end_point[1] == 0 and e > s:
        e -= 1
    return s + 1, e + 1


def _hash(s):
    return hashlib.sha256(s.encode('utf-8')).hexdigest()


def _sid(path, kind, sym, a, b):
    return f'{path}#{kind}:{sym}:{a}-{b}'


def _signature(d, src):
    n = d.outer or d.node
    if d.body is not None:
        raw = src[n.start_byte:d.body.start_byte].decode('utf-8', 'replace').rstrip()
    else:
        raw = src[n.start_byte:n.end_byte].decode('utf-8', 'replace').split('\n', 1)[0]
    return '\n'.join(l[:-1] if l.endswith('\r') else l for l in raw.split('\n'))


# ---------------------------------------------------------------- parse

def _window_spans(path, lines, a, b, cfg, kind='window'):
    out = []
    step = cfg.window_lines - cfg.window_overlap
    s = a
    while s <= b:
        e = min(s + cfg.window_lines - 1, b)
        content = '\n'.join(lines[s - 1:e])
        if content.strip():
            out.append(Span(_sid(path, kind, '', s, e), path, '', kind, s, e, cfg.token_counter(content),
                            _hash(content), content))
        if e >= b:
            break
        s += step
    return out


def _calls(node, src, out, skip=()):
    if node.id in skip:
        return
    if node.type in ('call', 'call_expression'):
        f = node.child_by_field_name('function')
        if f is not None:
            if f.type in ('identifier', 'property_identifier'):
                nm = f
            else:
                nm = f.child_by_field_name('attribute') or f.child_by_field_name('property')
            if nm is not None:
                out.append((src[nm.start_byte:nm.end_byte].decode('utf-8', 'replace'), node.start_point[0] + 1))
    for c in node.named_children:
        _calls(c, src, out, skip)


def parse_file(path, text, cfg):
    """Parse one file into spans. Never raises on broken syntax. Raises GrammarUnavailable for a code language with no
    grammar offline."""
    if not isinstance(cfg, ParseConfig):
        raise TypeError('cfg must be a ParseConfig')
    lang = language_for(path)
    lines = _lines(text)
    if len(lines) > 1 and lines[-1] == '':
        lines = lines[:-1]            # a final newline does not open a line
    n = len(lines) if text else 0
    pf = ParsedFile(path=path, language=lang, n_lines=n, has_errors=False)
    if lang is None:
        pf.spans = _window_spans(path, lines, 1, n, cfg) if n else []
        return pf
    src = text.encode('utf-8')
    root = _parser(lang).parse(src).root_node
    pf.has_errors = bool(root.has_error)
    defs, imps = [], []
    _find(root, src, defs, imps)
    for i in imps:
        a, b = _rows(i)
        pf.imports.append((a, '\n'.join(lines[a - 1:b])))

    spans, flat = [], []

    def emit(d, qual):
        nm = f'{qual}.{d.name}' if qual and d.name else (d.name or qual)
        a, b = _rows(d.outer or d.node)
        end = b
        if d.children:                                 # a class span ends before its first member
            first = min(_rows(c.outer or c.node)[0] for c in d.children)
            end = max(a, first - 1)
        content = '\n'.join(lines[a - 1:end])
        sp = Span(_sid(path, d.kind, nm, a, end), path, nm, d.kind, a, end, cfg.token_counter(content),
                  _hash(content), content)
        spans.append(sp)
        flat.append((d, sp))
        for c in d.children:
            emit(c, nm)

    for d in defs:
        emit(d, '')
    spans.sort(key=lambda s: (s.start_line, s.end_line))
    for d, sp in flat:
        cs = []
        _calls(d.node, src, cs, {(c.outer or c.node).id for c in d.children})
        pf.refs.extend((sp.id, nm, ln) for nm, ln in cs)

    if n:
        sk = [path] + [t for _, t in pf.imports]
        sk += [_signature(d, src) for d, _ in sorted(flat, key=lambda x: x[1].start_line)]
        content = '\n'.join(sk)
        skel = Span(_sid(path, 'skeleton', '', 1, n), path, '', 'skeleton', 1, n, cfg.token_counter(content),
                    _hash(content), content)
        pf.spans = [skel] + spans
        if not defs:
            pf.spans += _window_spans(path, lines, 1, n, cfg)
    return pf


def uncovered_ranges(pf):
    """Line ranges (a, b) inside no definition span (skeleton not counted): module-level code between definitions.
    Reported, not turned into spans: the specification does not say what to do with them."""
    covered = [False] * (pf.n_lines + 2)
    for s in pf.spans:
        if s.kind != 'skeleton':
            for i in range(s.start_line, s.end_line + 1):
                covered[i] = True
    out, a = [], None
    for i in range(1, pf.n_lines + 1):
        if not covered[i]:
            a = i if a is None else a
        elif a is not None:
            out.append((a, i - 1))
            a = None
    if a is not None:
        out.append((a, pf.n_lines))
    return out
