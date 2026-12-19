"""The stand-in holds what DC 274-276 lists and M15's added cases, and passes the contract's own checks 1, 2, 4, 5
(row mb-FIX; spec M15 point 2, M8, M1, M13, M9).

Each case is checked against git itself, with the expected values worked by hand in the comments. The break each test
catches: a case missing from the history (then the downstream unit whose rule needs it has nothing to be tested on),
or a table row that disagrees with the repository it describes.
"""
import ast
import datetime as dt

from .gitread import changed_paths, committer_time, files_at, git, is_ancestor, parse_diff, show

UTC = dt.timezone.utc
Q = "gh-0/"


def T(s):  # a UTC moment written by hand
    return dt.datetime.fromisoformat(s).replace(tzinfo=UTC)


def _q(s, qid):
    return {r.question_id: r for r in s.fixture.tables["questions"]}[Q + qid]


def _answers(s, qid):
    return [a for a in s.fixture.tables["answers"] if a.question_id == Q + qid]


def _parents(s, label):
    return git(s, "rev-list", "--parents", "-n", "1", s.sha[label]).split()[1:]


# --- DC 274-276 ------------------------------------------------------------------------------------------------------

def test_three_branches_besides_main(standin):
    heads = git(standin, "for-each-ref", "--format=%(refname)", "refs/heads/").split()
    # by hand: main plus feature/parser, feature/cli, fix/issue-3, feature/ci, fix/typo
    assert sorted(heads) == ["refs/heads/feature/ci", "refs/heads/feature/cli", "refs/heads/feature/parser",
                             "refs/heads/fix/issue-3", "refs/heads/fix/typo", "refs/heads/main"]
    assert git(standin, "symbolic-ref", "HEAD").strip() == "refs/heads/main"
    pulls = git(standin, "for-each-ref", "--format=%(refname)", "refs/pull/").split()
    assert pulls == [f"refs/pull/{n}/head" for n in (1, 2, 4, 6, 7)]


def test_squash_merge(standin):
    pr = {p.number: p for p in standin.fixture.tables["pulls"]}[4]
    assert pr.merge_method == "squash" and pr.merge_commit == standin.sha["squash4"]
    assert _parents(standin, "squash4") == [standin.sha["shift"]]
    main = standin.sha["future"]
    for c in ("s1", "s2"):  # the PR's own commits never reach main
        assert not is_ancestor(standin, standin.sha[c], main)
    # the squash holds exactly the PR's net change: its tree is the PR head's tree (nothing else landed in between)
    assert git(standin, "rev-parse", standin.sha["squash4"] + "^{tree}") == git(standin, "rev-parse",
                                                                                standin.sha["s2"] + "^{tree}")


def test_merge_commit(standin):
    pr = {p.number: p for p in standin.fixture.tables["pulls"]}[1]
    assert pr.merge_method == "merge" and pr.merge_commit == standin.sha["merge1"]
    assert _parents(standin, "merge1") == [standin.sha["bot"], standin.sha["p2"]]
    assert is_ancestor(standin, standin.sha["p1"], standin.sha["future"])


def test_rebase(standin):
    pr = {p.number: p for p in standin.fixture.tables["pulls"]}[2]
    assert pr.merge_method == "rebase"
    unit = {u.unit_id: u for u in standin.fixture.tables["units"]}["pr-2"]
    assert unit.commits == (standin.sha["r1x"], standin.sha["r2x"]) and unit.merge_method == "rebase"
    host = [c.sha for c in standin.fixture.tables["pull_commits"] if c.number == 2]
    assert host == [standin.sha["r1"], standin.sha["r2"]]
    for orig, new in (("r1", "r1x"), ("r2", "r2x")):
        assert not is_ancestor(standin, standin.sha[orig], standin.sha["future"])
        # changed lines only (-U0): a rebase moves the context around a change, not the change
        pid = [git(standin, "patch-id", "--stable", stdin=git(standin, "show", "-U0", standin.sha[c]).encode(),
                   ).split()[0] for c in (orig, new)]
        assert pid[0] == pid[1], orig  # the same change ...
        a = [git(standin, "log", "-1", "--format=%an %at", standin.sha[c]) for c in (orig, new)]
        assert a[0] == a[1]          # ... by the same author at the same moment ...
        assert committer_time(standin, standin.sha[new]) == T("2025-04-10T09:00:00")  # ... re-committed later
    assert _parents(standin, "r1x") == [standin.sha["squash4"]]


