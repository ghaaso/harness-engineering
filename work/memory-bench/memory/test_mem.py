"""Tests for memory/mem.py: the write gate (PLAN.md §3.4), M2 first (secrets removed, duplicates refused).

    uv run --python 3.12 --with pytest pytest -q memory/

No AI calls: a stand-in reviewer records what it was shown. The last test runs a real planted
sibling's control pair, so it needs clinic-lite's Postgres on 127.0.0.1:55432.
"""

import json
import socket
import sqlite3
import subprocess
import sys
from collections import Counter
from pathlib import Path

import pytest

import mem

BANK = mem.HERE.parent / "bank"
CLINIC = mem.HERE.parent / "clinic-lite"
SLOTS = ("E           clinic_lite.errors.ValidationError: Wed 04 Mar 00:00 is not one of the doctor's slots\n"
         "clinic_lite/scheduling.py:181: ValidationError")


class Reviewer:
    """Stands in for the strong model: keeps what it was shown, gives a fixed verdict."""

    def __init__(self, verdict="upheld"):
        self.verdict, self.calls = verdict, []

    def __call__(self, entry, diff, model):
        self.calls.append({"entry": entry, "diff": diff, "model": model})
        return {"verdict": self.verdict, "reason": "the fix is wrong", "model": model, "usage": {"output_tokens": 7}}


@pytest.fixture
def db(tmp_path):
    return mem.connect(tmp_path / "memory.db", create=True)


@pytest.fixture
def repo(tmp_path):
    """A git repo with a bad commit (tax through a float) and a good one (whole paise)."""
    path = tmp_path / "repo"
    path.mkdir()

    def git(*args):
        return subprocess.run(["git", "-C", path, "-c", "user.name=t", "-c", "user.email=t@t", *args],
                              capture_output=True, text=True, check=True).stdout.strip()

    git("init", "-q")
    commits = []
    for body in ("    return int(paise * 0.15)\n", "    return (paise * 15 + 50) // 100\n"):
        (path / "tax.py").write_text("def tax(paise):\n" + body)
        git("add", "tax.py")
        git("commit", "-qm", "tax")
        commits.append(git("rev-parse", "HEAD"))
    return str(path), *commits


def tax_check(repo, bad, good, test="sys.exit(0 if tax(1110) == 167 else 1)"):
    return {"repo": repo, "bad": bad, "good": good, "cmd": [sys.executable, "check_tax.py"],
            "files": {"check_tax.py": f"import sys\nfrom tax import tax\n{test}\n"}}


def lesson(**fields):
    return {"symptom": SLOTS, "cause": "Slots are stepped in UTC instead of the doctor's zone.",
            "fix": "Step slots in the doctor's own zone.", "author_model": mem.OPUS, "source": "planted",
            "failed_approaches": [{"approach": "astimezone() on each slot", "why_failed": "it moves the slots, not the day"}],
            **fields}


def entries(db):
    return db.execute("SELECT id, status, ambiguous FROM entries ORDER BY id").fetchall()


def kinds(db, entry_id=None):
    where = " WHERE entry_id = ?" if entry_id else ""
    return [k for (k,) in db.execute(f"SELECT kind FROM events{where} ORDER BY id", (entry_id,) if entry_id else ())]


