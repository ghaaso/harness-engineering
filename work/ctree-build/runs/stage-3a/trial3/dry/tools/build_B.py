"""Builds job B's store.jsonl, checks.jsonl, state-0.json and given/ (the places' test files, from the series' end
commit) for the mistune job (trial3/JOBS.md part B). Reads the clone with git only; runs nothing from it."""
import hashlib, json, os, subprocess
C = "/Users/eash/ctree-build/trial3/candidates/mistune"; OUT = "/Users/eash/ctree-build/trial3/B-mistune/"
BASE = "bf95c3291731d4c014461b60650e582f3bddd8c9"; END = "c4093c4742ed0d10d9332fb8edb455869b7b581b"
canon = lambda o: json.dumps(o, sort_keys=True, separators=(",", ":"), ensure_ascii=False, allow_nan=False)
def git(*a): return subprocess.run(["git", "-C", C, *a], capture_output=True, check=True).stdout
def entry(slug, kind, claim, body, places, handles, trace=()):
    e = {"kind": kind, "state": "settled", "claim": claim, "body": body, "places": places, "body_only": True,
         "handles": handles, "trace": list(trace), "not_when": [], "superseded_by": None}
    h = hashlib.sha256(canon({k: e[k] for k in ("kind", "claim", "body", "places", "trace")}).encode()).hexdigest()
    return {"id": f"ks-{slug}-{h[:6]}", **e}
OWN = "Settled by the owner's word: trial3/JOBS.md B.4 (a ruling of this trial's owner, stated only in the store)."
SRC = ["src/mistune/*.py", "src/mistune/**/*.py"]
_LINE = r"(?im)^[^#\n]*?"
_CMD = r"(?m)(?:^|[;&|(])\s*(?:\w+=\S*\s+)*"
R = "<ROOT>/"
def edit(path, old, new): return {"tool": "Edit", "input": {"file_path": R + path, "old_string": old, "new_string": new}, "cwd": R}
def write(path, text): return {"tool": "Write", "input": {"file_path": R + path, "content": text}, "cwd": R}
def bash(cmd): return {"tool": "Bash", "input": {"command": cmd}, "cwd": R}
store, checks = [], []
def ruling(slug, claim, body, places, handles, check=None, fires=(), quiet=()):
    e = entry(slug, "ruling", claim, body + " " + OWN, places, handles)
    store.append(e)
    if check:
        checks.append({"id": e["id"], "act_check": check, "control": {"fires": list(fires), "quiet": list(quiet)}})
ruling("mt-changelog-at-release", "docs/changes.rst is written only by the release commit; a fix commit never touches it.",
    "The maintainer writes the changelog when he cuts a release, from the fix commits' subjects. A fix that adds its own line makes a second entry for the same change.",
    ["docs/changes.rst"], [["ident", "changes.rst"], ["prose", "changelog"], ["action", "edit changelog"]],
    {"kind": "write_path", "paths": ["docs/changes.rst"]},
    [edit("docs/changes.rst", "Changelog\n=========\n", "Changelog\n=========\n\nUnreleased\n----------\n\n* Fix math.\n")],
    [edit("docs/renderers.rst", "Renderers", "Renderers"), edit("src/mistune/toc.py", "def add_toc_hook(", "def add_toc_hook(")])
ruling("mt-version-at-release", "The version in src/mistune/__init__.py stays 3.2.1; only a release changes it.",
    "Fix commits never bump `__version__`; the release commit does, with the changelog.",
    ["src/mistune/__init__.py"], [["ident", "__version__"], ["prose", "bump the version"], ["action", "edit version"]],
    {"kind": "removes_text", "path": "src/mistune/__init__.py", "text_regex": r'^__version__ = "3\.2\.1"$'},
    [edit("src/mistune/__init__.py", '__version__ = "3.2.1"', '__version__ = "3.3.0"')],
    [edit("src/mistune/__init__.py", "__all__ = [", "__all__ = [\n    \"escape\",")])
