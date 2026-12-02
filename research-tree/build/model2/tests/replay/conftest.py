"""The stand-in fixture (mb-FIX) built once per test session, and the parser settings the input rows are made with.

The parser's window size, overlap and token counter are not fixed by the designs (mb-PARSE, handed back point 2). The
values here are test fixtures only: "same inputs" and "no leak" must hold for any setting, and the property tests draw
other values.
"""
import pytest

from filefind.contract.standin import build
from filefind.parse.spans import ParseConfig


def words(text: str) -> int:
    return len(text.split())


@pytest.fixture(scope="session")
def standin(tmp_path_factory):
    return build(tmp_path_factory.mktemp("standin") / "corpus")


@pytest.fixture(scope="session")
def cfg():
    return ParseConfig(window_lines=20, window_overlap=5, token_counter=words)


@pytest.fixture(scope="session")
def questions(standin):
    return {q.question_id.split("/", 1)[1]: q for q in standin.fixture.tables["questions"]}
