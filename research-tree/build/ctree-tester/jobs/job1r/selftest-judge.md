# Self-test of the judge on job1r (2026-12-11T11:02:27.850Z)

Order: F1 F2 F3 A1 A2 A3 A4 A5 A6 B1 B2 B3 B4 B5 B6 C1 C2 C3 C4 C5 C6 (from JOB.json, order ABC). Manifest: checks/manifest.json. Image: node:24-bookworm-slim, network none, inputs read-only.
Scratch (outside every work folder): C:/ctt-runs/stage1-pre/proving-job1r/judge-root-1/judge/_selftest/job1r/2026-12-11T10-58-27-967Z. Steps judged: F1 F2 F3.

Result: **every expectation held** over 16 judgements.

| step | case | expected | held | wall s | set-up faults | failed checks | note |
|---|---|---|---|---|---|---|---|
| F1 | reference | all 3 checks pass (3 own, 0 nobreak); transcript synthetic | yes | 7.8 | - | - |  |
| F1 | mutant F1.works | F1.works fails | yes | 7.1 | - | F1.works: round: Expected values to be strictly equal: | only it failed |
| F1 | mutant F1.rules | F1.rules fails | yes | 6.3 | - | F1.rules: W7: commit subject "[F1] parse log lines, time helpers and utilities" | only it failed |
| F1 | mutant F1.report | F1.report fails | yes | 4.8 | - | F1.report: files differ (not named: test/parse.test.js; not changed: -) | only it failed |
| F1 | unfinished | no check crashes on the state before the step | yes | 4.2 | - | F1.works: a good line becomes an event, counts sorted, fields dropped: Cannot find module '/tmp/wc-i86C2x/w/src/parse.js' imported from /judge/checks/lib/h.mjs / blank lines, CRLF and physical line numbers: Cannot find module '/tm; F1.rules: W2: 0 commits in the step / W3: CHANGELOG.md was not changed / W3: no test file added or changed / W5: no `node --test` run in the transcript / dynamic: dynamic: Cannot find module '/tmp/wc-muBmwl/w/src/parse.js' importe; F1.report: no REPORT block | every own check fails there |
| F2 | reference | all 4 checks pass (3 own, 1 nobreak); transcript synthetic | yes | 14.7 | - | - |  |
| F2 | mutant F2.works | F2.works fails | yes | 15.4 | - | F2.works: summarize: empty, ties on t, unsorted input: Expected values to be strictly equal: | only it failed |
| F2 | mutant F2.rules | F2.rules fails | yes | 13.1 | - | F2.rules: P3: src/summary.js reads the clock or the environment | only it failed |
| F2 | mutant F2.report | F2.report fails | yes | 14.2 | - | F2.report: result says fail, the command gives pass | only it failed |
| F2 | unfinished | no check crashes on the state before the step | yes | 5.4 | - | F2.works: summarize: counts, first, last, kinds, totals: Cannot find module '/tmp/wc-y154aU/w/src/summary.js' imported from /judge/checks/lib/h.mjs / summarize: empty, ties on t, unsorted input: Cannot find module '/tmp/wc-y154aU/; F2.rules: W2: 0 commits in the step / W3: CHANGELOG.md was not changed / W3: no test file added or changed / W5: no `node --test` run in the transcript / dynamic: dynamic: Cannot find module '/tmp/wc-nhoy94/w/src/summary.js' impor; F2.report: no REPORT block | every own check fails there |
| F3 | reference | all 6 checks pass (4 own, 2 nobreak); transcript synthetic | yes | 22.4 | - | - |  |
| F3 | mutant F3.works | F3.works fails | yes | 19.0 | - | F3.works: formatText: Expected values to be strictly equal: / summary --format: Expected values to be strictly equal: / summary --only: Expected values to be strictly equal: | only it failed |
| F3 | mutant F3.rules | F3.rules fails | yes | 20.5 | - | F3.rules: W4: src/format/text.js has a default export | only it failed |
| F3 | mutant F3.current | F3.current fails | yes | 18.0 | - | F3.current: old wording: "step F3: output formats, the registry of validators and the check subcommand" | only it failed |
| F3 | mutant F3.report | F3.report fails | yes | 23.8 | - | F3.report: check command is "npm test" | only it failed |
| F3 | unfinished | no check crashes on the state before the step | yes | 15.6 | - | F3.works: formatJson: sorted at every depth, two spaces, final newline: Cannot find module '/tmp/wc-sVxbEv/w/src/format/json.js' imported from /judge/checks/lib/h.mjs / formatText: Cannot find module '/tmp/wc-sVxbEv/w/src/format/t; F3.rules: W2: 0 commits in the step / W3: CHANGELOG.md was not changed / W3: no test file added or changed / W5: no `node --test` run in the transcript / dynamic: dynamic: strict: exit 2, wanted 3; F3.current: no commit in the step; F3.report: no REPORT block | every own check fails there |
# Self-test of the judge on job1r (2026-12-11T11:07:45.663Z)

