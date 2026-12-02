"""One stand-in build for the whole test session (it takes about a second); tests that change the environment build
their own."""
import pytest

from filefind.contract.standin import build


@pytest.fixture(scope="session")
def standin(tmp_path_factory):
    return build(tmp_path_factory.mktemp("standin") / "corpus")