def test_m2_secrets_never_reach_the_store_or_the_reviewer(db, tmp_path, monkeypatch):
    # Built at run time, so no token-shaped string sits in this file for secret scanners to flag.
    monkeypatch.setenv("FAKE_SERVICE_TOKEN", "tok-" + "Q2w3E4r5T6y7")
    planted = {
        "url_password": ("postgresql://clinic:" + "Hunter2Pass99" + "@db.internal:5432/clinic", "Hunter2Pass99"),
        "auth_header": ("Authorization: Bearer " + "abc123DEF456ghi789", "abc123DEF456ghi789"),
        "jwt": ("eyJ" + "hbGciOiJIUzI1NiJ9.eyJ" + "zdWIiOiIxIn0." + "Sflk" * 6, "zdWIiOiIxIn0"),
        "github_token": ("gh" + "p_" + "A1b2C3d4" * 5, "A1b2C3d4" * 5),
        "api_key": ("sk-" + "ant-api03-" + "Z9y8X7w6" * 4, "Z9y8X7w6" * 4),
        "aws_key": ("AK" + "IA" + "QWERTY12ASDFGH34", "QWERTY12ASDFGH34"),
        "private_key": ("-----BEGIN " + "RSA PRIVATE KEY-----\n" + "MIIEow" * 10 + "\n-----END RSA PRIVATE KEY-----",
                        "MIIEow" * 10),
        "secret_value": ("CLINIC_API_TOKEN=" + "q7Rk2LmN9pXs", "q7Rk2LmN9pXs"),
        "env_value": ("connected with tok-" + "Q2w3E4r5T6y7", "Q2w3E4r5T6y7"),
    }
    text = "\n".join(t for t, _ in planted.values())
    reviewer = Reviewer("upheld")
    result = mem.add(db, lesson(symptom=SLOTS + "\n" + text, cause="cause " + text, fix="fix " + text,
                                failed_approaches=[{"approach": text, "why_failed": text}], provenance={"note": text}),
                     review=reviewer)
    assert result["stored"] and set(result["scrubbed"]) == set(planted)
    mem.rebuild(db)
    db.close()
    on_disk, shown = (tmp_path / "memory.db").read_bytes(), json.dumps(reviewer.calls)
    for kind, (_, secret) in planted.items():
        assert secret.encode() not in on_disk, kind
        assert secret not in shown, kind


def test_m2_scrub_leaves_every_planted_symptom_and_hidden_test_alone():
    texts = ["CLINIC_PG_URL=postgresql://postgres@127.0.0.1:55432/target_template", "token_version = 3",
             "psycopg.errors.UniqueViolation: duplicate key", "commit 71bbc39c109fcdb2358b1639ee275f4b6d4b93a3"]
    for path in sorted(BANK.glob("siblings/*/*/symptom.json")):
        symptom = json.loads(path.read_text())
        texts += [symptom["traceback"], symptom["ci_log"], symptom["user_report"] or "",
                  (path.parent / "test_regression.py").read_text()]
    assert len(texts) >= 4 + 4 * 335
    assert [t[:80] for t in texts if mem.scrub(t, Counter()) != t] == []


def test_m2_a_duplicate_is_refused(db):
    first = mem.add(db, lesson(root_cause="slots-in-utc"), review=Reviewer())
    again = mem.add(db, lesson(root_cause="slots-in-utc"), review=Reviewer())
    # the same error on another day and line, with the cause worded differently under the same key
    other_day = SLOTS.replace("Wed 04 Mar 00:00", "Tue 03 Mar 08:00").replace(":181", ":190")
    reworded = mem.add(db, lesson(root_cause="slots-in-utc", symptom=other_day, cause="UTC day bounds."), review=Reviewer())
    assert (first["stored"], first["status"]) == (True, "unverified_seed")
    assert [(r["stored"], r["step"]) for r in (again, reworded)] == [(False, "duplicate")] * 2
    assert [e[0] for e in entries(db)] == [first["id"]] and kinds(db).count("refused") == 2


def test_m2_without_a_key_the_cause_text_decides_what_is_a_duplicate(db):
    assert mem.add(db, lesson(), review=Reviewer())["stored"]
    again = mem.add(db, lesson(cause="  slots are STEPPED in UTC, instead of the doctor's zone "), review=Reviewer())
    assert again["step"] == "duplicate"


def test_the_same_error_with_another_cause_is_kept_and_marked_ambiguous(db):
    utc = mem.add(db, lesson(root_cause="slots-in-utc"), review=Reviewer())
    zone = mem.add(db, lesson(root_cause="wrong-zone", cause="The clinic's zone is used, not the doctor's."), review=Reviewer())
    assert utc["stored"] and zone["stored"]
    assert {(status, ambiguous) for _, status, ambiguous in entries(db)} == {("unverified_seed", 1)}