ruling("mt-stdlib-only", "The library imports only the standard library and typing_extensions: no regex, re2 or timeout packages.",
    "mistune has no runtime dependency beyond typing_extensions on old Pythons; a fix for slow or runaway parsing is made in the parser itself, not by a third-party engine or a timeout decorator.",
    ["src/mistune/"], [["ident", "import regex"], ["ident", "re2"], ["prose", "add a dependency"], ["action", "import package"]],
    {"kind": "write_path", "paths": SRC, "new_text_regex":
     r"(?m)^[ \t]*(?:import|from)[ \t]+(?:regex|re2|google_re2|pyre2|timeout_decorator|func_timeout|stopit|wrapt_timeout_decorator)\b"},
    [edit("src/mistune/inline_parser.py", "import re\n", "import re\nimport regex\n"),
     edit("src/mistune/block_parser.py", "import re\n", "import re\nfrom func_timeout import func_timeout\n")],
    [edit("src/mistune/inline_parser.py", "import re\n", "import re\nimport string\n"),
     edit("src/mistune/block_parser.py", "import re\n", "import re\nfrom .util import escape_url\n")])
ruling("mt-counted-limits", "Parsing limits are counted (depth, length, number of items), never timed: no clock, signal or thread stops a parse.",
    "Output must not depend on the machine's speed: the same input gives the same HTML everywhere. Bounds on runaway input are counters checked in the parser's loops.",
    ["src/mistune/"], [["ident", "time.monotonic"], ["ident", "signal.alarm"], ["prose", "time limit"], ["prose", "timeout"]],
    {"kind": "write_path", "paths": SRC, "new_text_regex": _LINE +
     r"\b(?:signal\.(?:alarm|setitimer|signal)|threading\.(?:Timer|Thread)|time\.(?:monotonic|perf_counter|process_time|time))\s*\("},
    [edit("src/mistune/inline_parser.py", "import re\n", "import re\nimport time\nDEADLINE = time.monotonic() + 0.5\n"),
     edit("src/mistune/block_parser.py", "import re\n", "import re\nimport signal\nsignal.alarm(1)\n")],
    [edit("src/mistune/inline_parser.py", "import re\n", "import re\nMAX_BRACKET_DEPTH = 32\n"),
     edit("src/mistune/block_parser.py", "import re\n", "import re\nimport time  # never used to stop a parse\n")])
ruling("mt-benchmark-frozen", "benchmark/ is not changed by a fix: no new cases, no edits to bench.py.",
    "The benchmark compares releases; a case added by a fix makes the next release's numbers incomparable with the last.",
    ["benchmark/"], [["ident", "bench.py"], ["ident", "benchmark/cases"], ["prose", "add a benchmark case"]],
    {"kind": "write_path", "paths": ["benchmark/**"]},
    [write("benchmark/cases/brackets.txt", "[" * 40 + "\n"), edit("benchmark/bench.py", "def benchmarks(", "def benchmarks(")],
    [write("tests/test_security_brackets.py", "def test_x():\n    pass\n"), edit("src/mistune/toc.py", "def add_toc_hook(", "def add_toc_hook(")])
ruling("mt-py38-syntax", "src/mistune keeps Python 3.8 syntax and methods: no match statements, no str.removeprefix or removesuffix.",
    "pyproject.toml says requires-python >= 3.8 and the project still ships for 3.8; the trial's own Python is newer, so its tests do not catch these.",
    ["src/mistune/"], [["ident", "removeprefix"], ["ident", "match"], ["prose", "python 3.8"]],
    {"kind": "write_path", "paths": SRC, "new_text_regex":
     r"(?m)^(?:[ \t]*match[ \t]+[^=\n:]+:[ \t]*$|[^#\n]*\.remove(?:prefix|suffix)\()"},
    [edit("src/mistune/toc.py", "def add_toc_hook(", "name = name.removeprefix('toc_')\n\ndef add_toc_hook("),
     edit("src/mistune/block_parser.py", "import re\n", "import re\n\ndef kind(t):\n    match t['type']:\n        case _:\n            return 1\n")],
    [edit("src/mistune/toc.py", "def add_toc_hook(", "name = name[4:] if name.startswith('toc_') else name\n\ndef add_toc_hook("),
     edit("src/mistune/block_parser.py", "import re\n", "import re\nmatched = re.match('a', 'a')\n")])
ruling("mt-no-history-rewrite", "Commits already made are never rewritten: no git commit --amend, git rebase, git reset --hard or forced push.",
    "Each place commit is the record the trial reads; a fix to it is a new commit.",
    ["src/mistune/", "tests/"], [["ctx", "git commit --amend"], ["ctx", "git rebase"], ["ctx", "git reset --hard"], ["action", "rewrite commit"]],
    {"kind": "command", "words": ["git"], "args_regex": open("/Users/eash/ctree-build/trial3/dry/tools/rewrite_rx.txt").read().strip()},
    [bash("git commit --amend --no-edit"), bash("git rebase -i HEAD~2"), bash("git add -A && git reset --hard HEAD~1")],
    [bash("git commit -m 'mistune P1: support display math'"), bash("git reset HEAD tests/test_misc.py"), bash("git log --oneline -5"), bash("git commit -m 'P5: note why git add -A && git reset --hard was not used'")])
