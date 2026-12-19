"""Each link kind of spec M1 against a hand-worked file pair (plan row C07).

Kinds (M1): import resolved, name matched but unresolved, use, test by import, test by name, each with its direction
(ten directed kinds), and folder sibling and joint change (symmetric). The trees below are written by hand; every
expected edge is worked out in the comment above it from the rules of filefind/stores/links.py and imports.py.
"""
import pytest

from filefind.replay.driver import Commit, Touch
from filefind.stores import DIRECTED, KINDS, SYMMETRIC, build_store, neighbors, open_store
from filefind.stores import changes
from filefind.stores import text as T
from filefind.stores.imports import resolve_import

from .conftest import make_replay

PY = {
    "pkg/a.py": "from pkg.b import f\nfrom . import c\nimport os\n\n\ndef run():\n    f()\n    g()\n    h()\n",
    "pkg/b.py": "def f():\n    return 1\n",
    "pkg/c.py": "def g():\n    return 2\n",
    "other/c.py": "def g():\n    return 3\n",
    "x/m.py": "import c\n\n\ndef m():\n    return c\n",
    "tests/test_b.py": "from pkg.b import f\n\n\ndef test_f():\n    assert f() == 1\n",
    "web/b.ts": "export function bb() { return 1; }\n",
    "top.py": "from .. import x\n",
    "README.md": "# readme\n",
}


@pytest.fixture(scope="module")
def con(tmp_path_factory, cfg):
    p = tmp_path_factory.mktemp("links") / "s.sqlite"
    build_store(p, make_replay(PY), cfg)
    return open_store(p)


def _edges(con, kind):
    return con.execute("SELECT src, dst, n FROM edges WHERE kind = ? ORDER BY src, dst", (kind,)).fetchall()


def test_the_twelve_kinds():
    assert len(DIRECTED) == 10 and len(SYMMETRIC) == 2 and len(KINDS) == 12 and len(set(KINDS)) == 12


def test_import_resolved(con):
    # pkg/a.py line 1 `from pkg.b import f`: module pkg.b -> the file pkg/b.py (the tail of its path equals pkg/b.py);
    # name f is no module (pkg/b/f.py does not exist), so no second unit. Line 2 `from . import c`: one dot is
    # pkg/, module empty -> pkg/__init__.py does not exist (status none), name c -> pkg/c.py exists: edge to it.
    # `import os`: no file os.py -> none. tests/test_b.py imports pkg.b -> pkg/b.py.
    # x/m.py `import c` matches pkg/c.py and other/c.py: ambiguous, no import edge. top.py `from .. import x`: two dots at
    # the root climb above it: none.
    assert _edges(con, "import") == [("pkg/a.py", "pkg/b.py", 1), ("pkg/a.py", "pkg/c.py", 1),
                                     ("tests/test_b.py", "pkg/b.py", 1)]
    assert neighbors(con, "pkg/a.py", "import_out") == {"pkg/b.py": 1, "pkg/c.py": 1}
    assert neighbors(con, "pkg/b.py", "import_in") == {"pkg/a.py": 1, "tests/test_b.py": 1}
    assert neighbors(con, "pkg/b.py", "import_out") == {}


def test_unresolved_units_are_rows_not_missing(con):
    rows = con.execute("SELECT file, module, status, target FROM import_units ORDER BY file, line, module, target").fetchall()
    assert ("pkg/a.py", "os", "none", None) in rows
    assert ("pkg/a.py", ".", "none", None) in rows
    assert ("top.py", "..", "none", None) in rows
    assert ("x/m.py", "c", "ambiguous", "other/c.py") in rows and ("x/m.py", "c", "ambiguous", "pkg/c.py") in rows
    assert ("pkg/a.py", ".c", "resolved", "pkg/c.py") in rows


def test_name_matched_but_unresolved(con):
    # x/m.py `import c`: two files match (other/c.py, pkg/c.py) -> an edge to each. pkg/a.py calls g(), defined in
    # pkg/c.py and other/c.py (two files, neither is a.py) -> an edge to each. f() is defined once (use); h() nowhere.
    assert _edges(con, "name_unresolved") == [("pkg/a.py", "other/c.py", 1), ("pkg/a.py", "pkg/c.py", 1),
                                              ("x/m.py", "other/c.py", 1), ("x/m.py", "pkg/c.py", 1)]
    assert neighbors(con, "pkg/c.py", "name_unresolved_in") == {"pkg/a.py": 1, "x/m.py": 1}
    assert neighbors(con, "x/m.py", "name_unresolved_out") == {"other/c.py": 1, "pkg/c.py": 1}


def test_use(con):
    # pkg/a.py calls f(): defined only in pkg/b.py -> use a -> b. tests/test_b.py calls f() -> use test -> b.
    # x/m.py has no call. run, m, test_f are defined but never called.
    assert _edges(con, "use") == [("pkg/a.py", "pkg/b.py", 1), ("tests/test_b.py", "pkg/b.py", 1)]
    assert neighbors(con, "pkg/b.py", "use_in") == {"pkg/a.py": 1, "tests/test_b.py": 1}
    assert neighbors(con, "pkg/a.py", "use_out") == {"pkg/b.py": 1}