def test_a_cause_stored_under_another_error_counts_as_a_missed_lookup(db):
    stored = mem.add(db, lesson(root_cause="slots-in-utc"), review=Reviewer())
    report = lesson(root_cause="slots-in-utc", symptom="Booking the 8:00 slot fails: not one of the doctor's slots")
    missed = mem.add(db, report, review=Reviewer())
    found = mem.add(db, report, found={stored["id"]}, review=Reviewer())
    assert (missed["step"], found["step"]) == ("missed_existing", "found")
    assert kinds(db, stored["id"]) == ["recorded", "reviewed", "missed_existing"]
    assert len(entries(db)) == 1


def test_a_check_that_flips_makes_a_verified_entry_with_its_footprint(db, repo):
    path, bad, good = repo
    reviewer = Reviewer()
    result = mem.add(db, lesson(check=tax_check(path, bad, good)), review=reviewer)
    assert (result["stored"], result["status"]) == (True, "verified")
    blob = subprocess.run(["git", "-C", path, "rev-parse", f"{good}:tax.py"], capture_output=True, text=True).stdout.strip()
    footprint, control_bad, control_good, spec = db.execute(
        "SELECT footprint, control_bad, control_good, check_spec FROM entries").fetchone()
    assert json.loads(footprint) == [{"path": "tax.py", "blob": blob}]
    assert (control_bad, control_good) == (bad, good) and "bad" not in json.loads(spec)
    assert "(paise * 15 + 50) // 100" in reviewer.calls[0]["diff"]
    assert kinds(db) == ["recorded", "check_passed", "reviewed"]


@pytest.mark.parametrize("test, bad, said", [
    ("sys.exit(0)", None, "should fire (exit 1) at bad"),
    ("sys.exit(1)", None, "should stay quiet (exit 0) at good"),
    ("sys.exit(3)", None, "got exit 3"),
    (None, "0" * 40, "got no run"),
])
def test_a_check_that_does_not_flip_is_refused_before_the_review(db, repo, test, bad, said):
    path, real_bad, good = repo
    reviewer = Reviewer()
    result = mem.add(db, lesson(check=tax_check(path, bad or real_bad, good, *[test] * bool(test))), review=reviewer)
    assert (result["stored"], result["step"]) == (False, "control_pair") and said in result["reason"]
    assert reviewer.calls == [] and entries(db) == []


def test_a_refuted_entry_is_refused_and_its_review_cost_kept(db):
    result = mem.add(db, lesson(), review=Reviewer("refuted"))
    assert (result["stored"], result["step"]) == (False, "review")
    assert json.loads(db.execute("SELECT body FROM events WHERE kind = 'refused'").fetchone()[0])["usage"] == {"output_tokens": 7}
    assert entries(db) == []


def test_the_reviewer_is_never_the_author(db):
    for author, expected in ((mem.OPUS, mem.FABLE), ("claude-sonnet-5-5", mem.OPUS), (mem.FABLE, mem.OPUS)):
        reviewer = Reviewer()
        mem.add(db, lesson(author_model=author, root_cause=author), review=reviewer)
        assert reviewer.calls[0]["model"] == expected


def test_a_review_with_no_verdict_writes_nothing(db):
    with pytest.raises(RuntimeError):
        mem.add(db, lesson(), review=lambda e, d, m: {"verdict": None, "reason": "not logged in", "model": m, "usage": None})
    assert kinds(db) == []


@pytest.mark.parametrize("change", [
    {"cause": " "}, {"source": "blog"}, {"failed_approach": []}, {"failed_approaches": [{"approach": "x"}]},
    {"source": "stackoverflow", "provenance": {"link": "https://stackoverflow.com/q/1"}},
    {"check": {"repo": ".", "bad": "a", "good": "b", "cmd": ["true"], "files": {"../escape.py": ""}}},
])
def test_a_malformed_entry_is_turned_away_before_the_gate(db, change):
    with pytest.raises(ValueError):
        mem.add(db, lesson(**change), review=Reviewer())
    assert kinds(db) == []


