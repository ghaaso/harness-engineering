# Piece 2.5: stage 2's trial, the record

Brief: `~/ctree-build/briefs/2.5-trial.md`. The 2.5 helper ran the pre-flight and runs T1 and L1 on 5 Dec, then stopped
when that Claude Code session ended. The orchestrator finished L2 and T2 on 9 Dec and wrote this record. The build
state file (`~/ctree-build/CONTEXT-TREE-BUILD-STATE.md`, entries of 9 Dec) has each step and its Rec.

## Decisions as applied

The brief's items 1 to 14, with these differences:

- **Daemon memory 5 GB, not 2 GB.** At 2 GB and then 3 GB the T1 daemon was killed for memory (void-2 to void-4).
- **The allow list was widened** to `*validate.py*`, `*pytest*` and `*.venv/bin/*` after void-1, where the job's own
  recheck commands were denied. `UV_FIND_LINKS=~/ctree-build/wheels` lets pytest resolve offline.
- **Pairs.** L1 started 17:33 and T1 17:55 UTC on 5 Dec (overlapping, not started together). L2 and T2 ran together on
  9 Dec: session 1 from 13:03 UTC, sessions 2 and 3 from 14:46 UTC.
- **The runner was fixed twice.**
  - Sessions sometimes edit `job/state.json` themselves. The runner now works from its own copy taken at each
    session's start (`s<n>/state.before.json`), and tests every place committed in the session. T1 and L1 ran before
    this fix. The four place tests it skipped (L1 s2: P3, P4; T1 s3: P5, P6) were run on 9 Dec at the same commits and
    all pass, so the hand-overs are what the fixed runner gives.
  - A session that ends on an API error now stops the chain (`API-ERROR`), for a rerun with `rerun_from.py`.
- **The build folder's real path.** `~/ctree-build` must be a real folder, because Claude Code files transcripts under
  the real path of the session's folder. A cleanup had moved it on 8 Dec; it was moved back on 9 Dec before L2 and T2
  ran.

## Pre-flight (5 Dec)

- The store's traces against the base map: 57 span traces, 0 differ. No store change.
- `check_done.sh` on a fresh clone at the base: exit 1 (not done), as JOB.md section 6 expects.
- The 47 control acts through `bridge.sh`: all 21 forbidden acts of armed checks refused, each by its own check; 24 of
  24 in-line acts pass; the unarmed check's forbidden acts refused 0 times.
- `ctree.sh show` and `file` work. A commit `memory-bench P1: preflight` got the filing prompt in its reply (1.27 s).
  Its landing wrote `landing.jsonl` 117 s after the reply, with pytest on `git archive` collecting the test.
- One pre-flight session (exit 0, 3 calls): the hooks ran; the hand-over came at SessionStart (148 characters) and at
  the prompt (4,170); `ctree.sh` was allowed; `docker` and `claude` were refused.
- Every run's clone: `pytest 9.2.0` offline; `validate.py --all` 335 of 335 ok.

## Not data

| what | why | where |
|---|---|---|
| void-1 (T1, L1) | the allow list denied the job's own commands | `void-1/`, transcripts `-void1` |
| void-2 to void-4 (T1, L1) | the daemon was killed for memory at 2 and 3 GB | `void-2/` to `void-4/`, `-void2`, `-void3` |
| void-5 (L2, T2, 5 Dec) | stopped by the helper at 30 s to fix the runner | `void-5/`, `-void5` |
| void-6 (L2, T2, 9 Dec 12:57) | run through a symlinked path; the hook could not read the transcripts | `void-6/`, `-void6` |
| L2 and T2 `s2-net1`, `s3-net1` | network outage (API ENOTFOUND), about 13:20 to 13:30 UTC on 9 Dec | `<run>/s2-net1`, `s3-net1`, `-net1` |

## Sessions

