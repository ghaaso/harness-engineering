"""One stand-in build for the session, and the name table of each question's state (commit with the patch applied)."""
import pytest

from filefind.contract.standin import build
from filefind.parse import ParseConfig
from filefind.question import names_from_git

# the parser's window size and token counter are not fixed by the designs: test values (windows only touch files with
# no definition, which carry no symbols).
CFG = ParseConfig(window_lines=50, window_overlap=5, token_counter=lambda s: len(s.split()))


@pytest.fixture(scope="session")
def standin(tmp_path_factory):
    return build(tmp_path_factory.mktemp("standin") / "corpus")


@pytest.fixture(scope="session")
def tables(standin):
    """question_id -> (question row, NameTable at its base commit with its patch applied)."""
    out = {}
    for q in standin.fixture.tables["questions"]:
        out[q.question_id] = (q, names_from_git(standin.git_dir, q.base_commit, CFG, q.patch))
    return out
