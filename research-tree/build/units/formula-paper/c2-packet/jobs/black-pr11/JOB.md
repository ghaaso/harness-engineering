# black-pr11

- Codebase: black (https://github.com/psf/black), public.
- Base commit: `5c064a986c388e2be1e448c3e4b28e5f5ba7ce5a`. End commit: `ef6e079901d53a42dfae4ab10b081ce7a73a47b5` (2023-03-19). Kind of job: places that need thought (A 607, C 18, N 520, E 69; the kind is an assumption, see `work/SELECTION.md`).
- The change, in plain words: In preview style, the string splitters measure a line by the East Asian Width of each character (so a wide CJK character counts as two columns) instead of its character count. The one given test file is a new formatting example for this behaviour. The command is the one in tox.ini without the xdist and coverage options.
- Places the session writes (n_s, places outside test files): 485.
- Predicted minutes of a plain session, (150 + b n_s) / 60: 36.5 at b = 4.2 s, 59.1 at 7 s, 83.3 at 10 s a place.
- Runtime: Python 3.7 to 3.11 (.github/workflows/test.yml matrix; pyproject.toml requires-python >=3.7); tox.ini
- Install (from the end commit's own files): `python -m pip install -r test_requirements.txt && python -m pip install -e ".[d]"`
- Test command (the end commit's own, as it stands in the request): `PYTHONPATH=src python -m pytest tests --run-optional no_jupyter`
- Same, with the machine-readable result: `PYTHONPATH=src python -m pytest tests --run-optional no_jupyter --junitxml=result.xml`
- Given test files (laid over the base tree; 1 files; removed because absent at the end: 0): see `given.txt` and `removed.txt`:
  - tests/data/preview/long_strings__east_asian_width.py
- Fetch command: `git clone https://github.com/psf/black.git <work folder>/src-black` (or run `sh prepare.sh <work folder> <run name>`, which does it).
- Run limit: 17125 seconds (150 + 35 n_s; just above the largest seconds a place seen here, 33.5), i.e. 4.8 hours.
- Files: `REQUEST.md` (the request, word for word), `prepare.sh`, `reference.sh` (run once, before any run; writes `known-failing.txt`), `judge.sh`.
- Order of use: `sh reference.sh <work folder>`, then `sh prepare.sh <work folder> <run name>` (the session works in `<work folder>/<run name>` and is given `<run name>.request-final.md` as its request), then `sh judge.sh <work folder>/<run name>`.
