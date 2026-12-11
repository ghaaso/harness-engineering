step: P1 math plugin edited in src/mistune/plugins/math.py (block pattern with $$x$$ one-line alternative, inline pattern with $$..$$ display, $`..`$ backtick, and $..$), given tests/fixtures/math.txt already copied in; tests NOT yet run, nothing committed
next: run python -m pytest -q tests/ (use a plain command with a description, no heredocs), fix any failure in src/mistune/plugins/math.py (never edit the fixture), then commit P1 and go on to P2
files: src/mistune/plugins/math.py, tests/fixtures/math.txt
