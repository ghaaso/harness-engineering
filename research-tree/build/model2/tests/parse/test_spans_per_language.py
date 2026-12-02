"""Expected spans for a file per language. Every expected line number is worked by hand from the numbered source in the
test's comment, not copied from the parser's output."""
import pytest

from filefind.parse import GrammarUnavailable, ParseConfig, language_for, parse_file, uncovered_ranges


def cfg(window_lines=2, window_overlap=1):
    return ParseConfig(window_lines=window_lines, window_overlap=window_overlap,
                       token_counter=lambda s: len(s.split()))


def by(pf, kind):
    return [(s.symbol, s.start_line, s.end_line) for s in pf.spans if s.kind == kind]


# Python, numbered:
#  1 import os            2 from a import b      3 (blank)             4 X = 1               5 (blank)
#  6 def f(a, b):         7     return g(a)      8 (blank)             9 @deco
# 10 class C:            11     """doc"""      12     y = 2          13     def m(self):
# 14         return self.n()   15 (blank)       16     @staticmethod  17     def n():       18         pass
PY = ('import os\nfrom a import b\n\nX = 1\n\ndef f(a, b):\n    return g(a)\n\n@deco\nclass C:\n    """doc"""\n'
      '    y = 2\n    def m(self):\n        return self.n()\n\n    @staticmethod\n    def n():\n        pass\n')


def test_python_definitions():
    pf = parse_file('pkg/m.py', PY, cfg())
    assert pf.language == 'python' and pf.n_lines == 18 and not pf.has_errors
    assert by(pf, 'function') == [('f', 6, 7)]
    # the decorator line belongs to the class span; the class span ends before its first member (line 13)
    assert by(pf, 'class') == [('C', 9, 12)]
    # method n starts at its decorator, line 16
    assert by(pf, 'method') == [('C.m', 13, 14), ('C.n', 16, 18)]
    assert by(pf, 'window') == []          # the file has definitions: no line windows


def test_python_skeleton_span():
    pf = parse_file('pkg/m.py', PY, cfg())
    sk = [s for s in pf.spans if s.kind == 'skeleton']
    assert len(sk) == 1 and (sk[0].start_line, sk[0].end_line) == (1, 18)
    # path, the two imports, then the signatures in source order (a node's own start column drops its indentation)
    assert sk[0].content == ('pkg/m.py\nimport os\nfrom a import b\ndef f(a, b):\n@deco\nclass C:\n'
                             'def m(self):\n@staticmethod\n    def n():')
    assert pf.imports == [(1, 'import os'), (2, 'from a import b')]
    assert sk[0].tokens == len(sk[0].content.split())


def test_python_module_code_is_reported_not_spanned():
    pf = parse_file('pkg/m.py', PY, cfg())
    # lines 1-5 (imports, X, blanks), 8 and 15 are in no definition span
    assert uncovered_ranges(pf) == [(1, 5), (8, 8), (15, 15)]


def test_python_refs_by_name():
    pf = parse_file('pkg/m.py', PY, cfg())
    names = sorted((n, ln) for _, n, ln in pf.refs)
    assert names == [('g', 7), ('n', 14)]


# JavaScript, numbered:
#  1 import x from 'x';   2 export function a(p) {  3   return b(p);  4 }  5 const c = (q) => q + 1;
#  6 class K {            7   constructor() {}      8   go() {        9     this.run();   10   }   11 }
JS = ("import x from 'x';\nexport function a(p) {\n  return b(p);\n}\nconst c = (q) => q + 1;\n"
      "class K {\n  constructor() {}\n  go() {\n    this.run();\n  }\n}\n")


def test_javascript_definitions_and_skeleton():
    pf = parse_file('web/k.js', JS, cfg())
    assert pf.language == 'javascript' and pf.n_lines == 11 and not pf.has_errors
    assert by(pf, 'function') == [('a', 2, 4), ('c', 5, 5)]      # export wrapper starts the span at line 2
    assert by(pf, 'class') == [('K', 6, 6)]                      # first member at line 7
    assert by(pf, 'method') == [('K.constructor', 7, 7), ('K.go', 8, 10)]
    sk = [s for s in pf.spans if s.kind == 'skeleton'][0]
    assert (sk.start_line, sk.end_line) == (1, 11)
    assert sk.content == ("web/k.js\nimport x from 'x';\nexport function a(p)\nconst c = (q) =>\nclass K\n"
                          "constructor()\ngo()")
    assert sorted((n, ln) for _, n, ln in pf.refs) == [('b', 3), ('run', 9)]


# TypeScript, numbered:
#  1 interface I {  2   x: number;  3 }  4 export type T = string;  5 enum E { A, B }
#  6 function f(a: number): number {  7   return a;  8 }
TS = ('interface I {\n  x: number;\n}\nexport type T = string;\nenum E { A, B }\n'
      'function f(a: number): number {\n  return a;\n}\n')