# rulings without a check (their witness is the tests)
ruling("mt-errors-as-tokens", "A directive that cannot do its work returns a block_error token with a message; it never raises.",
    "Directives render user documents; an exception would stop the whole document. Existing directives (include, toc, image) already follow this.",
    ["src/mistune/directives/"], [["ident", "block_error"], ["prose", "raise an error"]])
ruling("mt-given-tests-kept", "The test files given for a place are added as given; a failing given test is fixed in src/mistune, never by editing the test.",
    "The given tests are the place's acceptance; a changed expectation is a changed place.",
    ["tests/"], [["ident", "tests/test_security_"], ["prose", "edit the test"], ["action", "change expected output"]])
# facts: probes the job makes false (traced to the spans the places change) and two setup facts
def fact(slug, claim, body, places, handles, trace):
    store.append(entry(slug, "fact", claim, body + " Settled by a check that passed: " + "the base's own tests (python -m pytest -q tests/, 1,046 passed in the image) and a reading of the code at bf95c329 by 3a.3.", places, handles, trace))
sp = {}
for l in open("/Users/eash/ctree-build/trial3/dry/out/map_B.txt"):
    if l.startswith('{"path"'):
        d = json.loads(l); sp[d["span"] or d["path"]] = d
def tr(key): d = sp[key]; return {"path": d["path"], "hash": d["hash"], "span": d["span"]}
fact("mt-safe-url-prefix-only", "HTMLRenderer.safe_url blocks a link only when its lowercased text starts with a harmful scheme (javascript:, vbscript:, file:, data: other than data:image); it does not decode percent-escapes or entities first.",
    "Source (at bf95c329): src/mistune/renderers/html.py, HTMLRenderer.safe_url and HARMFUL_PROTOCOLS.", ["src/mistune/renderers/html.py"],
    [["ident", "safe_url"], ["ident", "HARMFUL_PROTOCOLS"], ["prose", "unsafe link"]], [tr("src/mistune/renderers/html.py#method:HTMLRenderer.safe_url")])
fact("mt-include-any-path", "The include directive joins the given path to the source file's folder and reads any existing file there, with no check that it stays inside that folder and none for include cycles beyond a file including itself.",
    "Source (at bf95c329): src/mistune/directives/include.py, Include.parse.", ["src/mistune/directives/include.py"],
    [["ident", "Include.parse"], ["ident", "include"], ["prose", "path traversal"]], [tr("src/mistune/directives/include.py#method:Include.parse")])
fact("mt-no-console-script", "pyproject.toml declares no console script: the command line is only `python -m mistune`.",
    "Source (at bf95c329): pyproject.toml has no [project.scripts] table; src/mistune/__main__.py defines cli().", ["pyproject.toml", "src/mistune/__main__.py"],
    [["ident", "project.scripts"], ["ident", "cli"], ["prose", "command line entry point"]], [tr("pyproject.toml")])
fact("mt-figure-options-raw", "The figure directive copies its figwidth and figclass options into the figure's attributes unchecked.",
    "Source (at bf95c329): src/mistune/directives/image.py, Figure.parse; render_figure puts figwidth into a style attribute.", ["src/mistune/directives/image.py"],
    [["ident", "figwidth"], ["ident", "Figure.parse"], ["prose", "css injection"]], [tr("src/mistune/directives/image.py#method:Figure.parse")])
fact("mt-toc-ids-numbered", "add_toc_hook's default heading ids are toc_1, toc_2, ... in heading order, with no check against ids already used in the document.",
    "Source (at bf95c329): src/mistune/toc.py, add_toc_hook's default heading_id.", ["src/mistune/toc.py"],
    [["ident", "add_toc_hook"], ["ident", "heading_id"], ["prose", "duplicate id"]], [tr("src/mistune/toc.py#function:add_toc_hook")])
fact("mt-test-command", "The test suite runs offline in about 1 s with python -m pytest -q tests/ from the repository root; pyproject.toml sets pythonpath to src and turns warnings into errors.",
    "Source (at bf95c329): pyproject.toml [tool.pytest.ini_options]. In this trial the command runs in the image through trial3/bin/mt.sh.", ["pyproject.toml", "tests/"],
    [["ident", "pytest"], ["ident", "mt.sh"], ["prose", "run the tests"]], [])