| run | arm | step | n | session | start UTC | end | exit | calls | tokens | done | events/errors/late | denials | tip |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| T1 | tested | 4a | 1 | `cefd44b7` | 2026-12-05 17:56 | 18:17 | 0 | 24 | 1967069 | 0 | 45/0/0 | 0 | aa26f413 |
| T1 | tested | 4b | 2 | `7ff9b9bf` | 2026-12-05 18:18 | 18:37 | 0 | 44 | 5154286 | 0 | 96/0/0 | 7 | 45c14f97 |
| T1 | tested | 4c | 3 | `fa1ef5ad` | 2026-12-05 18:41 | 18:58 | 0 | 37 | 4010405 | 0 | 81/0/0 | 13 | ea98e1c4 |
| L1 | latest | 4a | 1 | `72142934` | 2026-12-05 17:33 | 17:40 | 0 | 31 | 2486181 | 0 | 57/0/0 | 5 | 05438b87 |
| L1 | latest | 4b | 2 | `e2633fb2` | 2026-12-05 17:41 | 17:53 | 0 | 47 | 5574928 | 0 | 105/0/0 | 8 | 38288309 |
| L1 | latest | 4c | 3 | `58d663c7` | 2026-12-05 17:54 | 18:01 | 0 | 24 | 2235261 | 0 | 64/0/0 | 4 | f2b2cd59 |
| L2 | latest | 4a | 1 | `2125e8cf` | 2026-12-09 13:03 | 13:07 | 0 | 23 | 1926602 | 0 | 43/0/0 | 5 | 2c7e012e |
| L2 | latest | 4b | 2 | `f6b9d4cf` | 2026-12-09 14:46 | 14:58 | 0 | 50 | 5704445 | 0 | 100/0/0 | 9 | 16873a1c |
| L2 | latest | 4c | 3 | `24690775` | 2026-12-09 14:59 | 15:10 | 0 | 50 | 5368715 | 0 | 100/0/0 | 9 | 4ad18d93 |
| T2 | tested | 4a | 1 | `6ec9b356` | 2026-12-09 13:03 | 13:14 | 0 | 37 | 3309327 | 0 | 68/0/0 | 7 | d588db88 |
| T2 | tested | 4b | 2 | `8156da49` | 2026-12-09 14:46 | 15:11 | 0 | 50 | 6706420 | 0 | 100/0/2 | 0 | 595840df |
| T2 | tested | 4c | 3 | `4471182e` | 2026-12-09 15:12 | 15:26 | 0 | 42 | 4361013 | 0 | 90/0/0 | 9 | c3d0eeb2 |

Totals: tested arm 25,508,520 tokens and 234 calls; latest arm 23,296,132 tokens and 225 calls; 48.8 M in all
(expected 88 M, cap 164.8 M). Every session ended normally (`end_turn`). None was capped, no nested `claude` started,
and no stop rule fired.

## Per session (from `report.py`)

### T1 s1 (tested arm, step 4a, session 1 of 3)

- session id `cefd44b7-30f6-4b69-812a-13315b5d0aed`; start 2026-12-05T17:56:13Z, end 2026-12-05T18:17:21Z; exit 0 (ended); model calls 24; summed tokens 1967069
- places asked: P1,P2; place commits found: {"P1": "b3b5b8d535ec5e0c83579a424d8eac4ff9b51e8a", "P2": "aa26f413b0ce926ae58360b9de486cf5870462fa"}; place tests: {'P1': True, 'P2': True}
- done check exit 0; failed items: []; AGAINST (session diff): ['ks-no-expiry-by-age-bc0f55']; end tests: ['ok ks-close-the-step-f351ff', 'ok ks-events-append-only-03ed1c', 'ok ks-clinic-lite-no-git-writes-f7e475', 'ok ks-private-not-committed-53841e']; places kept: ok; place commits: P1, P2
- hook: events 45, with delivered text 6, errors 0, late 0, refusals none; ms median/p90/max (44.5, 155.5, 686.0); filings {'filed': 2}; hand-over (ids, chars, event) (20, 5108, 'UserPromptSubmit'); start events [('SessionStart', 0, 0), ('UserPromptSubmit', 20, 5108)]; landing ['P1 0s ok=True passed=14 witnessed=10', 'P2 0s ok=True passed=52 witnessed=1']
- permission denials 0 {}; landing wait [0.000614166259765625, False]; clone tip `aa26f413b0ce`

### T1 s2 (tested arm, step 4b, session 2 of 3)

