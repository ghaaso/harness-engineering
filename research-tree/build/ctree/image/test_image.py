"""Checks that ctree-counts:1 has what stage 0 needs: Python 3.11, the four tree-sitter parsers d2-embed-gpu:4 has offline
(Python, JavaScript, TypeScript, TSX), SQLite with FTS5 (the model build's word index), and no network."""
import socket, sqlite3, sys
import tree_sitter as ts, tree_sitter_javascript as js, tree_sitter_python as py, tree_sitter_typescript as tsx


def names(lang, src):
    root = ts.Parser(ts.Language(lang)).parse(src.encode()).root_node
    out, stack = [], [root]
    while stack:
        n = stack.pop()
        if n.type in ('function_definition', 'function_declaration', 'class_declaration', 'class_definition'):
            out.append(n.child_by_field_name('name').text.decode())
        stack.extend(n.children)
    return sorted(out)


def test_python_version():
    assert sys.version_info[:2] == (3, 11)


def test_parsers_find_definitions():
    assert names(py.language(), 'def split_segments(c):\n    return c\nclass A: pass\n') == ['A', 'split_segments']
    assert names(js.language(), 'function f(a) { return a }\nclass B {}') == ['B', 'f']
    assert names(tsx.language_typescript(), 'function g(x: number): number { return x }') == ['g']
    assert names(tsx.language_tsx(), 'function H() { return <div/> }') == ['H']


def test_sqlite_has_fts5():
    con = sqlite3.connect(':memory:')
    con.execute('create virtual table w using fts5(body)')
    con.execute("insert into w values ('split segments at semicolons')")
    assert con.execute("select count(*) from w where w match 'segments'").fetchone() == (1,)


def test_network_is_off():
    try:
        socket.create_connection(('1.1.1.1', 53), timeout=2).close()
        reached = True
    except OSError:
        reached = False
    assert not reached


def test_git_runs_offline(tmp_path):
    import subprocess
    run = lambda *a: subprocess.run(['git', '-C', str(tmp_path), *a], check=True, capture_output=True, text=True).stdout
    run('init', '-q'); (tmp_path / 'a.py').write_text('x = 1\n')
    run('-c', 'user.name=t', '-c', 'user.email=t@t', 'add', 'a.py')
    run('-c', 'user.name=t', '-c', 'user.email=t@t', 'commit', '-q', '-m', 'one')
    assert run('log', '--format=%s').strip() == 'one'