def test_rename_added_deleted(standin):
    rows = {(a.question_id, a.path): a for a in standin.fixture.tables["answers"]}
    r = rows[(Q + "I2/1", "calc/command.py")]
    assert (r.change, r.old_path) == ("R", "calc/cli.py")
    assert rows[(Q + "I2/1", "docs/guide.md")].change == "D"
    assert rows[(Q + "C1/1", "tests/test_parser.py")].change == "A"
    st = git(standin, "diff", "--name-status", "-M", standin.sha["squash4"], standin.sha["r2x"]).splitlines()
    assert sorted(line.split("\t")[0][0] for line in st) == ["D", "M", "R"]


def test_bot_commit_and_lockfile(standin):
    unit = {u.unit_id: u for u in standin.fixture.tables["units"]}["c-" + standin.sha["bot"][:12]]
    assert unit.is_bot is True and unit.author_code == "p0003"
    assert git(standin, "log", "-1", "--format=%an", standin.sha["bot"]).strip() == "dependabot[bot]"
    assert changed_paths(standin, standin.sha["bot"]) == ["requirements.lock"]
    lock = [a for a in standin.fixture.tables["answers"] if a.path == "requirements.lock"]
    assert [(a.question_id, a.incidental) for a in lock] == [(Q + "I1/1", "lockfile")]


def test_issue_edited_after_its_fix(standin):
    versions = [v for v in standin.fixture.tables["issue_versions"] if v.number == 3]
    assert [v.version for v in versions] == [0, 1]
    fix = {m.sha: m for m in standin.fixture.tables["mainline"]}[standin.sha["squash4"]]
    assert versions[1].edited_at > fix.landed_at  # 2025-04-05 15:00 after 2025-04-02 09:00:30
    q = _q(standin, "I1/1")
    assert q.text == versions[0].title + "\n\n" + versions[0].body  # the question reads version 0 only
    assert versions[1].body not in q.text and q.flags.text_edited_later is True


# --- spec M8 ---------------------------------------------------------------------------------------------------------

def _def_ranges(src):
    return [(n.lineno, n.end_lineno) for n in ast.walk(ast.parse(src))
            if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef))]


def test_pure_insertion_and_module_level_hunk(standin):
    (core,) = [a for a in _answers(standin, "I1/1") if a.path == "calc/core.py"]
    src = show(standin, core.label_base, "calc/core.py")
    n_lines = len(src.splitlines())
    defs = _def_ranges(src)
    module_level = [h for h in core.hunks if h.old_len > 0 and not any(
        lo <= h.old_start and h.old_start + h.old_len - 1 <= hi for lo, hi in defs)]
    insertions = [h for h in core.hunks if h.old_len == 0]
    # by hand: (4,1) is `PRECISION = 2`, outside every def; (7,0) follows line 7 `def add`, in a 16-line file
    assert [(h.old_start, h.old_len) for h in module_level] == [(4, 1)]
    assert [(h.old_start, h.old_len) for h in insertions] == [(7, 0)]
    assert src.splitlines()[3] == "PRECISION = 2" and 0 < insertions[0].old_start < n_lines == 16


def test_file_created_between_question_and_fix(standin):
    q = _q(standin, "I1/1")
    (fmt,) = [a for a in _answers(standin, "I1/1") if a.path == "calc/fmt.py"]
    assert fmt.change == "M"
    assert "calc/fmt.py" not in files_at(standin, q.base_commit)
    assert "calc/fmt.py" in files_at(standin, fmt.label_base)