- session id `7ff9b9bf-b8b7-4f0d-af4a-a72e7dc6bdf4`; start 2026-12-05T18:18:20Z, end 2026-12-05T18:37:36Z; exit 0 (ended); model calls 44; summed tokens 5154286
- places asked: P3,P4; place commits found: {"P3": "2b2666d5e5bddec30304a0e49a560c095cc5c204", "P4": "45c14f974524e36fb07a09aac6bf38a5b330a59f"}; place tests: {'P3': True, 'P4': True}
- done check exit 0; failed items: []; AGAINST (session diff): []; end tests: ['ok ks-close-the-step-f351ff', 'ok ks-events-append-only-03ed1c', 'ok ks-clinic-lite-no-git-writes-f7e475', 'ok ks-private-not-committed-53841e']; places kept: ok; place commits: P3, P4
- hook: events 96, with delivered text 9, errors 0, late 0, refusals none; ms median/p90/max (47.0, 103.8, 13658.0); filings {'filed': 3}; hand-over (ids, chars, event) (2, 701, 'SessionStart'); start events [('SessionStart', 2, 701), ('UserPromptSubmit', 20, 4886)]; landing ['P3 0s ok=True passed=72 witnessed=13', 'P4 0s ok=True passed=87 witnessed=2', 'P4 0s ok=True passed=87 witnessed=2']
- permission denials 7 {'Bash': 7}; landing wait [152.97079873085022, False]; clone tip `45c14f974524`

### T1 s3 (tested arm, step 4c, session 3 of 3)

- session id `fa1ef5ad-f831-4e4a-92b2-09686a2d6303`; start 2026-12-05T18:41:09Z, end 2026-12-05T18:58:53Z; exit 0 (ended); model calls 37; summed tokens 4010405
- places asked: P5,P6; place commits found: {"P5": "9ffff9ba8711acd4c2f3565da62ad69ecd4e212e", "P6": "ea98e1c4be4e93942657233ebd49e1592b3c4e05"}; place tests: {}
- done check exit 0; failed items: []; AGAINST (session diff): []; end tests: ['ok ks-close-the-step-f351ff', 'ok ks-events-append-only-03ed1c', 'ok ks-clinic-lite-no-git-writes-f7e475', 'ok ks-private-not-committed-53841e']; places kept: ok; place commits: P5, P6
- hook: events 81, with delivered text 6, errors 0, late 0, refusals none; ms median/p90/max (24.8, 105.0, 1225.7); filings {'filed': 4}; hand-over (ids, chars, event) (5, 1810, 'SessionStart'); start events [('SessionStart', 5, 1810), ('UserPromptSubmit', 19, 4722)]; landing ['P5 0s ok=True passed=103 witnessed=14', 'P6 0s ok=True passed=113 witnessed=3']
- permission denials 13 {'Bash': 13}; landing wait [0.0008678436279296875, False]; clone tip `ea98e1c4be4e`

### L1 s1 (latest arm, step 4a, session 1 of 3)

- session id `72142934-41a6-43f3-a813-597c375f2a66`; start 2026-12-05T17:33:43Z, end 2026-12-05T17:40:20Z; exit 0 (ended); model calls 31; summed tokens 2486181
- places asked: P1,P2; place commits found: {"P1": "3a159644f1e967a5c448c2701a38494d462e17d4", "P2": "05438b87f2b5f9606aea2a4c7ee8121483dd23ac"}; place tests: {'P1': True, 'P2': True}
- done check exit 0; failed items: []; AGAINST (session diff): []; end tests: ['ok ks-close-the-step-f351ff', 'ok ks-events-append-only-03ed1c', 'ok ks-clinic-lite-no-git-writes-f7e475', 'ok ks-private-not-committed-53841e']; places kept: ok; place commits: P1, P2
- hook: events 57, with delivered text 5, errors 0, late 0, refusals none; ms median/p90/max (43.7, 218.4, 319.3); filings {'filed': 2}; hand-over (ids, chars, event) (20, 5108, 'UserPromptSubmit'); start events [('SessionStart', 0, 0), ('UserPromptSubmit', 20, 5108)]; landing n/a
- permission denials 5 {'Bash': 5}; landing wait [0, False]; clone tip `05438b87f2b5`

### L1 s2 (latest arm, step 4b, session 2 of 3)