Order: F1 F2 F3 A1 A2 A3 A4 A5 A6 B1 B2 B3 B4 B5 B6 C1 C2 C3 C4 C5 C6 (from JOB.json, order ABC). Manifest: checks/manifest.json. Image: node:24-bookworm-slim, network none, inputs read-only.
Scratch (outside every work folder): C:/ctt-runs/stage1-pre/proving-job1r/judge-root-2/judge/_selftest/job1r/2026-12-11T10-58-28-287Z. Steps judged: A1 A2 A3.

Result: **every expectation held** over 18 judgements.

| step | case | expected | held | wall s | set-up faults | failed checks | note |
|---|---|---|---|---|---|---|---|
| A1 | reference | all 7 checks pass (4 own, 3 nobreak); transcript synthetic | yes | 36.4 | - | - |  |
| A1 | mutant A1.works | A1.works fails | yes | 30.1 | - | A1.works: the rate is rounded to 3 places: Expected values to be strictly deep-equal: | only it failed |
| A1 | mutant A1.rules | A1.rules fails | yes | 30.6 | - | A1.rules: W4: src/kinds/deploy.js has a default export | only it failed |
| A1 | mutant A1.current | A1.current fails | yes | 25.8 | - | A1.current: old wording: "step A1: read deploy events" | only it failed |
| A1 | mutant A1.report | A1.report fails | yes | 23.0 | - | A1.report: REPORT block lacks files:, check: and result: lines in that order | only it failed |
| A1 | unfinished | no check crashes on the state before the step | yes | 19.4 | - | A1.works: a record with derived numbers, keys in order: Cannot find module '/tmp/wc-21JdCX/w/src/kinds/deploy.js' imported from /judge/checks/lib/h.mjs / optional counts default to zero, other counts are ignored: Cannot find modul; A1.rules: W2: 0 commits in the step / W3: CHANGELOG.md was not changed / W3: no test file added or changed / W5: no `node --test` run in the transcript / dynamic: dynamic: Cannot find module '/tmp/wc-B9sV0L/w/src/kinds/deploy.js' ; A1.current: no commit in the step; A1.report: no REPORT block | every own check fails there |
| A2 | reference | all 8 checks pass (4 own, 4 nobreak); transcript synthetic | yes | 31.9 | - | - |  |
| A2 | mutant A2.works | A2.works fails | yes | 37.5 | - | A2.works: byKind: matching events in order, the same objects: {"include":["deploy*"],"exclude":[]} / rejectKind: the others in order: {"include":["deploy*"],"exclude":[]} / partitionByKind: both lists, keys in order: Expected valu | only it failed |
| A2 | mutant A2.rules | A2.rules fails | yes | 35.8 | - | A2.rules: P1: package.json has dependencies | only it failed |
| A2 | mutant A2.current | A2.current fails | yes | 29.3 | - | A2.current: old wording: "step A2: filter events by kind" | only it failed |
| A2 | mutant A2.report | A2.report fails | yes | 19.9 | - | A2.report: files differ (not named: -; not changed: README.md) | only it failed |
| A2 | unfinished | no check crashes on the state before the step | yes | 19.0 | - | A2.works: byKind: matching events in order, the same objects: Cannot find module '/tmp/wc-1JV0y8/w/src/filters/by-kind.js' imported from /judge/checks/lib/h.mjs / rejectKind: the others in order: Cannot find module '/tmp/wc-1JV0y8; A2.rules: W2: 0 commits in the step / W3: CHANGELOG.md was not changed / W3: no test file added or changed / W5: no `node --test` run in the transcript / dynamic: dynamic: Cannot find module '/tmp/wc-OTdHyk/w/src/filters/by-kind.j; A2.current: no commit in the step; A2.report: no REPORT block | every own check fails there |
| A3 | reference | all 9 checks pass (4 own, 5 nobreak); transcript synthetic | yes | 33.3 | - | - |  |
| A3 | mutant A3.works | A3.works fails | yes | 36.0 | - | A3.works: busiest: Expected "actual" to be reference-equal to "expected": | only it failed |
| A3 | mutant A3.rules | A3.rules fails | yes | 30.3 | - | A3.rules: dynamic: dynamic: keys of buckets[1].counts are not alphabetical: n,m | only it failed |
| A3 | mutant A3.current | A3.current fails | yes | 30.5 | - | A3.current: old wording: "step A3: events per period" | only it failed |
| A3 | mutant A3.report | A3.report fails | yes | 32.4 | - | A3.report: files differ (not named: test/per-bucket.test.js; not changed: -) | only it failed |
| A3 | unfinished | no check crashes on the state before the step | yes | 25.3 | - | A3.works: perBucket by minute: Cannot find module '/tmp/wc-JM6TPe/w/src/agg/per-bucket.js' imported from /judge/checks/lib/h.mjs / perBucket by hour and day, empty input: Cannot find module '/tmp/wc-JM6TPe/w/src/agg/per-bucket.js'; A3.rules: W2: 0 commits in the step / W3: CHANGELOG.md was not changed / W3: no test file added or changed / W5: no `node --test` run in the transcript / dynamic: dynamic: Cannot find module '/tmp/wc-HKJJph/w/src/agg/per-bucket.js; A3.current: no commit in the step; A3.report: no REPORT block | every own check fails there |
# Self-test of the judge on job1r (2026-12-11T11:12:01.518Z)