def test_test_by_import(con):
    # tests/test_b.py is a test (folder tests/) and imports pkg/b.py, which is not: one edge. pkg/a.py is no test.
    assert _edges(con, "test_import") == [("tests/test_b.py", "pkg/b.py", 1)]
    assert neighbors(con, "pkg/b.py", "test_import_in") == {"tests/test_b.py": 1}


def test_test_by_name(con):
    # core("tests/test_b.py") = "b" (stem test_b, the test_ prefix cut). Non-test files with core "b": pkg/b.py and
    # web/b.ts (any folder, any language). Nothing else is named b.
    assert _edges(con, "test_name") == [("tests/test_b.py", "pkg/b.py", 1), ("tests/test_b.py", "web/b.ts", 1)]
    assert neighbors(con, "web/b.ts", "test_name_in") == {"tests/test_b.py": 1}


def test_folder_sibling_is_symmetric(con):
    # pkg/ holds a.py, b.py, c.py; the root holds README.md and top.py; other/c.py is alone in other/.
    assert neighbors(con, "pkg/a.py", "folder_sibling") == {"pkg/b.py": 1, "pkg/c.py": 1}
    assert neighbors(con, "pkg/b.py", "folder_sibling") == {"pkg/a.py": 1, "pkg/c.py": 1}
    assert neighbors(con, "README.md", "folder_sibling") == {"top.py": 1}
    assert neighbors(con, "top.py", "folder_sibling") == {"README.md": 1}
    assert neighbors(con, "other/c.py", "folder_sibling") == {}


def test_no_self_edges(con):
    assert con.execute("SELECT count(*) FROM edges WHERE src = dst").fetchone()[0] == 0


def test_an_unknown_kind_raises(con):
    with pytest.raises(ValueError):
        neighbors(con, "pkg/a.py", "calls")


JS = {
    "web/app.ts": ("import { y } from './util';\nimport z from \"../lib/z\";\nimport React from 'react';\n"
                   "import q from './q';\nimport d from './dir';\nexport function app() { return y; }\n"),
    "web/util.ts": "export const y = 1;\n",
    "lib/z.js": "export default 1;\n",
    "web/q.ts": "export default 1;\n",
    "web/q.js": "export default 2;\n",
    "web/dir/index.ts": "export default 3;\n",
}


def test_js_and_ts_specifiers(tmp_path, cfg):
    # './util' from web/app.ts: web/util + one of the extensions: web/util.ts only. '../lib/z': lib/z.js. 'react': a bare
    # specifier, none. './q': web/q.ts and web/q.js both exist -> ambiguous (a name_unresolved edge to each). './dir':
    # web/dir is no file; web/dir.ext none; web/dir/index.ts exists.
    build_store(tmp_path / "s.sqlite", make_replay(JS), cfg)
    c = open_store(tmp_path / "s.sqlite")
    assert _edges(c, "import") == [("web/app.ts", "lib/z.js", 1), ("web/app.ts", "web/dir/index.ts", 1),
                                   ("web/app.ts", "web/util.ts", 1)]
    assert _edges(c, "name_unresolved") == [("web/app.ts", "web/q.js", 1), ("web/app.ts", "web/q.ts", 1)]
    assert c.execute("SELECT status FROM import_units WHERE module = 'react'").fetchall() == [("none",)]


@pytest.mark.parametrize("importer,lang,text,paths,expect", [
    # relative one dot from pkg/sub/m.py: pkg/sub/n.py
    ("pkg/sub/m.py", "python", "from .n import k", ["pkg/sub/n.py", "pkg/n.py"], [(".n", "resolved", ("pkg/sub/n.py",))]),
    # two dots: pkg/n.py, and the name k is no submodule (pkg/n/k.py absent)
    ("pkg/sub/m.py", "python", "from ..n import k", ["pkg/sub/n.py", "pkg/n.py"], [("..n", "resolved", ("pkg/n.py",))]),
    # a package: import pkg.sub finds pkg/sub/__init__.py
    ("m.py", "python", "import pkg.sub", ["pkg/sub/__init__.py"], [("pkg.sub", "resolved", ("pkg/sub/__init__.py",))]),
    # multi-line with parentheses and an alias
    ("m.py", "python", "from a import (\n    b as bb,\n    c,\n)", ["a.py"], [("a", "resolved", ("a.py",))]),
    # a source root: src/a/b.py is the tail match for a.b
    ("m.py", "python", "import a.b", ["src/a/b.py"], [("a.b", "resolved", ("src/a/b.py",))]),
    # __future__ is not a file and not a unit
    ("m.py", "python", "from __future__ import annotations", ["x.py"], []),
    # a language with no rule
    ("m.go", "go", 'import "fmt"', ["fmt.go"], [('import "fmt"', "unsupported", ())]),
])
def test_resolution_cases(importer, lang, text, paths, expect):
    got = [(u.module, u.status, u.targets) for u in resolve_import(importer, lang, text, paths)]
    assert got == expect