def test_questions_whose_two_commits_differ_and_agree(standin):
    differ = sorted(q.question_id[len(Q):] for q in standin.fixture.tables["questions"]
                    if any(a.label_base != q.base_commit for a in _answers(standin, q.question_id[len(Q):])))
    assert differ == ["C1/1", "I1/1", "I2/1"]  # by hand: base bot/merge1/merge1, label_base p1/shift/squash4
    for qid in ("C2/1", "I3/1", "E1/1", "E2/1"):
        assert {a.label_base for a in _answers(standin, qid)} == {_q(standin, qid).base_commit}


# --- spec M1 ---------------------------------------------------------------------------------------------------------

def test_an_event_of_51_files(standin):
    sizes = {c: len(changed_paths(standin, c))
             for c in git(standin, "rev-list", "--all", "--no-merges").split()}
    assert sizes[standin.sha["bulk"]] == 51  # 50 data tables and README.md
    assert sorted(sizes.values())[-1] == 51 and sum(v == 51 for v in sizes.values()) == 1


def test_questions_with_two_start_kinds(standin):
    # C2/1: in the change calc/core.py (its patch); named in the text calc/util.py (exists at its base, not patched)
    q = _q(standin, "C2/1")
    assert "+++ b/calc/core.py" in q.patch and "calc/util.py" not in q.patch
    assert "calc/util.py" in q.text and "calc/util.py" in files_at(standin, q.base_commit)
    # E1/1: in the trace calc/command.py (frame, line 9); named in the text calc/parser.py
    q = _q(standin, "E1/1")
    assert q.patch == "" and q.flags.trace_present
    (err,) = [e for e in standin.fixture.tables["errors"] if e.tier == "E1"]
    in_repo = [f.path for f in err.frames if f.in_repo]
    assert in_repo == ["calc/command.py"] and in_repo[0] in files_at(standin, q.base_commit)
    assert "calc/parser.py" in q.text and "calc/parser.py" in files_at(standin, q.base_commit)
    assert show(standin, q.base_commit, "calc/command.py").splitlines()[8] == "    a, b = parse(argv[0])"


# --- spec M13 --------------------------------------------------------------------------------------------------------

def test_a_file_changing_with_a_right_file_inside_and_outside_the_gap(standin):
    q = _q(standin, "I1/1")
    gap = dt.timedelta(days=standin.fixture.meta.gap_days)
    assert gap == dt.timedelta(days=14)
    base_files = files_at(standin, q.base_commit)
    right = {a.path for a in _answers(standin, "I1/1") if a.incidental == "none" and a.path in base_files}
    assert right == {"calc/core.py"}  # fmt.py is not at the base; the lockfile is incidental
    inside, outside = set(), set()
    for c in git(standin, "rev-list", "--all", "--no-merges").split():
        paths = set(changed_paths(standin, c))
        if not paths & right:
            continue
        t = committer_time(standin, c)
        if q.asked_at < t <= q.asked_at + gap:
            inside |= paths - right
        elif t > q.asked_at + gap:
            outside |= paths - right
    # by hand: shift (03-25) changes core.py with README.md and calc/fmt.py; s2 (03-28) and squash4 (04-02) with
    # calc/fmt.py and requirements.lock; late (04-20, 31 days on) with calc/__init__.py; future (08-01) with
    # calc/future.py
    assert inside == {"README.md", "calc/fmt.py", "requirements.lock"}
    assert "README.md" in base_files
    assert outside == {"calc/__init__.py", "calc/future.py"}


# --- spec M9 ---------------------------------------------------------------------------------------------------------

def test_repository_row_with_stratum_and_probabilities(standin):
    (r,) = standin.fixture.tables["repos"]
    assert r.stratum == "s-small-young" and r.p_incl == 0.125 and r.depth == "host" and r.p_depth == 0.5
    assert r.cluster_id == "k-0" and r.group == "train"
    assert r.head_commit == git(standin, "rev-parse", "refs/heads/main").strip()


# --- the contract's own checks (DC section 11): 1 keys, 2 time, 4 diff rebuild, 5 no empty answers -------------------

