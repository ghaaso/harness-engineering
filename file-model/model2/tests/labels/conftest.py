"""One stand-in build for the session (mb-FIX's builder), and small hand-made repositories for the cases the stand-in
does not hold (a rename, a pure addition, a deletion and a binary file between the two commits)."""
import pytest

from filefind.contract.standin import build


@pytest.fixture(scope="session")
def standin(tmp_path_factory):
    return build(tmp_path_factory.mktemp("standin") / "corpus")