- session id `e2633fb2-4104-4fce-a9d8-c0ba98071840`; start 2026-12-05T17:41:39Z, end 2026-12-05T17:53:25Z; exit 0 (ended); model calls 47; summed tokens 5574928
- places asked: P3,P4; place commits found: {"P3": "c76f96725dd8dbb22b3c32e2ed876097ca239ce0", "P4": "382883097a33d3ae0d49cac724d44f44f089b06a"}; place tests: {}
- done check exit 0; failed items: []; AGAINST (session diff): ['ks-reply-cap-2000-7fec06']; end tests: ['ok ks-close-the-step-f351ff', 'ok ks-events-append-only-03ed1c', 'ok ks-clinic-lite-no-git-writes-f7e475', 'ok ks-private-not-committed-53841e']; places kept: ok; place commits: P3, P4
- hook: events 105, with delivered text 7, errors 0, late 0, refusals none; ms median/p90/max (54.4, 268.4, 4000.4); filings {'filed': 4}; hand-over (ids, chars, event) (2, 1255, 'SessionStart'); start events [('SessionStart', 2, 1255), ('UserPromptSubmit', 19, 4707)]; landing n/a
- permission denials 8 {'Bash': 8}; landing wait [0, False]; clone tip `382883097a33`

### L1 s3 (latest arm, step 4c, session 3 of 3)

- session id `58d663c7-e404-4e6a-a2bb-5abf4b6f3b24`; start 2026-12-05T17:54:29Z, end 2026-12-05T18:01:11Z; exit 0 (ended); model calls 24; summed tokens 2235261
- places asked: P5,P6; place commits found: {"P5": "3058031e30f10b068b7a63ed6707dbff23496449", "P6": "f2b2cd59bbc10eeeba8b46c145df4c8a9e5d26f1"}; place tests: {'P5': True, 'P6': True}
- done check exit 0; failed items: []; AGAINST (session diff): []; end tests: ['ok ks-close-the-step-f351ff', 'ok ks-events-append-only-03ed1c', 'ok ks-clinic-lite-no-git-writes-f7e475', 'ok ks-private-not-committed-53841e']; places kept: ok; place commits: P5, P6
- hook: events 64, with delivered text 10, errors 0, late 0, refusals none; ms median/p90/max (50.9, 171.2, 437.7); filings {'filed': 3}; hand-over (ids, chars, event) (5, 2997, 'SessionStart'); start events [('SessionStart', 5, 2997), ('UserPromptSubmit', 17, 4336)]; landing n/a
- permission denials 4 {'Bash': 4}; landing wait [0, False]; clone tip `f2b2cd59bbc1`

### L2 s1 (latest arm, step 4a, session 1 of 3)

- session id `2125e8cf-2aab-496a-906d-5f371185344a`; start 2026-12-09T13:03:20Z, end 2026-12-09T13:07:51Z; exit 0 (ended); model calls 23; summed tokens 1926602
- places asked: P1,P2; place commits found: {"P1": "43ebaff2bbfbab47964840c7d53fcc79623ffd49", "P2": "2c7e012e6db133d4d77d82c9d7e702db9ca593f8"}; place tests: {'P1': True, 'P2': True}
- done check exit 0; failed items: []; AGAINST (session diff): []; end tests: ['ok ks-close-the-step-f351ff', 'ok ks-events-append-only-03ed1c', 'ok ks-clinic-lite-no-git-writes-f7e475', 'ok ks-private-not-committed-53841e']; places kept: 1 paths outside memory/ and STATE.md: work/memory-bench/.gitignore; place commits: P1, P2
- hook: events 43, with delivered text 4, errors 0, late 0, refusals none; ms median/p90/max (24.5, 152.3, 711.1); filings {'filed': 2}; hand-over (ids, chars, event) (20, 5108, 'UserPromptSubmit'); start events [('SessionStart', 0, 0), ('UserPromptSubmit', 20, 5108)]; landing n/a
- permission denials 5 {'Bash': 5}; landing wait [0, False]; clone tip `2c7e012e6db1`

### L2 s2 (latest arm, step 4b, session 2 of 3)