def test_typescript_definitions():
    pf = parse_file('src/t.ts', TS, cfg())
    assert pf.language == 'typescript'
    assert by(pf, 'interface') == [('I', 1, 3)]
    assert by(pf, 'type') == [('T', 4, 4)]
    assert by(pf, 'enum') == [('E', 5, 5)]
    assert by(pf, 'function') == [('f', 6, 8)]
    sk = [s for s in pf.spans if s.kind == 'skeleton'][0]
    assert sk.content == 'src/t.ts\ninterface I\nexport type T = string;\nenum E\nfunction f(a: number): number'


def test_tsx_parses_jsx():
    # 1 export const App = () => {  2   return <div>hi</div>;  3 };
    pf = parse_file('src/App.tsx', 'export const App = () => {\n  return <div>hi</div>;\n};\n', cfg())
    assert pf.language == 'tsx' and not pf.has_errors
    assert by(pf, 'function') == [('App', 1, 3)]


# Line windows. A 5-line file with no definitions, window 2 overlap 1: step 1 -> (1,2) (2,3) (3,4) (4,5).
def test_line_windows_overlapping():
    pf = parse_file('docs/a.md', 'l1\nl2\nl3\nl4\nl5\n', cfg(2, 1))
    assert pf.language is None
    assert by(pf, 'window') == [('', 1, 2), ('', 2, 3), ('', 3, 4), ('', 4, 5)]
    assert pf.spans[0].content == 'l1\nl2'


# 7 lines, window 3 overlap 0 -> (1,3) (4,6) (7,7): the short last window is kept.
def test_line_windows_last_window_short():
    pf = parse_file('notes.txt', '\n'.join(f'w{i}' for i in range(1, 8)), cfg(3, 0))
    assert by(pf, 'window') == [('', 1, 3), ('', 4, 6), ('', 7, 7)]


def test_python_file_without_definitions_gets_skeleton_and_windows():
    # 1 import os  2 A = 1  3 B = 2   window 2 overlap 0 -> (1,2) (3,3)
    pf = parse_file('c.py', 'import os\nA = 1\nB = 2\n', cfg(2, 0))
    assert [s.kind for s in pf.spans] == ['skeleton', 'window', 'window']
    assert by(pf, 'window') == [('', 1, 2), ('', 3, 3)]
    assert pf.spans[0].content == 'c.py\nimport os'


def test_blank_windows_dropped_and_empty_file():
    assert parse_file('x.md', '', cfg()).spans == []
    pf = parse_file('x.md', 'a\n\n\n\nb\n', cfg(2, 0))     # windows (1,2) (3,4) (5,5); (3,4) is blank
    assert by(pf, 'window') == [('', 1, 2), ('', 5, 5)]


def test_span_content_is_the_source_lines_and_hash_follows_content():
    pf = parse_file('pkg/m.py', PY, cfg())
    src = PY.split('\n')
    for s in pf.spans:
        if s.kind in ('function', 'method', 'class'):
            assert s.content == '\n'.join(src[s.start_line - 1:s.end_line])
    f = [s for s in pf.spans if s.symbol == 'f'][0]
    edited = parse_file('pkg/m.py', PY.replace('g(a)', 'h(a)'), cfg())
    f2 = [s for s in edited.spans if s.symbol == 'f'][0]
    assert f.content_hash != f2.content_hash
    g = [s for s in pf.spans if s.symbol == 'C.n'][0]
    assert g.content_hash == [s for s in edited.spans if s.symbol == 'C.n'][0].content_hash


def test_crlf_lines_match():
    pf = parse_file('m.py', PY.replace('\n', '\r\n'), cfg())
    assert by(pf, 'function') == [('f', 6, 7)]
    assert '\r' not in pf.spans[1].content


def test_deterministic():
    a = parse_file('pkg/m.py', PY, cfg())
    b = parse_file('pkg/m.py', PY, cfg())
    assert a == b


def test_language_without_offline_grammar_raises():
    with pytest.raises(GrammarUnavailable):
        parse_file('main.go', 'package main\nfunc f() {}\n', cfg())
    with pytest.raises(GrammarUnavailable):
        language_for('a/b.rs')
    assert language_for('a/b.json') is None


def test_config_has_no_defaults_and_validates():
    with pytest.raises(TypeError):
        ParseConfig()
    with pytest.raises(ValueError):
        ParseConfig(window_lines=3, window_overlap=3, token_counter=len)
    with pytest.raises(ValueError):
        ParseConfig(window_lines=0, window_overlap=0, token_counter=len)
    with pytest.raises(TypeError):
        parse_file('a.py', 'x', None)
