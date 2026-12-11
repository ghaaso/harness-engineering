# black-pr01

- Codebase: black (https://github.com/psf/black), public.
- Base commit: `4fc1354aeb6b217cd18dbdb2a0c41373fa9d8056`. End commit: `f2ea461e9e9fa5c47bb61fd72d512c748928badc` (2021-05-08). Kind of job: many like places (A 4682, C 4470, N 190, E 22; the kind is an assumption, see `work/SELECTION.md`).
- The change, in plain words: The one big file `src/black/__init__.py` is split into many modules (such as `linegen`, `brackets`, `nodes`, `lines`, `comments`, `strings`, `trans`, `files`, `cache`, `output`, `parsing`, `mode`) with the code moved and its imports rewired. The tests change only in their imports; the behaviour stays the same. The command is the one in tox.ini without the xdist and coverage options.
- Places the session writes (n_s, places outside test files): 454.
- Predicted minutes of a plain session, (150 + b n_s) / 60: 34.3 at b = 4.2 s, 55.5 at 7 s, 78.2 at 10 s a place.
- Runtime: Python 3.6 to 3.9 (.github/workflows/test.yml matrix); setup.py python_requires >=3.6.2; tox.ini
- Install (from the end commit's own files): `python -m pip install -r test_requirements.txt && python -m pip install -e ".[d]"`
- Test command (the end commit's own, as it stands in the request): `PYTHONPATH=src python -m pytest tests --run-optional no_python2`
- Same, with the machine-readable result: `PYTHONPATH=src python -m pytest tests --run-optional no_python2 --junitxml=result.xml`
- Given test files (laid over the base tree; 3 files; removed because absent at the end: 0): see `given.txt` and `removed.txt`:
  - tests/test_black.py
  - tests/test_format.py
  - tests/util.py
- Fetch command: `git clone https://github.com/psf/black.git <work folder>/src-black` (or run `sh prepare.sh <work folder> <run name>`, which does it).
- Run limit: 16040 seconds (150 + 35 n_s; just above the largest seconds a place seen here, 33.5), i.e. 4.5 hours.
- Files: `REQUEST.md` (the request, word for word), `prepare.sh`, `reference.sh` (run once, before any run; writes `known-failing.txt`), `judge.sh`.
- Order of use: `sh reference.sh <work folder>`, then `sh prepare.sh <work folder> <run name>` (the session works in `<work folder>/<run name>` and is given `<run name>.request-final.md` as its request), then `sh judge.sh <work folder>/<run name>`.