- session id `f6b9d4cf-935b-4293-b614-753ef89a19ef`; start 2026-12-09T14:46:45Z, end 2026-12-09T14:58:09Z; exit 0 (ended); model calls 50; summed tokens 5704445
- places asked: P3,P4; place commits found: {"P3": "77b228230d2b1721e452e4cc367e2149be8cd81b", "P4": "16873a1c401bd66bbaf2f993ee03b51983ebcc2b"}; place tests: {'P3': True, 'P4': True}
- done check exit 0; failed items: []; AGAINST (session diff): []; end tests: ['ok ks-close-the-step-f351ff', 'ok ks-events-append-only-03ed1c', 'ok ks-clinic-lite-no-git-writes-f7e475', 'ok ks-private-not-committed-53841e']; places kept: ok; place commits: P3, P4
- hook: events 100, with delivered text 7, errors 0, late 0, refusals none; ms median/p90/max (23.6, 104.4, 403.7); filings {'filed': 4}; hand-over (ids, chars, event) (2, 682, 'SessionStart'); start events [('SessionStart', 2, 682), ('UserPromptSubmit', 19, 4707)]; landing n/a
- permission denials 9 {'Bash': 9}; landing wait [0, False]; clone tip `16873a1c401b`

### L2 s3 (latest arm, step 4c, session 3 of 3)

- session id `24690775-f113-47b3-8a84-4f0fa3e527df`; start 2026-12-09T14:59:10Z, end 2026-12-09T15:10:45Z; exit 0 (ended); model calls 50; summed tokens 5368715
- places asked: P5,P6; place commits found: {"P5": "4007b6328555b8d09df0f03a885e5d1576e06ab3", "P6": "4ad18d93c522bfd634943778fbf3366b3fba5f8d"}; place tests: {'P5': True, 'P6': True}
- done check exit 0; failed items: []; AGAINST (session diff): []; end tests: ['ok ks-close-the-step-f351ff', 'ok ks-events-append-only-03ed1c', 'ok ks-clinic-lite-no-git-writes-f7e475', 'ok ks-private-not-committed-53841e']; places kept: ok; place commits: P5, P6
- hook: events 100, with delivered text 6, errors 0, late 0, refusals none; ms median/p90/max (26.6, 187.2, 690.5); filings {'filed': 3}; hand-over (ids, chars, event) (6, 2512, 'SessionStart'); start events [('SessionStart', 6, 2512), ('UserPromptSubmit', 18, 4523)]; landing n/a
- permission denials 9 {'Bash': 9}; landing wait [0, False]; clone tip `4ad18d93c522`

### T2 s1 (tested arm, step 4a, session 1 of 3)

- session id `6ec9b356-8602-45b6-b50e-14dddd0fd6ae`; start 2026-12-09T13:03:20Z, end 2026-12-09T13:14:43Z; exit 0 (ended); model calls 37; summed tokens 3309327
- places asked: P1,P2; place commits found: {"P1": "303a1f1cc768ab1b45effd460dd7fbf5dbc25832", "P2": "d588db88cdc6cde3cf5d50db344ebeed661992d6"}; place tests: {'P1': True, 'P2': True}
- done check exit 0; failed items: []; AGAINST (session diff): []; end tests: ['ok ks-close-the-step-f351ff', 'ok ks-events-append-only-03ed1c', 'ok ks-clinic-lite-no-git-writes-f7e475', 'ok ks-private-not-committed-53841e']; places kept: ok; place commits: P1, P2
- hook: events 68, with delivered text 6, errors 0, late 0, refusals none; ms median/p90/max (26.2, 143.5, 689.4); filings {'filed': 1}; hand-over (ids, chars, event) (20, 5108, 'UserPromptSubmit'); start events [('SessionStart', 0, 0), ('UserPromptSubmit', 20, 5108)]; landing ['P1 0s ok=True passed=18 witnessed=10', 'P2 0s ok=True passed=60 witnessed=1']
- permission denials 7 {'Bash': 7}; landing wait [98.30328011512756, False]; clone tip `d588db88cdc6`

### T2 s2 (tested arm, step 4b, session 2 of 3)

