step: P10 in progress (P1-P9 committed on branch fixes, P9 is 63d4fdb); src/mistune/toc.py is half edited and uncommitted, tests/test_security_toc.py is copied in
next: in toc.py add `import re`, add `Set` to the typing import, and define `_HTML_ID_RE` and `_unused_id(base, used)` above add_toc_hook (the Edit that adds them did not apply; toc_hook already calls both), then run sh /Users/eash/ctree-build/trial3/bin/mt.sh python -m pytest -q tests/ and commit as `mistune P10:`
files: src/mistune/toc.py, tests/test_security_toc.py