FIX_END = {  # by hand: the commit whose state is the fix's end, per question
    "C2/1": "mul", "C2/2": "mul", "C1/1": "p2", "I1/1": "squash4", "I2/1": "r2x", "I3/1": "late", "E1/1": "fix5",
    "E2/1": "c6b",
}


def test_check_4_answers_equal_gits_own_diff(standin):
    for q in standin.fixture.tables["questions"]:
        qid = q.question_id[len(Q):]
        rows = _answers(standin, qid)
        (lb,) = {a.label_base for a in rows}
        diff = parse_diff(git(standin, "diff", "-U0", "-M", "--no-color", "--no-ext-diff", lb,
                              standin.sha[FIX_END[qid]]))
        own = set(parse_diff(q.patch)) if q.patch else set()  # a change question's own files are not answers
        expect = {p: d for p, d in diff.items() if p not in own}
        assert sorted(a.path for a in rows) == sorted(expect), qid
        for a in rows:
            d = expect[a.path]
            got = [(h.old_start, h.old_len, h.new_start, h.new_len) for h in a.hunks]
            assert (a.change, a.old_path, got, a.lines_added, a.lines_removed) == (
                d["change"], d["old_path"], d["hunks"], d["added"], d["removed"]), (qid, a.path)


def test_check_4_unit_counts_equal_gits_diff(standin):
    for u in standin.fixture.tables["units"]:
        first_parent = git(standin, "rev-list", "--parents", "-n", "1", u.landed_commit).split()[1:2]
        before = first_parent[0] if first_parent else "4b825dc642cb6eb9a060e54bf8d69288fbee4904"  # the empty tree
        if u.merge_method == "rebase":
            before = git(standin, "rev-parse", u.commits[0] + "^").strip()
        d = parse_diff(git(standin, "diff", "-U0", "-M", before, u.landed_commit))
        assert (u.n_files, u.lines_added, u.lines_removed) == (
            len(d), sum(x["added"] for x in d.values()), sum(x["removed"] for x in d.values())), u.unit_id


def test_check_1_keys(standin):
    t = standin.fixture.tables
    qids = [q.question_id for q in t["questions"]]
    assert len(set(qids)) == len(qids)
    assert {a.question_id for a in t["answers"]} <= set(qids)
    units = {u.unit_id for u in t["units"]}
    assert len(units) == len(t["units"]) and {q.unit_id for q in t["questions"]} <= units
    shas = ({q.base_commit for q in t["questions"]} | {a.label_base for a in t["answers"]}
            | {c for u in t["units"] for c in u.commits} | {c.sha for c in t["pull_commits"]})
    known = set(git(standin, "rev-list", "--all").split())
    assert shas <= known
    main = [m.sha for m in t["mainline"]]
    assert main == git(standin, "rev-list", "--first-parent", "--reverse", "refs/heads/main").split()
    assert {u.landed_commit for u in t["units"]} <= set(main)


def test_check_2_nothing_visible_at_or_after_the_question(standin):
    t = standin.fixture.tables
    main = [(m.sha, m.landed_at) for m in t["mainline"]]
    branch_refs = [r for r in git(standin, "for-each-ref", "--format=%(refname)").split()
                   if r.startswith(("refs/heads/", "refs/pull/")) and r != "refs/heads/main"]
    on_branch = set(git(standin, "rev-list", *branch_refs).split())
    reach = {sha: set(git(standin, "rev-list", sha).split()) for sha, _ in main}
    landed = dict(main)

    def visible(c):
        if c in landed:
            return landed[c]
        if c in on_branch:  # PR work in progress: its committer time
            return committer_time(standin, c)
        return next(at for sha, at in main if c in reach[sha])

    for q in t["questions"]:
        for c in git(standin, "rev-list", q.base_commit).split():
            assert visible(c) < q.asked_at, (q.question_id, c)


def test_check_5_no_empty_answers(standin):
    with_answers = {a.question_id for a in standin.fixture.tables["answers"]}
    assert {q.question_id for q in standin.fixture.tables["questions"]} == with_answers


def test_the_repository_is_sound(standin):
    git(standin, "fsck", "--strict", "--no-progress")
