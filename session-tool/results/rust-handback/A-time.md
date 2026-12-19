# A-time: hand-back (copied by top dfb5b020 from the helper's report to d6598278; it wrote no file here)

Step 3.0: GO. node -e "" 37 ms median, empty Rust main 5.4 ms (twice: 10.8 ms); smallest call kind 32.9 ms, a Bash
PreToolUse call 221.8 ms (6 hooks); each hook 32 to 152 ms. Upper bound saved about 28 min a day at 6,586 calls.
F2, F4 and step3_0 written into checks/budgets.json (old keys kept); `run.mjs --level 1 --only FM-01.oracle,FM-08.floor` exits 0.
F4 (5 runs): server 98 MB; page 282 MB renderer, 714 MB all Edge; first picture 8.8 s (max 10.4); /data.json 1.26 MB in 5 ms.
Limits: F2 ran in a sandbox copy (hooks reading live state may exit early); /data.json change propagation not measured;
item 3 (baseline) not run: checks/baseline.json absent; no tokens figure. QUIET removed (17:5x UTC).