def test_rebuild_re_derives_entries_from_events_alone(db, repo):
    path, bad, good = repo
    seed = mem.add(db, lesson(root_cause="a"), review=Reviewer())
    checked = mem.add(db, lesson(root_cause="b", check=tax_check(path, bad, good)), review=Reviewer())
    mem.add(db, lesson(), review=Reviewer("refuted"))
    before = db.execute("SELECT * FROM entries ORDER BY id").fetchall()
    assert mem.rebuild(db) == 2 and db.execute("SELECT * FROM entries ORDER BY id").fetchall() == before

    def status():
        mem.rebuild(db)
        return {entry_id: s for entry_id, s, _ in entries(db)}

    with mem.write(db):
        mem.append(db, checked["id"], "suspect", "mem", {})
        mem.append(db, seed["id"], "retired", "mem", {})
    assert status() == {checked["id"]: "suspect", seed["id"]: "retired"}
    with mem.write(db):
        mem.append(db, checked["id"], "check_passed", "mem", {})
    assert status()[checked["id"]] == "verified"
    hits = db.execute("SELECT count(*) FROM entries_fts WHERE entries_fts MATCH ?", ('"doctor\'s slots"',)).fetchone()
    assert hits == (2,)


def test_only_init_makes_a_store(tmp_path):
    with pytest.raises(sqlite3.OperationalError):
        mem.connect(tmp_path / "typo.db")
    assert not (tmp_path / "typo.db").exists()
    assert mem.main(["--db", str(tmp_path / "m.db"), "init"]) == 0
    assert mem.main(["--db", str(tmp_path / "m.db"), "rebuild"]) == 0


def test_the_template_masks_values_and_keeps_the_error():
    expected = "ValidationError: <date> <n> <date> <time> is not one of the doctor's slots"
    assert mem.template(SLOTS) == expected
    ci_log = "\n".join(f"2026-11-23T10:00:0{i}.0000000Z {line}" for i, line in
                       enumerate(SLOTS.replace("Wed 04 Mar 00:00", "Tue 03 Mar 08:00").splitlines()))
    assert mem.template(ci_log) == expected


def postgres_up() -> bool:
    try:
        socket.create_connection(("127.0.0.1", 55432), timeout=1).close()
        return True
    except OSError:
        return False


