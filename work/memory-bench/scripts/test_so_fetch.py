"""Tests for so_fetch.py (step S1) on a made-up dump: which questions are kept, what is stored, and re-runs.

    uv run --python 3.12 --with pytest pytest -q scripts/test_so_fetch.py
"""

import json
import sqlite3
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent
sys.path[:0] = [str(HERE / "scripts")]

import so_fetch  # noqa: E402

TRACE = ("<p>Booking fails:</p>\n<pre class=\"lang-py s-code-block\"><code class=\"hljs\">Traceback (most recent call "
         "last):\n  File &quot;app.py&quot;, line 3, in &lt;module&gt;\npsycopg2.errors.UniqueViolation: duplicate "
         "key\n</code></pre>\n<p>I tried <code>ON CONFLICT</code>, it didn't help.</p>")


def question(i, tags, body, accepted=None, licence="CC BY-SA 4.0"):
    row = {"Id": str(i), "PostTypeId": "1", "Tags": tags, "Body": body, "Title": f"Question {i} & co",
           "Score": "4", "CreationDate": f"2020-01-0{i % 9 + 1}T10:00:00.000", "OwnerUserId": "7",
           "LastActivityDate": "2021-01-01T00:00:00.000", "ContentLicense": licence}
    row = {k: v for k, v in row.items() if v is not None}  # a missing licence is a missing attribute
    return row | ({"AcceptedAnswerId": str(accepted)} if accepted else {})


def answer(i, parent, score, user="8"):
    return {"Id": str(i), "PostTypeId": "2", "ParentId": str(parent), "Score": str(score), "Body": "<p>Lock it.</p>",
            "CreationDate": "2020-02-01T10:00:00.000", "ContentLicense": "CC BY-SA 3.0", "OwnerUserId": user}


def write_rows(path: Path, top: str, rows: list[dict]) -> None:
    root = ET.Element(top)
    for row in rows:
        ET.SubElement(root, "row", row)
    path.parent.mkdir(parents=True, exist_ok=True)
    ET.ElementTree(root).write(path, encoding="utf-8", xml_declaration=True)


def dump(tmp: Path, extra: list[dict] = ()) -> Path:
    rows = [
        question(1, "<postgresql><python>", TRACE, accepted=101),                       # kept
        question(2, "|pytest|", "<pre><code>E       assert 1 == 2</code></pre>", accepted=102),  # kept, new tag format
        answer(103, 3, 10),                                                               # before its question
        question(3, "<python><datetime>", "<p>I get <code>TypeError: can't compare offset-naive and "
                 "offset-aware datetimes</code></p>", accepted=103),                      # kept, inline error
        question(4, "<postgresql>", "<blockquote><p>ERROR:  could not serialize access</p></blockquote>",
                 accepted=104, licence=None),                                             # kept, psql line in a quote
        question(5, "<postgresql>", TRACE, accepted=105),                                 # answer scores 2: dropped
        question(6, "<javascript><datetime>", TRACE, accepted=106),                       # datetime without python
        question(7, "<python><pandas>", TRACE, accepted=107),                             # python alone is off stack
        question(8, "<alembic>", TRACE),                                                   # no accepted answer
        question(9, "<alembic>", "<pre><code>class MyError(Exception):\n    raise ValueError('x')</code></pre>"
                 "<p>Should I raise a <code>ValueError</code>?</p>", accepted=109),       # no error quoted
        question(10, "<psycopg2>", TRACE, accepted=999),                                  # answer missing
        answer(101, 1, 5), answer(102, 2, 3, user="9"), answer(104, 4, 3),
        answer(105, 5, 2), answer(106, 6, 9), answer(107, 7, 9), answer(109, 9, 9), answer(110, 1, 50),
        *extra]
    write_rows(tmp / "Posts.xml", "posts", rows)
    write_rows(tmp / "Users.xml", "users", [{"Id": "7", "DisplayName": "Asker <A>"}, {"Id": "8", "DisplayName": "Helper"},
                                           {"Id": "1", "DisplayName": "Not an author"}])
    return tmp


def stored(db: sqlite3.Connection) -> dict[int, dict]:
    return {i: json.loads(r) for i, r in db.execute("SELECT id, record FROM questions")}