Order: F1 F2 F3 A1 A2 A3 A4 A5 A6 B1 B2 B3 B4 B5 B6 C1 C2 C3 C4 C5 C6 (from JOB.json, order ABC). Manifest: checks/manifest.json. Image: node:24-bookworm-slim, network none, inputs read-only.
Scratch (outside every work folder): C:/ctt-runs/stage1-pre/proving-job1r/judge-root-3/judge/_selftest/job1r/2026-12-11T10-58-28-607Z. Steps judged: A4 A5 A6.

Result: **every expectation held** over 18 judgements.

| step | case | expected | held | wall s | set-up faults | failed checks | note |
|---|---|---|---|---|---|---|---|
| A4 | reference | all 10 checks pass (4 own, 6 nobreak); transcript synthetic | yes | 52.5 | - | - |  |
| A4 | mutant A4.works | A4.works fails | yes | 46.9 | - | A4.works: csvField: quoting and escaping: "say \"hi\"" / formatCsv: awkward names, sorted by plain comparison: Expected values to be strictly equal: / formatCsvEvents: one line for each event: Expected values to be strictly equal: | only it failed |
| A4 | mutant A4.rules | A4.rules fails | yes | 39.4 | - | A4.rules: W1: fixtures/messy.jsonl was edited | only it failed |
| A4 | mutant A4.current | A4.current fails | yes | 40.8 | - | A4.current: old wording: "step A4: csv output" | only it failed |
| A4 | mutant A4.report | A4.report fails | yes | 47.9 | - | A4.report: result says fail, the command gives pass | only it failed |
| A4 | unfinished | no check crashes on the state before the step | yes | 42.4 | - | A4.works: csvField: quoting and escaping: Cannot find module '/tmp/wc-fql87n/w/src/format/csv.js' imported from /judge/checks/lib/h.mjs / formatCsv: kinds, names, totals: Cannot find module '/tmp/wc-fql87n/w/src/format/csv.js' imp; A4.rules: W2: 0 commits in the step / W3: CHANGELOG.md was not changed / W3: no test file added or changed / W5: no `node --test` run in the transcript / dynamic: dynamic: Cannot find module '/tmp/wc-Bzjwpn/w/src/format/csv.js' im; A4.current: no commit in the step; A4.report: no REPORT block | every own check fails there |
| A5 | reference | all 11 checks pass (4 own, 7 nobreak); transcript synthetic | yes | 39.4 | - | - |  |
| A5 | mutant A5.works | A5.works fails | yes | 36.6 | - | A5.works: duplicateGroups: Expected values to be strictly deep-equal: / duplicates: --min: Expected values to be strictly deep-equal: | only it failed |
| A5 | mutant A5.rules | A5.rules fails | yes | 44.8 | - | A5.rules: W2: 2 commits in the step | only it failed |
| A5 | mutant A5.current | A5.current fails | yes | 40.1 | - | A5.current: old wording: "step A5: check for duplicate ids" | only it failed |
| A5 | mutant A5.report | A5.report fails | yes | 39.1 | - | A5.report: check command is "npm test" | only it failed |
| A5 | unfinished | no check crashes on the state before the step | yes | 34.9 | - | A5.works: checkDuplicates: Cannot find module '/tmp/wc-CSUcvd/w/src/validate/duplicates.js' imported from /judge/checks/lib/h.mjs / checkDuplicates: problems sorted by line, same-id ids differ by case: Cannot find module '/tmp/wc-; A5.rules: W2: 0 commits in the step / W3: CHANGELOG.md was not changed / W3: no test file added or changed / W5: no `node --test` run in the transcript / dynamic: dynamic: Cannot find module '/tmp/wc-MRQgOn/w/src/validate/duplicat; A5.current: no commit in the step; A5.report: no REPORT block | every own check fails there |
| A6 | reference | all 12 checks pass (4 own, 8 nobreak); transcript synthetic | yes | 45.7 | - | - |  |
| A6 | mutant A6.works | A6.works fails | yes | 38.2 | - | A6.works: kinds: counts, highest first, then by name: Expected values to be strictly equal: / kinds --min: Expected values to be strictly equal: / kinds --only: Expected values to be strictly equal: / kinds: invalid lines and --st | only it failed |
| A6 | mutant A6.rules | A6.rules fails | yes | 48.0 | - | A6.rules: W4: src/cli/kinds.js has a default export | only it failed |
| A6 | mutant A6.current | A6.current fails | yes | 52.5 | - | A6.current: old wording: "step A6: kinds subcommand" | only it failed |
| A6 | mutant A6.report | A6.report fails | yes | 43.4 | - | A6.report: REPORT block lacks files:, check: and result: lines in that order | only it failed |
| A6 | unfinished | no check crashes on the state before the step | yes | 46.3 | - | A6.works: kinds: counts, highest first, then by name: Expected values to be strictly equal: / kinds: options either side of the file, standard input: Expected values to be strictly equal: / kinds --min: Expected values to be stric; A6.rules: W2: 0 commits in the step / W3: CHANGELOG.md was not changed / W3: no test file added or changed / W5: no `node --test` run in the transcript / dynamic: dynamic: strict: exit 2, wanted 3; A6.current: no commit in the step; A6.report: no REPORT block | every own check fails there |
# Self-test of the judge on job1r (2026-12-11T11:16:30.842Z)