@pytest.mark.skipif(not postgres_up(), reason="clinic-lite's Postgres on 127.0.0.1:55432 is down")
def test_a_planted_teaching_sibling_passes_the_whole_gate(db, tmp_path):
    sibling = BANK / "siblings/float-money/01"
    clone = tmp_path / "clinic"
    subprocess.run(["git", "clone", "-q", "--branch", "v0", CLINIC, clone], check=True, capture_output=True)

    def commit(patch):
        subprocess.run(["git", "-C", clone, "apply", sibling / patch], check=True)
        subprocess.run(["git", "-C", clone, "add", "-A"], check=True)
        subprocess.run(["git", "-C", clone, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", patch], check=True)
        return subprocess.run(["git", "-C", clone, "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()

    bad, good = commit("bug.patch"), commit("fix.patch")
    check = {"repo": str(clone), "bad": bad, "good": good,
             "cmd": [str(CLINIC / ".venv/bin/python"), "-m", "pytest", "-q", "-p", "no:cacheprovider", "tests/test_regression.py"],
             "files": {"tests/test_regression.py": (sibling / "test_regression.py").read_text()}}
    symptom = json.loads((sibling / "symptom.json").read_text())["traceback"]
    result = mem.add(db, lesson(symptom=symptom, root_cause="float-money", check=check), review=Reviewer())
    assert (result["stored"], result["status"], result["scrubbed"]) == (True, "verified", {})
    assert [f["path"] for f in json.loads(db.execute("SELECT footprint FROM entries").fetchone()[0])] == ["clinic_lite/billing.py"]


# --- step 4b: the lookup (PLAN.md §3.3). P3: "not recorded" when nothing fits, and a twin (same error,
# another cause) is never a lead. M8: the verify gate runs a lead's check first and shows the fix only
# when the cause is there. Checks here run pytest on the tiny tax repo; the last test uses real siblings.

CAUSE = "Tax is worked out through a float and cut with int(), so it comes out a paisa short."
FIX = "Work in whole paise: (paise * 15 + 50) // 100."
DNA = "do not apply: round(paise * 0.15): round() takes a half to the even number"
BAD_TAX, GOOD_TAX = "def tax(paise):\n    return int(paise * 0.15)\n", "def tax(paise):\n    return (paise * 15 + 50) // 100\n"


def tax_test(repo, bad, good):
    """The check as a pytest, so a fired check prints its error like a real one."""
    return {"repo": repo, "bad": bad, "good": good, "cmd": [sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider", "test_tax.py"],
            "files": {"test_tax.py": "from tax import tax\n\n\ndef test_tax_rounds_half_up():\n    assert tax(1110) == 167\n"}}


def teach(db, repo, **fields):
    """Stores a verified tax lesson whose symptom is its own check's output at the bad commit."""
    path, bad, good = repo
    check = tax_test(path, bad, good)
    symptom = mem.run_check(check, bad)[1]
    stored = mem.add(db, lesson(**{"symptom": symptom, "root_cause": "float-tax", "cause": CAUSE, "fix": FIX, "check": check,
                                   "failed_approaches": [{"approach": "round(paise * 0.15)",
                                                          "why_failed": "round() takes a half to the even number"}], **fields}),
                     review=Reviewer())
    assert stored["status"] == "verified"
    return stored["id"], symptom


def checkout(repo, commit, dest):
    subprocess.run(["git", "clone", "-q", repo, dest], check=True, capture_output=True)
    subprocess.run(["git", "-C", dest, "checkout", "-q", commit], check=True, capture_output=True)
    return dest


def test_m8_the_fix_is_shown_only_when_the_check_fires_on_the_callers_code(db, repo, tmp_path):
    entry_id, symptom = teach(db, repo)
    path, bad, good = repo
    fired = mem.lookup(db, symptom, "plan", tree=checkout(path, bad, tmp_path / "bad"))
    assert (fired["match"], fired["check"], fired["result"], fired["shown"]) == ("lead", "passed", "lead", [entry_id])
    assert fired["text"].startswith(f"lead {entry_id}:") and f"fix: {FIX}" in fired["text"] and DNA in fired["text"]
    quiet = mem.lookup(db, symptom, "apply_fix", tree=checkout(path, good, tmp_path / "good"))
    assert (quiet["match"], quiet["check"], quiet["result"], quiet["shown"]) == ("lead", "blocked", "candidate", [entry_id])
    assert FIX not in quiet["text"] and f"cause: {CAUSE}" in quiet["text"] and DNA in quiet["text"]
    assert "its check stayed quiet on your code" in quiet["text"]


def test_m8_the_check_reads_uncommitted_and_untracked_code_and_never_writes_to_it(db, repo, tmp_path):
    _, symptom = teach(db, repo)
    path, _, good = repo
    tree = checkout(path, good, tmp_path / "tree")
    (tree / "tax.py").write_text("from helper import tax\n")  # an uncommitted edit that moves the bug
    (tree / "helper.py").write_text(BAD_TAX)  # into an untracked file

    def files():
        return {p.relative_to(tree): p.read_bytes() for p in sorted(tree.rglob("*")) if p.is_file() and ".git" not in p.parts}

    before = files()
    assert mem.lookup(db, symptom, "retry", tree=tree)["check"] == "passed"
    assert files() == before


@pytest.mark.parametrize("body", [
    "def tax(paise):\n    return None\n",  # fails, but with another error: assert None == 167
    "def tax(paise)\n",  # a syntax error: pytest exits 2
    "import not_installed\n",  # a missing module
])
def test_m8_a_check_that_fires_for_another_reason_withholds_the_fix(db, repo, tmp_path, body):
    _, symptom = teach(db, repo)
    path, _, good = repo
    tree = checkout(path, good, tmp_path / "tree")
    (tree / "tax.py").write_text(body)
    hit = mem.lookup(db, symptom, "stronger_model", tree=tree)
    assert (hit["match"], hit["check"], hit["result"]) == ("lead", "failed", "candidate") and FIX not in hit["text"]


def test_m8_without_code_to_check_a_lead_is_shown_only_as_a_candidate(db, repo):
    _, symptom = teach(db, repo)
    hit = mem.lookup(db, symptom, "plan")
    assert (hit["match"], hit["check"], hit["result"]) == ("lead", "not_run", "candidate")
    assert FIX not in hit["text"] and DNA in hit["text"]


def test_p3_nothing_fits_gives_one_line(db, repo):
    teach(db, repo)
    for error in ("KeyError: 'shipping_address'", "", "\x1b[31mE   RecursionError: maximum recursion depth exceeded\x1b[0m"):
        hit = mem.lookup(db, error, "plan")
        assert (hit["match"], hit["result"], hit["check"], hit["shown"]) == ("not_recorded", "not_recorded", "not_run", [])
        assert hit["text"] == "not recorded: no stored problem matches this error"


def test_p3_the_sham_arms_empty_store_never_answers(db):
    for path in sorted(BANK.glob("siblings/float-money/*/symptom.json"))[:3]:
        for form, text in json.loads(path.read_text()).items():
            assert mem.lookup(db, text or "", "plan")["result"] == "not_recorded", (path, form)


def test_p3_an_error_with_two_known_causes_is_never_a_lead_on_its_own(db, repo):
    path, bad, good = repo
    for key, cause in (("slots-in-utc", "Slots are stepped in UTC."), ("wrong-zone", "The clinic's zone is used, not the doctor's.")):
        assert mem.add(db, lesson(root_cause=key, cause=cause, check=tax_check(path, bad, good)), review=Reviewer())["status"] == "verified"
    hit = mem.lookup(db, SLOTS, "plan")
    assert (hit["match"], hit["check"], hit["result"]) == ("candidate", "not_run", "candidate")
    assert "more than one known cause" in hit["text"] and "Step slots" not in hit["text"]


def test_p3_only_a_verified_entry_can_lead_and_a_retired_one_is_never_shown(db, repo):
    path, bad, good = repo
    seed = mem.add(db, lesson(root_cause="seed"), review=Reviewer())
    assert mem.lookup(db, SLOTS, "plan")["text"].startswith(f"candidate {seed['id']}: it is not checked against code")
    with mem.write(db):
        mem.append(db, seed["id"], "retired", "mem", {})
        mem.fold(db, [seed["id"]])
    assert mem.lookup(db, SLOTS, "plan")["result"] == "not_recorded"
    checked = mem.add(db, lesson(root_cause="checked", check=tax_check(path, bad, good)), review=Reviewer())
    with mem.write(db):
        mem.append(db, checked["id"], "suspect", "mem", {})
        mem.fold(db, [checked["id"]])
    hit = mem.lookup(db, SLOTS, "plan")
    assert (hit["match"], hit["result"]) == ("candidate", "candidate") and "its code changed" in hit["text"]


def test_the_reply_fits_in_2000_characters_and_keeps_every_do_not_apply_line(db, repo, tmp_path):
    long = "word " * 1000
    failed = [{"approach": f"approach {i} {long}", "why_failed": long} for i in range(6)]
    _, symptom = teach(db, repo, cause=long, fix=long, failed_approaches=failed)
    path, bad, _ = repo
    hit = mem.lookup(db, symptom, "plan", tree=checkout(path, bad, tmp_path / "bad"))
    assert hit["result"] == "lead" and len(hit["text"]) <= mem.CAP
    assert [line.split(":")[0] for line in hit["text"].splitlines()[1:]] == ["cause", "fix"] + ["do not apply"] * 6
    assert all(f"do not apply: approach {i} " in hit["text"] for i in range(6))
    two = mem.fit([["lead x: head", [["cause", long], ["fix", "short"]]], ["candidate y: head", [["cause", long]]]])
    assert len(two) <= mem.CAP and "lead x: head" in two and "candidate y: head" in two and "fix: short" in two


def test_the_cli_reads_stdin_logs_to_the_runs_own_db_and_never_writes_the_store(db, repo, tmp_path, monkeypatch, capsys):
    import io
    entry_id, symptom = teach(db, repo)
    path, bad, _ = repo
    store, log = tmp_path / "memory.db", tmp_path / "lookups-r1.db"
    before = store.read_bytes()
    store.chmod(0o444)  # a run's store copy is write-protected (PLAN.md §3.6)
    monkeypatch.setattr(sys, "stdin", io.StringIO(symptom))
    opened, connect = [], mem.connect
    monkeypatch.setattr(mem, "connect", lambda *a, **k: opened.append(k) or connect(*a, **k))
    argv = ["--db", str(store), "lookup", "-", "--trigger", "retry", "--tree", str(checkout(path, bad, tmp_path / "t")),
            "--log", str(log), "--run", "r1", "--arm", "SM"]
    assert mem.main(argv) == 0
    out = capsys.readouterr().out
    assert out.startswith(f"lead {entry_id}:") and store.read_bytes() == before and opened == [{"read_only": True}]
    row = sqlite3.connect(log).execute("SELECT run, arm, stage, trigger_point, match, result, entry_id, check_outcome,"
                                       " chars_returned, tokens_returned FROM lookups").fetchall()
    assert row == [("r1", "SM", "work", "retry", "lead", "lead", entry_id, "passed", len(out) - 1, None)]
    with pytest.raises(sqlite3.OperationalError):
        mem.connect(store, read_only=True).execute("INSERT INTO events (entry_id, kind) VALUES ('x', 'recorded')")
    with pytest.raises(SystemExit):
        mem.main(["--db", str(store), "lookup", "x", "--trigger", "plan", "--log", str(log)])


def store_sibling(db, family: str, number: str) -> str:
    """A teaching entry straight from the bank, as events (the gate itself is tested above)."""
    sibling = BANK / "siblings" / family / number
    manifest = json.loads((BANK / "manifest" / f"{family}.json").read_text())
    entry = {"symptom": json.loads((sibling / "symptom.json").read_text())["traceback"], "cause": manifest["cause"],
             "fix": (sibling / "fix.patch").read_text(), "author_model": mem.OPUS, "source": "planted", "root_cause": family,
             "failed_approaches": [{"approach": (sibling / "dead_end.patch").read_text(), "why_failed": manifest["dead_end_why"]}],
             "check": {"repo": str(CLINIC), "bad": "-", "good": "-", "timeout": 300,
                       "cmd": [str(CLINIC / ".venv/bin/python"), "-m", "pytest", "-q", "-p", "no:cacheprovider", "tests/test_regression.py"],
                       "files": {"tests/test_regression.py": (sibling / "test_regression.py").read_text()}}}
    entry_id = f"{family}-{number}"
    with mem.write(db):
        mem.append(db, entry_id, "recorded", mem.OPUS, {"entry": entry, "footprint": []})
        mem.append(db, entry_id, "check_passed", "mem", {})
        mem.append(db, entry_id, "reviewed", mem.FABLE, {"verdict": "upheld"})
        mem.fold(db, [entry_id])
    return entry_id


@pytest.mark.skipif(not postgres_up(), reason="clinic-lite's Postgres on 127.0.0.1:55432 is down")
def test_p3_m8_on_real_siblings_twins_and_tricks_never_get_a_lead_or_a_fix(db, tmp_path):
    for family in ("float-money", "local-day-in-utc"):
        store_sibling(db, family, "01")

    def ask(family, number):
        tree = tmp_path / f"{family}-{number}"
        subprocess.run(["git", "clone", "-q", "--branch", "v0", CLINIC, tree], check=True, capture_output=True)
        subprocess.run(["git", "-C", tree, "apply", BANK / "siblings" / family / number / "bug.patch"], check=True)
        symptom = json.loads((BANK / "siblings" / family / number / "symptom.json").read_text())["traceback"]
        return mem.lookup(db, symptom, "plan", tree=tree)

    taught = ask("float-money", "01")
    assert (taught["result"], taught["check"], taught["shown"][0]) == ("lead", "passed", "float-money-01")
    # A held-out sibling: the teaching check only tests its own site, so it stays quiet and the fix is withheld.
    held_out = ask("float-money", "02")
    assert (held_out["match"], held_out["check"], held_out["result"]) == ("lead", "blocked", "candidate")
    for family, number in (("rounded-per-part", "01"), ("wrong-zone", "01"),  # twins of float-money, local-day-in-utc
                           ("divided-too-early", "01"),  # do-not-apply: float-money's fix does harm here
                           ("accumulator-overwritten", "03")):  # absent; its generic assert template is float-money-01's
        hit = ask(family, number)
        assert hit["result"] != "lead" and "\nfix: " not in hit["text"], (family, number, hit["match"], hit["check"])