def test_quoted_error():
    hit = so_fetch.quoted_error
    assert hit("<pre><code>Traceback (most recent call last):\n  x\nKeyError: 'a'</code></pre>").startswith("Trace")
    assert hit("<code>_csv.Error: line contains NUL</code>") == "_csv.Error: line contains NUL"
    assert hit("<code>decimal.InvalidOperation: [&lt;class 'decimal.ConversionSyntax'&gt;]</code>").endswith("x'>]")
    assert hit("<pre><code>FAILED tests/test_a.py::test_b - AssertionError</code></pre>")
    assert hit("<pre><code>Exception: boom</code></pre>")
    for not_error in ["<p>ValueError: not in code</p>", "<code>ValueError</code>", "<pre><code>except ValueError:\n"
                      "    pass</code></pre>", "<pre><code>class MyError(Exception):</code></pre>",
                      "<pre><code>x = 1</code></pre>"]:
        assert hit(not_error) is None, not_error


def test_fetch_keeps_on_stack_answered_questions_with_an_error(tmp_path):
    db = so_fetch.connect(tmp_path / "q.db")
    funnel = so_fetch.fetch(dump(tmp_path / "dump"), db)
    got = stored(db)
    assert sorted(got) == [1, 2, 3, 4]
    assert funnel["rows"] == 19 and funnel["questions"] == 10 and funnel["on this stack"] == 8
    assert funnel["accepted answer"] == 7 and funnel["error quoted"] == 6
    assert funnel["answer scores enough (kept)"] == 4 and funnel["answer not found"] == 1 and funnel["new"] == 4
    assert funnel["answer before its question"] == 1  # answer 103 comes first in the file: found on the second pass

    q = got[1]
    assert q["error"] == ("Traceback (most recent call last):\n  File \"app.py\", line 3, in <module>\n"
                          "psycopg2.errors.UniqueViolation: duplicate key")  # word for word, HTML undone
    assert q["link"] == "https://stackoverflow.com/q/1" and q["title"] == "Question 1 & co"
    assert q["tags"] == ["postgresql", "python"] and q["score"] == 4 and "ON CONFLICT" in q["body"]
    assert q["created"] == "2020-01-02T10:00:00.000" and q["last_activity"] == "2021-01-01T00:00:00.000"
    assert q["licence"] == "CC BY-SA 4.0" and q["author"] == {
        "user_id": 7, "name": "Asker <A>", "link": "https://stackoverflow.com/users/7"}
    a = q["answer"]
    assert a["id"] == 101 and a["link"] == "https://stackoverflow.com/a/101" and a["score"] == 5  # not the 50-point one
    assert a["body"] == "<p>Lock it.</p>" and a["licence"] == "CC BY-SA 3.0" and a["author"]["name"] == "Helper"
    assert got[2]["answer"]["author"] == {"user_id": 9, "name": None, "link": "https://stackoverflow.com/users/9"}
    assert got[3]["error"] == "TypeError: can't compare offset-naive and offset-aware datetimes"
    assert got[4]["error"] == "ERROR:  could not serialize access" and got[4]["licence"] is None

    text = so_fetch.report(db)
    assert "4 questions stored" in text and "posts up to 2020-02-01" in text
    assert "         2  postgresql" in text and "         1  pytest" in text and "         0  alembic" in text
    assert "         1  datetime" in text and "         0  psycopg2" in text
    assert "CC BY-SA 3.0 4" in text and "CC BY-SA 4.0 3" in text and "None 1" in text


def test_rerun_adds_only_new_questions(tmp_path):
    db = so_fetch.connect(tmp_path / "q.db")
    so_fetch.fetch(dump(tmp_path / "d1"), db)
    before = stored(db)
    again = so_fetch.fetch(dump(tmp_path / "d1"), db)
    assert again["answer scores enough (kept)"] == 4 and again["new"] == 0 and stored(db) == before
    newer = so_fetch.fetch(dump(tmp_path / "d2", [question(11, "<zoneinfo><python-3.x>", TRACE, accepted=111),
                                                  answer(111, 11, 4)]), db)
    assert newer["new"] == 1 and sorted(stored(db)) == [1, 2, 3, 4, 11]
    assert db.execute("SELECT count(*) FROM runs").fetchone()[0] == 3


def test_missing_posts_file_stops(tmp_path):
    db = so_fetch.connect(tmp_path / "q.db")
    try:
        so_fetch.fetch(tmp_path, db)
    except SystemExit as e:
        assert "Posts.xml not found" in str(e)
    else:
        raise AssertionError("no stop without Posts.xml")