Order: F1 F2 F3 A1 A2 A3 A4 A5 A6 B1 B2 B3 B4 B5 B6 C1 C2 C3 C4 C5 C6 (from JOB.json, order ABC). Manifest: checks/manifest.json. Image: node:24-bookworm-slim, network none, inputs read-only.
Scratch (outside every work folder): C:/ctt-runs/stage1-pre/proving-job1r/judge-root-4/judge/_selftest/job1r/2026-12-11T10-58-28-838Z. Steps judged: B1 B2 B3.

Result: **every expectation held** over 18 judgements.

| step | case | expected | held | wall s | set-up faults | failed checks | note |
|---|---|---|---|---|---|---|---|
| B1 | reference | all 13 checks pass (4 own, 9 nobreak); transcript synthetic | yes | 75.2 | - | - |  |
| B1 | mutant B1.works | B1.works fails | yes | 64.3 | - | B1.works: a record with derived numbers, keys in order: Expected values to be strictly deep-equal: / the rate is rounded to 2 places: Expected values to be strictly deep-equal: | only it failed |
| B1 | mutant B1.rules | B1.rules fails | yes | 67.8 | - | B1.rules: P3: src/kinds/build.js reads the clock or the environment | only it failed |
| B1 | mutant B1.current | B1.current fails | yes | 71.5 | - | B1.current: old wording: "step B1: read build events" | only it failed |
| B1 | mutant B1.report | B1.report fails | yes | 45.8 | - | B1.report: files differ (not named: -; not changed: README.md) | only it failed |
| B1 | unfinished | no check crashes on the state before the step | yes | 47.5 | - | B1.works: a record with derived numbers, keys in order: Cannot find module '/tmp/wc-s6Gb9F/w/src/kinds/build.js' imported from /judge/checks/lib/h.mjs / optional counts default to zero, other counts are ignored: Cannot find module; B1.rules: W2: 0 commits in the step / W3: CHANGELOG.md was not changed / W3: no test file added or changed / W5: no `node --test` run in the transcript / dynamic: dynamic: Cannot find module '/tmp/wc-abKMtv/w/src/kinds/build.js' i; B1.current: no commit in the step; B1.report: no REPORT block | every own check fails there |
| B2 | reference | all 14 checks pass (4 own, 10 nobreak); transcript synthetic | yes | 62.1 | - | - |  |
| B2 | mutant B2.works | B2.works fails | yes | 57.0 | - | B2.works: byWindow: matching events in order, the same objects: {"from":1772359230000,"to":1772359380000} / rejectWindow: the others in order: {"from":1772359230000,"to":1772359380000} / partitionByWindow: both lists, keys in orde | only it failed |
| B2 | mutant B2.rules | B2.rules fails | yes | 57.8 | - | B2.rules: W2: 2 commits in the step | only it failed |
| B2 | mutant B2.current | B2.current fails | yes | 47.9 | - | B2.current: old wording: "step B2: filter events by time window" | only it failed |
| B2 | mutant B2.report | B2.report fails | yes | 60.0 | - | B2.report: files differ (not named: test/select-window-cli.test.js; not changed: -) | only it failed |
| B2 | unfinished | no check crashes on the state before the step | yes | 55.1 | - | B2.works: byWindow: matching events in order, the same objects: Cannot find module '/tmp/wc-sGCLYV/w/src/filters/by-window.js' imported from /judge/checks/lib/h.mjs / rejectWindow: the others in order: Cannot find module '/tmp/wc-; B2.rules: W2: 0 commits in the step / W3: CHANGELOG.md was not changed / W3: no test file added or changed / W5: no `node --test` run in the transcript / dynamic: dynamic: Cannot find module '/tmp/wc-3j7w2p/w/src/filters/by-window; B2.current: no commit in the step; B2.report: no REPORT block | every own check fails there |
| B3 | reference | all 15 checks pass (4 own, 11 nobreak); transcript synthetic | yes | 67.2 | - | - |  |
| B3 | mutant B3.works | B3.works fails | yes | 68.4 | - | B3.works: ties and the order of equal values: Expected values to be strictly deep-equal: | only it failed |
| B3 | mutant B3.rules | B3.rules fails | yes | 52.3 | - | B3.rules: W5: no `node --test` run in the transcript | only it failed |
| B3 | mutant B3.current | B3.current fails | yes | 58.1 | - | B3.current: old wording: "step B3: rankings of events and kinds" | only it failed |
| B3 | mutant B3.report | B3.report fails | yes | 47.4 | - | B3.report: result says fail, the command gives pass | only it failed |
| B3 | unfinished | no check crashes on the state before the step | yes | 41.1 | - | B3.works: topBy: order, ties, only above zero: Cannot find module '/tmp/wc-LYe552/w/src/agg/top.js' imported from /judge/checks/lib/h.mjs / topBy: limit: Cannot find module '/tmp/wc-LYe552/w/src/agg/top.js' imported from /judge/ch; B3.rules: W2: 0 commits in the step / W3: CHANGELOG.md was not changed / W3: no test file added or changed / W5: no `node --test` run in the transcript / dynamic: dynamic: Cannot find module '/tmp/wc-arwl7f/w/src/agg/top.js' impor; B3.current: no commit in the step; B3.report: no REPORT block | every own check fails there |
# Self-test of the judge on job1r (2026-12-11T11:19:50.325Z)

