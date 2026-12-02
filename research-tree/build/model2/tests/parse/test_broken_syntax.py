"""Broken syntax still parses: no exception, the valid definitions keep their exact lines, has_errors is set, and a
file with nothing recognisable falls to line windows. Line numbers are worked by hand."""
from filefind.parse import ParseConfig, parse_file


def cfg():
    return ParseConfig(window_lines=3, window_overlap=1, token_counter=lambda s: len(s.split()))


def defs(pf):
    return [(s.symbol, s.kind, s.start_line, s.end_line) for s in pf.spans if s.kind not in ('skeleton', 'window')]


# 1 def ok(a):  2     return a  3 (blank)  4 def good(b):  5     return b  6 (blank)  7 def tail(:  8     x = (
# The two complete functions before the damage keep lines 1-2 and 4-5.
BROKEN_AFTER = 'def ok(a):\n    return a\n\ndef good(b):\n    return b\n\ndef tail(:\n    x = (\n'


def test_python_damage_at_the_end_keeps_earlier_definitions():
    pf = parse_file('b.py', BROKEN_AFTER, cfg())
    assert pf.has_errors
    got = defs(pf)
    assert ('ok', 'function', 1, 2) in got
    assert ('good', 'function', 4, 5) in got
    assert pf.spans[0].kind == 'skeleton' and pf.spans[0].end_line == 8


# 1 def a():  2     return 1  3 (blank)  4 def broken(:  5     pass  6 (blank)  7 def z(y):  8     return y
# The damaged header sits between two good functions; a is at 1-2.
BROKEN_MIDDLE = 'def a():\n    return 1\n\ndef broken(:\n    pass\n\ndef z(y):\n    return y\n'


def test_python_damage_in_the_middle_keeps_the_first_definition_and_never_raises():
    pf = parse_file('m.py', BROKEN_MIDDLE, cfg())
    assert pf.has_errors
    assert ('a', 'function', 1, 2) in defs(pf)
    # whatever tree-sitter recovers of z, a span of it never reaches outside the file or inverts
    for s in pf.spans:
        assert 1 <= s.start_line <= s.end_line <= pf.n_lines


# 1 function f(a) {  2   return a;  3 }  4 (blank)  5 function g( {  6   return 1;
def test_javascript_truncated_file():
    pf = parse_file('t.js', 'function f(a) {\n  return a;\n}\n\nfunction g( {\n  return 1;\n', cfg())
    assert pf.has_errors
    assert ('f', 'function', 1, 3) in defs(pf)


# 1 class A {  2   m() { return 1; }  3   n( {  4 }
# tree-sitter does not recover the class here (the whole class becomes an ERROR node); the complete method m inside it
# is still found, at line 2, as a bare method with no class prefix.
def test_unclosed_method_in_class_still_yields_the_complete_method():
    pf = parse_file('c.js', 'class A {\n  m() { return 1; }\n  n( {\n}\n', cfg())
    assert pf.has_errors
    assert ('m', 'method', 2, 2) in defs(pf)


# Nothing recognisable: no definition, so skeleton plus line windows; 4 lines, window 3 overlap 1 -> (1,3) (3,4).
def test_garbage_falls_to_line_windows():
    pf = parse_file('g.py', ')))\n]]]\n@@@\n$$$\n', cfg())
    assert defs(pf) == []
    assert [(s.start_line, s.end_line) for s in pf.spans if s.kind == 'window'] == [(1, 3), (3, 4)]
    assert pf.spans[0].kind == 'skeleton'


def test_binary_like_and_odd_bytes_do_not_raise():
    text = 'def f():\n    return "\u0000� x"\n\x0c\ndef g():\n    pass\n'
    pf = parse_file('o.py', text, cfg())
    names = [d[0] for d in defs(pf)]
    assert 'f' in names
    parse_file('e.ts', '\x00\x01\x02', cfg())
    parse_file('one.tsx', '<<<<<<< HEAD\nconst a = 1;\n=======\nconst a = 2;\n>>>>>>> x\n', cfg())


def test_only_whitespace_and_one_line_files():
    assert parse_file('w.py', '   \n\n', cfg()).spans[0].kind == 'skeleton'
    pf = parse_file('one.py', 'def f(): pass', cfg())
    assert defs(pf) == [('f', 'function', 1, 1)]