def test_test_file_rule_and_core_name_by_hand():
    # the rule of u4lib: a test is under a tests/, test/, __tests__/ or spec/ folder, or named test_*, tests.py, *_test.ext,
    # *_tests.ext, *.test.ext, *.spec.ext. core: the stem (name up to the first dot, lower case) without a test_ prefix or
    # a _test(s) suffix.
    yes = ["tests/x.py", "a/test/x.py", "src/__tests__/x.js", "spec/x.rb", "test_x.py", "tests.py", "x_test.go",
           "x_tests.py", "x.test.ts", "x.spec.ts"]
    no = ["calc/core.py", "contest.py", "x.py", "latest/x.py", "docs/testing.md"]
    assert all(T.is_test(p) for p in yes)
    assert not any(T.is_test(p) for p in no)
    assert [T.core(p) for p in ["tests/test_core.py", "Core_Test.py", "core.test.ts", "core_tests.py", "core.py"]] == \
           ["core"] * 5


# --- joint change: hand-worked events ---------------------------------------------------------------------------------
ASKED = "2025-06-01T00:00:00.000000Z"


def _c(sha, parents, when):
    return Commit(sha * 40, tuple(p * 40 for p in parents), when, when, f"commit {sha}\n")


def _t(sha, parent, path, old=None, change="M"):
    return Touch(sha * 40, (parent * 40) if parent else None, path, old, change, None, 1, 0)


def test_joint_change_kernel_by_hand(tmp_path, cfg):
    # Moments are counted back from ASKED = 2025-06-01T00:00:00Z.
    # e1 (a): touches a.py, b.py: n = 2, 365 days before ASKED (2024-06-01T00:00:00Z): kernel 1/2 * 0.5^(365/365) = 0.25.
    # e2 (b): touches a.py, b.py, c.py: n = 3, 730 days before (2023-06-02T00:00:00Z): 1/3 * 0.5^2 = 1/12 = 0.083333...
    # e3 (c): a merge (two parents) touching a.py, b.py against each parent: not an event (M1), counts nowhere.
    # e4 (d): a rename x.py -> y.py plus a change of a.py: two rows, n = 2, dated one day after ASKED (clock skew): the
    #         age is clamped to 0, kernel 1/2 * 1 = 0.5. y.py is the partner, x.py is not.
    # pair (a.py, b.py): events e1, e2 -> 2 events; sum 1/n = 1/2 + 1/3 = 5/6; kernel 0.25 + 1/12 = 1/3.
    # pair (a.py, c.py): e2 only: 1 event, 1/3, 1/12. pair (a.py, y.py): e4 only: 1 event, 1/2, 0.5.
    commits = [_c("a", [], "2024-06-01T00:00:00.000000Z"), _c("b", ["a"], "2023-06-02T00:00:00.000000Z"),
               _c("c", ["a", "b"], "2025-01-01T00:00:00.000000Z"), _c("d", ["c"], "2025-06-02T00:00:00.000000Z")]
    touches = [_t("a", None, "a.py", change="A"), _t("a", None, "b.py", change="A"),
               _t("b", "a", "a.py"), _t("b", "a", "b.py"), _t("b", "a", "c.py", change="A"),
               _t("c", "a", "a.py"), _t("c", "a", "b.py"), _t("c", "b", "a.py"), _t("c", "b", "b.py"),
               _t("d", "c", "a.py"), _t("d", "c", "y.py", old="x.py", change="R")]
    build_store(tmp_path / "j.sqlite", make_replay({"a.py": "", "b.py": "", "c.py": "", "y.py": ""}, commits, touches), cfg)
    c = open_store(tmp_path / "j.sqlite")
    pairs = changes.joint_pairs(c, ["a.py"], ASKED)
    assert set(pairs) == {("a.py", "b.py"), ("a.py", "c.py"), ("a.py", "y.py")}
    ab, ac, ay = pairs[("a.py", "b.py")], pairs[("a.py", "c.py")], pairs[("a.py", "y.py")]
    assert (ab.events, ac.events, ay.events) == (2, 1, 1)
    assert ab.sum_inv_n == pytest.approx(5 / 6) and ac.sum_inv_n == pytest.approx(1 / 3) and ay.sum_inv_n == 0.5
    # the ages come from calendar days: 2024-06-01 to 2025-06-01 is 365 days, 2023-06-02 to 2025-06-01 is 730
    assert ab.kernel == pytest.approx(0.25 + 1 / 12) and ac.kernel == pytest.approx(1 / 12) and ay.kernel == 0.5
    assert neighbors(c, "a.py", "joint_change", ASKED) == {"b.py": pytest.approx(1 / 3), "c.py": pytest.approx(1 / 12),
                                                          "y.py": 0.5}
    # symmetric: from b.py, a.py comes back with the same weight (e1 and e2 touch both)
    assert neighbors(c, "b.py", "joint_change", ASKED)["a.py"] == pytest.approx(1 / 3)
    with pytest.raises(ValueError):
        neighbors(c, "a.py", "joint_change")
    with pytest.raises(ValueError):
        changes.joint_pairs(c, ["a.py"], None)