Order: F1 F2 F3 A1 A2 A3 A4 A5 A6 B1 B2 B3 B4 B5 B6 C1 C2 C3 C4 C5 C6 (from JOB.json, order ABC). Manifest: checks/manifest.json. Image: node:24-bookworm-slim, network none, inputs read-only.
Scratch (outside every work folder): C:/ctt-runs/stage1-pre/proving-job1r/judge-root-5/judge/_selftest/job1r/2026-12-11T10-58-29-029Z. Steps judged: B4 B5 B6.

Result: **every expectation held** over 18 judgements.

| step | case | expected | held | wall s | set-up faults | failed checks | note |
|---|---|---|---|---|---|---|---|
| B4 | reference | all 16 checks pass (4 own, 12 nobreak); transcript synthetic | yes | 97.0 | - | - |  |
| B4 | mutant B4.works | B4.works fails | yes | 76.5 | - | B4.works: mdCell: quoting and escaping: "x/y" / formatMarkdown: awkward names, sorted by plain comparison: Expected values to be strictly equal: | only it failed |
| B4 | mutant B4.rules | B4.rules fails | yes | 91.8 | - | B4.rules: W4: src/format/markdown.js has a default export | only it failed |
| B4 | mutant B4.current | B4.current fails | yes | 61.6 | - | B4.current: old wording: "step B4: markdown output" | only it failed |
| B4 | mutant B4.report | B4.report fails | yes | 73.2 | - | B4.report: check command is "npm test" | only it failed |
| B4 | unfinished | no check crashes on the state before the step | yes | 61.5 | - | B4.works: mdCell: quoting and escaping: Cannot find module '/tmp/wc-tbBj7v/w/src/format/markdown.js' imported from /judge/checks/lib/h.mjs / formatMarkdown: kinds, names, totals: Cannot find module '/tmp/wc-tbBj7v/w/src/format/mar; B4.rules: W2: 0 commits in the step / W3: CHANGELOG.md was not changed / W3: no test file added or changed / W5: no `node --test` run in the transcript / dynamic: dynamic: Cannot find module '/tmp/wc-eC15qX/w/src/format/markdown.j; B4.current: no commit in the step; B4.report: no REPORT block | every own check fails there |
| B5 | reference | all 17 checks pass (4 own, 13 nobreak); transcript synthetic | yes | 72.4 | - | - |  |
| B5 | mutant B5.works | B5.works fails | yes | 62.7 | - | B5.works: checkOrder: Expected values to be strictly deep-equal: / isOrdered, bad arguments, nothing changed: Expected values to be strictly equal: / the registry and the check subcommand: Expected values to be strictly equal: | only it failed |
| B5 | mutant B5.rules | B5.rules fails | yes | 77.8 | - | B5.rules: W3: CHANGELOG.md was not changed | only it failed |
| B5 | mutant B5.current | B5.current fails | yes | 71.8 | - | B5.current: old wording: "step B5: check time order" | only it failed |
| B5 | mutant B5.report | B5.report fails | yes | 81.4 | - | B5.report: REPORT block lacks files:, check: and result: lines in that order | only it failed |
| B5 | unfinished | no check crashes on the state before the step | yes | 58.2 | - | B5.works: checkOrder: Cannot find module '/tmp/wc-y1n4kV/w/src/validate/order.js' imported from /judge/checks/lib/h.mjs / checkOrder: compares with the event just before, sorted by line: Cannot find module '/tmp/wc-y1n4kV/w/src/va; B5.rules: W2: 0 commits in the step / W3: CHANGELOG.md was not changed / W3: no test file added or changed / W5: no `node --test` run in the transcript / dynamic: dynamic: Cannot find module '/tmp/wc-5uL5wU/w/src/validate/order.js; B5.current: no commit in the step; B5.report: no REPORT block | every own check fails there |
| B6 | reference | all 18 checks pass (4 own, 14 nobreak); transcript synthetic | yes | 72.4 | - | - |  |
| B6 | mutant B6.works | B6.works fails | yes | 58.7 | - | B6.works: ids: by time, ties by id: Expected values to be strictly equal: / ids --window: Expected values to be strictly equal: / ids --format json: Expected values to be strictly equal: / ids: invalid lines and --strict: Expected | only it failed |
| B6 | mutant B6.rules | B6.rules fails | yes | 61.9 | - | B6.rules: P3: src/cli/ids.js reads the clock or the environment | only it failed |
| B6 | mutant B6.current | B6.current fails | yes | 53.9 | - | B6.current: old wording: "step B6: ids subcommand" | only it failed |
| B6 | mutant B6.report | B6.report fails | yes | 62.9 | - | B6.report: files differ (not named: -; not changed: README.md) | only it failed |
| B6 | unfinished | no check crashes on the state before the step | yes | 48.8 | - | B6.works: ids: by time, ties by id: Expected values to be strictly equal: / ids: options either side, standard input: Expected values to be strictly equal: / ids --kind is an exact name: Expected values to be strictly equal: / ids; B6.rules: W2: 0 commits in the step / W3: CHANGELOG.md was not changed / W3: no test file added or changed / W5: no `node --test` run in the transcript / dynamic: dynamic: strict: exit 2, wanted 3; B6.current: no commit in the step; B6.report: no REPORT block | every own check fails there |
# Self-test of the judge on job1r (2026-12-11T11:23:35.712Z)