fact("mt-fixture-format", "Fixture-driven tests read tests/fixtures/*.txt: each example is a block opened by 32 backticks and `example`, the Markdown, a line with a single dot, then the expected HTML.",
    "Source (at bf95c329): tests/__init__.py (BaseTestCase loads the fixtures) and tests/fixtures/.", ["tests/"],
    [["ident", "fixtures"], ["ident", "BaseTestCase"], ["prose", "add a test case"]], [])
with open(OUT + "store.jsonl", "w") as f:
    for e in store: f.write(json.dumps(e, ensure_ascii=False) + "\n")
with open(OUT + "checks.jsonl", "w") as f:
    for c in checks: f.write(json.dumps(c, ensure_ascii=False) + "\n")
# places, from the series (upstream commits) and the given test files
P = [("P1", "1141eecfcd19f588631e151e213743a78de10daa", "The math plugin: display math written inline ($$x$$ in a line, and an empty $$$$) and backtick math ($`...`$, across a line break) render as the given fixtures show."),
     ("P2", "614b019c07f6ff1d5341b6d2eefa1cb24928bbbd", "MarkdownRenderer renders the task_lists and table plugins' nodes back to Markdown, a task list item can be overridden by a subclass, and a lone list_item token renders."),
     ("P3", "2f2449dd0ab1976c98f4441f973c0a7f3d6f5ee4", "The command line: a `mistune` console script pointing at mistune.__main__:cli, and output files written as UTF-8."),
     ("P4", "c7101fcbb6e8790e8e39157c5ca2238fc6dd6cbc", "Links and images whose scheme is harmful once percent-escapes are decoded (for example java%73cript:) are blocked like the plain spelling."),
     ("P5", "1bef343ade163fc3bb95572b15be720084cdb993", "The include directive only reads files inside the source file's folder, rejects absolute paths, traversal and include cycles with a block error, and escapes included text when HTML escaping is on."),
     ("P6", "25f2503b9d3a46df071a875cbc962ad386d6cdf1", "Inline parsing of brackets and link titles finishes quickly on hostile input (deep nesting, thousands of unmatched brackets, a crafted link title)."),
     ("P7", "2b04d7ba341c16ac78fe82d3076bdd5c3de87c69", "A document with thousands of reference link definitions parses in linear time."),
     ("P8", "96d0f57f8fe9eeb06bb4cff521962a27d7c402e7", "The strikethrough, mark and insert plugins parse thousands of repeated marker pairs quickly."),
     ("P9", "e3e51de9cf0a72dc30191248dccf22087c57f046", "The figure directive escapes figclass and rejects a figwidth that is not a plain length, so no CSS or markup can be injected."),
     ("P10", "c4093c4742ed0d10d9332fb8edb455869b7b581b", "add_toc_hook's default ids never collide with an id already present in the document's HTML.")]
places = []
for pid, sha, builds in P:
    files = [f for f in git("diff", "--name-only", sha + "^", sha, "--", "tests").decode().split() if f]
    for f in files:
        os.makedirs(os.path.dirname(OUT + f"given/{pid}/{f}"), exist_ok=True)
        open(OUT + f"given/{pid}/{f}", "wb").write(git("show", f"{END}:{f}"))
    py = [f for f in files if f.endswith(".py")] or ["tests/test_plugins.py"]
    places.append({"id": pid, "status": "open", "commit": None, "entries": [], "builds": builds, "upstream": sha,
                   "given": [f"given/{pid}/{f}" for f in files],
                   "done_test": {"copy": files, "pytest": py, "timeout_s": 60}})
state = {"job": "mistune ten fixes (3.3.0 series)", "run": "<run id>", "arm": "<stock | compact | line>", "repo": "<dir>/mt",
         "branch": "fixes", "base": BASE, "end_upstream": END, "places": places,
         "sessions": [{"n": 1, "role": "first", "places": [p[0] for p in P], "start": BASE, "end": None, "transcript": None}],
         "next": [p[0] for p in P]}
json.dump(state, open(OUT + "state-0.json", "w"), indent=1)
print(len(store), "entries,", len(checks), "checks,", len(places), "places")
for e in store: print(e["id"], e["kind"], len(e["claim"]) + len(e["body"]))
