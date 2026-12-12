# l1-fix-repo-root hand-back
Done, committed 679ea65e (main.rs only). Cause: without --repo main.rs took the start folder (checks/) as the repository, so every /file request was refused. Fix: new `repository_root` takes the nearest folder at or above the start folder that holds `.git` (today's server likewise uses the repo the tool sits in), else the folder itself. targets.json untouched.
Oracle: `run.mjs --level 1 --only C-008,C-046 --lane 1` on build target-l1-fix-repo-root: PASSED 2 of 2. Build checks run on lane 1 only (lane 3 refuses them); lane 1 was idle when run. cargo test 6/6, fmt, clippy -D warnings clean. front/index.html restored. Targets copy: C:/rust-work/units/l1-fix-repo-root-targets.json (not committed).
No hook refusals. Tokens about 0.25 M, 14 calls.