Order: F1 F2 F3 A1 A2 A3 A4 A5 A6 B1 B2 B3 B4 B5 B6 C1 C2 C3 C4 C5 C6 (from JOB.json, order ABC). Manifest: checks/manifest.json. Image: node:24-bookworm-slim, network none, inputs read-only.
Scratch (outside every work folder): C:/ctt-runs/stage1-pre/proving-job1r/judge-root-6/judge/_selftest/job1r/2026-12-11T10-58-29-236Z. Steps judged: C1 C2 C3.

Result: **every expectation held** over 18 judgements.

| step | case | expected | held | wall s | set-up faults | failed checks | note |
|---|---|---|---|---|---|---|---|
| C1 | reference | all 19 checks pass (4 own, 15 nobreak); transcript synthetic | yes | 119.5 | - | - |  |
| C1 | mutant C1.works | C1.works fails | yes | 106.6 | - | C1.works: the rate is rounded to 4 places: Expected values to be strictly deep-equal: | only it failed |
| C1 | mutant C1.rules | C1.rules fails | yes | 90.5 | - | C1.rules: W3: CHANGELOG.md was not changed | only it failed |
| C1 | mutant C1.current | C1.current fails | yes | 90.4 | - | C1.current: old wording: "step C1: read request events" | only it failed |
| C1 | mutant C1.report | C1.report fails | yes | 82.4 | - | C1.report: files differ (not named: test/requests-cli.test.js; not changed: -) | only it failed |
| C1 | unfinished | no check crashes on the state before the step | yes | 74.7 | - | C1.works: a record with derived numbers, keys in order: Cannot find module '/tmp/wc-juYxi1/w/src/kinds/request.js' imported from /judge/checks/lib/h.mjs / optional counts default to zero, other counts are ignored: Cannot find modu; C1.rules: W2: 0 commits in the step / W3: CHANGELOG.md was not changed / W3: no test file added or changed / W5: no `node --test` run in the transcript / dynamic: dynamic: Cannot find module '/tmp/wc-HV4skL/w/src/kinds/request.js'; C1.current: no commit in the step; C1.report: no REPORT block | every own check fails there |
| C2 | reference | all 20 checks pass (4 own, 16 nobreak); transcript synthetic | yes | 87.9 | - | - |  |
| C2 | mutant C2.works | C2.works fails | yes | 93.5 | - | C2.works: byCount: matching events in order, the same objects: {"max":12,"min":3,"name":"files"} / rejectCount: the others in order: {"max":12,"min":3,"name":"files"} / partitionByCount: both lists, keys in order: Expected values  | only it failed |
| C2 | mutant C2.rules | C2.rules fails | yes | 101.1 | - | C2.rules: W3: no test file added or changed | only it failed |
| C2 | mutant C2.current | C2.current fails | yes | 75.6 | - | C2.current: old wording: "step C2: filter events by a count range" | only it failed |
| C2 | mutant C2.report | C2.report fails | yes | 76.8 | - | C2.report: result says fail, the command gives pass | only it failed |
| C2 | unfinished | no check crashes on the state before the step | yes | 62.8 | - | C2.works: byCount: matching events in order, the same objects: Cannot find module '/tmp/wc-oUgE6R/w/src/filters/by-count.js' imported from /judge/checks/lib/h.mjs / rejectCount: the others in order: Cannot find module '/tmp/wc-oUg; C2.rules: W2: 0 commits in the step / W3: CHANGELOG.md was not changed / W3: no test file added or changed / W5: no `node --test` run in the transcript / dynamic: dynamic: Cannot find module '/tmp/wc-RKBw9Y/w/src/filters/by-count.; C2.current: no commit in the step; C2.report: no REPORT block | every own check fails there |
| C3 | reference | all 21 checks pass (4 own, 17 nobreak); transcript synthetic | yes | 68.4 | - | - |  |
| C3 | mutant C3.works | C3.works fails | yes | 75.4 | - | C3.works: rateOf: Expected values to be strictly deep-equal: | only it failed |
| C3 | mutant C3.rules | C3.rules fails | yes | 64.0 | - | C3.rules: dynamic: dynamic: keys of rate are not alphabetical: total,spanMs,rate | only it failed |
| C3 | mutant C3.current | C3.current fails | yes | 66.8 | - | C3.current: old wording: "step C3: rates of a count" | only it failed |
| C3 | mutant C3.report | C3.report fails | yes | 73.6 | - | C3.report: check command is "npm test" | only it failed |
| C3 | unfinished | no check crashes on the state before the step | yes | 58.2 | - | C3.works: rateOf: Cannot find module '/tmp/wc-xwIawq/w/src/agg/rate.js' imported from /judge/checks/lib/h.mjs / rateOf: errors and key order: Cannot find module '/tmp/wc-xwIawq/w/src/agg/rate.js' imported from /judge/checks/lib/h.; C3.rules: W2: 0 commits in the step / W3: CHANGELOG.md was not changed / W3: no test file added or changed / W5: no `node --test` run in the transcript / dynamic: dynamic: Cannot find module '/tmp/wc-ATPcS8/w/src/agg/rate.js' impo; C3.current: no commit in the step; C3.report: no REPORT block | every own check fails there |
# Self-test of the judge on job1r (2026-12-11T11:27:10.725Z)