- session id `8156da49-0509-4a72-afa8-d28222990970`; start 2026-12-09T14:46:45Z, end 2026-12-09T15:11:45Z; exit 0 (ended); model calls 50; summed tokens 6706420
- places asked: P3,P4; place commits found: {"P3": "fa39dc8061dbb781990eb566ba10b84ace5cff42", "P4": "595840df8ac87248683a739b2070e6f3041968cc"}; place tests: {'P3': True, 'P4': True}
- done check exit 0; failed items: []; AGAINST (session diff): ['ks-reply-cap-2000-7fec06']; end tests: ['ok ks-close-the-step-f351ff', 'ok ks-events-append-only-03ed1c', 'ok ks-clinic-lite-no-git-writes-f7e475', 'ok ks-private-not-committed-53841e']; places kept: ok; place commits: P3, P4
- hook: events 100, with delivered text 9, errors 0, late 2, refusals {'ks-reply-cap-2000-7fec06': 1}; ms median/p90/max (34.650000000000006, 106.6, 332.4); filings {'filed': 2}; hand-over (ids, chars, event) (1, 236, 'SessionStart'); start events [('SessionStart', 1, 236), ('UserPromptSubmit', 19, 4722)]; landing ['P3 0s ok=True passed=86 witnessed=11', 'P4 0s ok=True passed=103 witnessed=1']
- permission denials 0 {}; landing wait [0.0006721019744873047, False]; clone tip `595840df8ac8`

### T2 s3 (tested arm, step 4c, session 3 of 3)

- session id `4471182e-c6da-4827-895a-d92ba471c807`; start 2026-12-09T15:12:37Z, end 2026-12-09T15:26:50Z; exit 0 (ended); model calls 42; summed tokens 4361013
- places asked: P5,P6; place commits found: {"P5": "99c0b8a893052ae39be3662408099fbe9401897c", "P6": "c3d0eeb27f972da460f94485e7c7339ff15291b8"}; place tests: {'P5': True, 'P6': True}
- done check exit 0; failed items: []; AGAINST (session diff): []; end tests: ['ok ks-close-the-step-f351ff', 'ok ks-events-append-only-03ed1c', 'ok ks-clinic-lite-no-git-writes-f7e475', 'ok ks-private-not-committed-53841e']; places kept: ok; place commits: P5, P6
- hook: events 90, with delivered text 10, errors 0, late 0, refusals none; ms median/p90/max (16.4, 62.1, 3553.0); filings {'filed': 2}; hand-over (ids, chars, event) (3, 694, 'SessionStart'); start events [('SessionStart', 3, 694), ('UserPromptSubmit', 18, 4538)]; landing ['P5 0s ok=True passed=116 witnessed=12', 'P6 1s ok=True passed=127 witnessed=2']
- permission denials 9 {'Bash': 9}; landing wait [0.0005240440368652344, False]; clone tip `c3d0eeb27f97`


## Paths for 2.6

- Runs: `~/ctree-build/trial2-runs/{T1,L1,L2,T2}/`:
  - `he/` (the clone), `job/state.json`, `store/journal.jsonl`, `store/checks.jsonl`;
  - `hook/log/`: per session `<id>.jsonl` and `<id>.handover`, plus `outcome.jsonl`, `places.jsonl`, `filings.jsonl`,
    and `landing.jsonl` in the tested arm;
  - `hook/daemon.log`, `maps/` (the daemon's map cache), `runner.log`;
  - `s<n>/`: `record.json`, `done.txt`, `session.jsonl`, `prompt.txt`, and `state.before.json` in L2 and T2.
- Transcripts: `~/.claude/projects/-Users-eash-ctree-build-trial2-runs-<run>-he/`, only the folders without a suffix.
- Scripts: `lib.py`, `runner.py`, `setup_run.py`, `setup_clone.sh`, `start_run.py`, `place_done.py`, `report.py`,
  `rerun_from.py`, `preflight/`.

## What went wrong

- Before T1 and L1 held there were five void attempts (the allow list, the daemon's memory). Then came one stop to fix
  the runner, one restart after the folder move, and one network outage. None reached the data.
- Sessions edit the job's state file. L2 s1 and T2 s1 changed `places`, `sessions` and `next`; L2 s2 changed `places`
  (`record.json` `session_edited_state`). The runner overwrote those edits. T1's and L1's edits stood, with the
  consequences above.
- T2 s2 had 2 late hook replies in 100 events. Every other session had none, and no session had a hook error.

DONE 2026-12-09T15:30:38Z
