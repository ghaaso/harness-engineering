"""The unit's fixture, built once per test session (fixture.py)."""
import os
import sys

import pytest

sys.path.insert(0, os.path.dirname(__file__))
import fixture  # noqa: E402


@pytest.fixture(scope="session")
def fx(tmp_path_factory):
    return fixture.build(tmp_path_factory.mktemp("gcol"))