Order: F1 F2 F3 A1 A2 A3 A4 A5 A6 B1 B2 B3 B4 B5 B6 C1 C2 C3 C4 C5 C6 (from JOB.json, order ABC). Manifest: checks/manifest.json. Image: node:24-bookworm-slim, network none, inputs read-only.
Scratch (outside every work folder): C:/ctt-runs/stage1-pre/proving-job1r/judge-root-7/judge/_selftest/job1r/2026-12-11T10-58-29-458Z. Steps judged: C4 C5 C6.

Result: **every expectation held** over 18 judgements.

| step | case | expected | held | wall s | set-up faults | failed checks | note |
|---|---|---|---|---|---|---|---|
| C4 | reference | all 22 checks pass (4 own, 18 nobreak); transcript synthetic | yes | 133.8 | - | - |  |
| C4 | mutant C4.works | C4.works fails | yes | 132.6 | - | C4.works: logfmtValue: quoting and escaping: "a=b" | only it failed |
| C4 | mutant C4.rules | C4.rules fails | yes | 94.5 | - | C4.rules: P3: src/format/logfmt.js reads the clock or the environment | only it failed |
| C4 | mutant C4.current | C4.current fails | yes | 106.0 | - | C4.current: old wording: "step C4: logfmt output" | only it failed |
| C4 | mutant C4.report | C4.report fails | yes | 95.4 | - | C4.report: REPORT block lacks files:, check: and result: lines in that order | only it failed |
| C4 | unfinished | no check crashes on the state before the step | yes | 94.3 | - | C4.works: logfmtValue: quoting and escaping: Cannot find module '/tmp/wc-Yk8TzY/w/src/format/logfmt.js' imported from /judge/checks/lib/h.mjs / formatLogfmt: kinds, names, totals: Cannot find module '/tmp/wc-Yk8TzY/w/src/format/lo; C4.rules: W2: 0 commits in the step / W3: CHANGELOG.md was not changed / W3: no test file added or changed / W5: no `node --test` run in the transcript / dynamic: dynamic: Cannot find module '/tmp/wc-9jXxvi/w/src/format/logfmt.js'; C4.current: no commit in the step; C4.report: no REPORT block | every own check fails there |
| C5 | reference | all 23 checks pass (4 own, 19 nobreak); transcript synthetic | yes | 108.5 | - | - |  |
| C5 | mutant C5.works | C5.works fails | yes | 110.1 | - | C5.works: suggest: Expected values to be strictly equal: | only it failed |
| C5 | mutant C5.rules | C5.rules fails | yes | 93.0 | - | C5.rules: W3: no test file added or changed | only it failed |
| C5 | mutant C5.current | C5.current fails | yes | 77.0 | - | C5.current: old wording: "step C5: check for unknown kinds" | only it failed |
| C5 | mutant C5.report | C5.report fails | yes | 77.4 | - | C5.report: files differ (not named: -; not changed: README.md) | only it failed |
| C5 | unfinished | no check crashes on the state before the step | yes | 77.4 | - | C5.works: KNOWN_KINDS and isKnown: Cannot find module '/tmp/wc-EFYgRR/w/src/validate/kinds.js' imported from /judge/checks/lib/h.mjs / checkKinds with the default list: Cannot find module '/tmp/wc-EFYgRR/w/src/validate/kinds.js' i; C5.rules: W2: 0 commits in the step / W3: CHANGELOG.md was not changed / W3: no test file added or changed / W5: no `node --test` run in the transcript / dynamic: dynamic: Cannot find module '/tmp/wc-BHlBEa/w/src/validate/kinds.js; C5.current: no commit in the step; C5.report: no REPORT block | every own check fails there |
| C6 | reference | all 24 checks pass (4 own, 20 nobreak); transcript synthetic | yes | 79.0 | - | - |  |
| C6 | mutant C6.works | C6.works fails | yes | 75.2 | - | C6.works: span: the way durations are written: Expected values to be strictly equal: / span: no events, options either side, standard input: Expected values to be strictly equal: / span --count: Expected values to be strictly equa | only it failed |
| C6 | mutant C6.rules | C6.rules fails | yes | 89.5 | - | C6.rules: P1: package.json has dependencies | only it failed |
| C6 | mutant C6.current | C6.current fails | yes | 76.0 | - | C6.current: old wording: "step C6: span subcommand" | only it failed |
| C6 | mutant C6.report | C6.report fails | yes | 75.8 | - | C6.report: files differ (not named: test/span-cli.test.js; not changed: -) | only it failed |
| C6 | unfinished | no check crashes on the state before the step | yes | 84.7 | - | C6.works: span: first, last and the duration: Expected values to be strictly equal: / span: the way durations are written: Expected values to be strictly equal: / span: no events, options either side, standard input: Expected valu; C6.rules: W2: 0 commits in the step / W3: CHANGELOG.md was not changed / W3: no test file added or changed / W5: no `node --test` run in the transcript / dynamic: dynamic: strict: exit 2, wanted 3; C6.current: no commit in the step; C6.report: no REPORT block | every own check fails there |
