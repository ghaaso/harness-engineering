"""Name rules shared by the stores: identifier splitting (word index, C04) and the test-file rules (link kinds, C07).

Identifier splitting (PD 174-175: "over path words, symbol name and body with identifiers split"). The text gives no
rule beyond "identifiers split"; the rule here is the minimal reading of it, and its exact points are handed back
(NOTES.md): a word is a maximal run of letters and digits; a run is cut where a lower-case letter or digit is followed
by an upper-case letter ("parseHttp" -> parse, http) and where a run of capitals is followed by a capital and a
lower-case letter ("HTTPServer" -> http, server); letters and digits are never cut apart ("utf8", "md5" stay whole);
every word is lower-cased; underscores and every other character separate words.

Test rules: `is_test`, `stem` and `core` are the rules of `research-tree/build/improve/code/U4/u4lib.py`, the one
such rule the record has run (spec M1, "Link kinds"), copied with their regular expression.
"""
from __future__ import annotations

import os
import re

_TEST_RE = re.compile(r'(^|/)(tests?|__tests__|spec)/')


def split_word_run(run: str) -> list[str]:
    """Cut one run of letters and digits at case boundaries. `run` holds only alphanumeric characters."""
    out, start = [], 0
    n = len(run)
    for i in range(1, n):
        prev, cur = run[i - 1], run[i]
        nxt = run[i + 1] if i + 1 < n else ''
        lower_to_upper = (prev.islower() or prev.isdigit()) and cur.isupper()
        acronym_end = prev.isupper() and cur.isupper() and nxt != '' and nxt.islower()
        if lower_to_upper or acronym_end:
            out.append(run[start:i])
            start = i
    out.append(run[start:])
    return [w.lower() for w in out]


def words(text: str) -> list[str]:
    """Every word of a text, in order, with repeats: the unit the word index counts."""
    out, cur = [], []
    for ch in text:
        if ch.isalnum():
            cur.append(ch)
        elif cur:
            out.extend(split_word_run(''.join(cur)))
            cur = []
    if cur:
        out.extend(split_word_run(''.join(cur)))
    return out


def stem(path: str) -> str:
    return os.path.basename(path).split('.')[0].lower()


def is_test(path: str) -> bool:
    b = os.path.basename(path).lower()
    return bool(_TEST_RE.search(path.lower()) or b.startswith('test_') or b == 'tests.py'
                or re.search(r'(_test|_tests)\.\w+$', b) or re.search(r'\.(test|spec)\.\w+$', b))


def core(path: str) -> str:
    s = stem(path)
    s = re.sub(r'^test_', '', s)
    s = re.sub(r'_tests?$', '', s)
    return s


def folder(path: str) -> str:
    """The folder of a file ('' for a file at the root)."""
    return path.rsplit('/', 1)[0] if '/' in path else ''
