# Kit v3, stage 3-P: platform facts 1, 2, 4 and 5 (section 11)

Written by `kit3 probe facts` from the rows in `probe/*.jsonl`. Every figure is a first API call's usage as the stream reported it (input, cache write, cache read), or a time measured by the program. How each was asked: `config.json` decisions `3-worker-form`, `3-fact2-forms`, `3-fact1-forms`, `3-fact4-widths`, `3-fact5`.

## Fact 2: the fixed load of the leanest worker (D111)

| model | system prompt | round | input | cache write | cache read | load | output |
|---|---|---|---|---|---|---|---|
| claude-haiku-5-5 | default | 1 | 2 | 4329 | 649 | 4980 | 4 |
| claude-haiku-5-5 | default | 2 | 2 | 0 | 4978 | 4980 | 4 |
| claude-haiku-5-5 | minimal | 1 | 2 | 2606 | 0 | 2608 | 4 |
| claude-haiku-5-5 | minimal | 2 | 2 | 0 | 2606 | 2608 | 4 |
| claude-sonnet-5-5 | default | 1 | 2 | 3505 | 649 | 4156 | 4 |
| claude-sonnet-5-5 | default | 2 | 2 | 0 | 4154 | 4156 | 4 |
| claude-sonnet-5-5 | minimal | 1 | 2 | 2585 | 0 | 2587 | 4 |
| claude-sonnet-5-5 | minimal | 2 | 2 | 0 | 2585 | 2587 | 4 |

## Fact 1: a shared list read from the cache at the first request (D112)

A later worker reads the list when its first call writes less than a tenth of what the first worker's first call wrote (`3-fact1-forms`). Worker 0 is the fork form's loader.

| model | form | worker | held | cache write | cache read | input | reads the list |
|---|---|---|---|---|---|---|---|
| claude-haiku-5-5 | system-hold | 1 | false | 41166 | 0 | 2 | (writes it) |
| claude-haiku-5-5 | system-hold | 2 | true | 2549 | 38617 | 2 | yes |
| claude-haiku-5-5 | system-hold | 3 | true | 2549 | 38617 | 2 | yes |
| claude-haiku-5-5 | system-hold | 4 | true | 2549 | 38617 | 2 | yes |
| claude-haiku-5-5 | system-all | 1 | false | 41169 | 0 | 2 | (writes it) |
| claude-haiku-5-5 | system-all | 2 | false | 41169 | 0 | 2 | no |
| claude-haiku-5-5 | system-all | 3 | false | 41169 | 0 | 2 | no |
| claude-haiku-5-5 | system-all | 4 | false | 41169 | 0 | 2 | no |
| claude-haiku-5-5 | message-hold | 1 | false | 41168 | 0 | 2 | (writes it) |
| claude-haiku-5-5 | message-hold | 2 | true | 41168 | 0 | 2 | no |
| claude-haiku-5-5 | message-hold | 3 | true | 41168 | 0 | 2 | no |
| claude-haiku-5-5 | message-hold | 4 | true | 41168 | 0 | 2 | no |
| claude-haiku-5-5 | blocks-hold | 1 | false | 41165 | 0 | 2 | (writes it) |
| claude-haiku-5-5 | blocks-hold | 2 | true | 41165 | 0 | 2 | no |
| claude-haiku-5-5 | blocks-hold | 3 | true | 41165 | 0 | 2 | no |
| claude-haiku-5-5 | blocks-hold | 4 | true | 41165 | 0 | 2 | no |
| claude-haiku-5-5 | fork | 0 | false | 41161 | 0 | 2 | (writes it) |
| claude-haiku-5-5 | fork | 1 | false | 410 | 40800 | 2 | yes |
| claude-haiku-5-5 | fork | 2 | false | 410 | 40800 | 2 | yes |
| claude-haiku-5-5 | fork | 3 | false | 410 | 40800 | 2 | yes |
| claude-haiku-5-5 | fork | 4 | false | 410 | 40800 | 2 | yes |
| claude-sonnet-5-5 | system-hold | 1 | false | 41148 | 0 | 2 | (writes it) |
| claude-sonnet-5-5 | system-hold | 2 | true | 2528 | 38620 | 2 | yes |
| claude-sonnet-5-5 | system-hold | 3 | true | 2528 | 38620 | 2 | yes |
| claude-sonnet-5-5 | system-hold | 4 | true | 2528 | 38620 | 2 | yes |
| claude-sonnet-5-5 | system-all | 1 | false | 41148 | 0 | 2 | (writes it) |
| claude-sonnet-5-5 | system-all | 2 | false | 41148 | 0 | 2 | no |
| claude-sonnet-5-5 | system-all | 3 | false | 41148 | 0 | 2 | no |
| claude-sonnet-5-5 | system-all | 4 | false | 41148 | 0 | 2 | no |
| claude-sonnet-5-5 | message-hold | 1 | false | 41146 | 0 | 2 | (writes it) |
| claude-sonnet-5-5 | message-hold | 2 | true | 41146 | 0 | 2 | no |
| claude-sonnet-5-5 | message-hold | 3 | true | 41146 | 0 | 2 | no |
| claude-sonnet-5-5 | message-hold | 4 | true | 41146 | 0 | 2 | no |
| claude-sonnet-5-5 | blocks-hold | 1 | false | 41147 | 0 | 2 | (writes it) |
| claude-sonnet-5-5 | blocks-hold | 2 | true | 41147 | 0 | 2 | no |
| claude-sonnet-5-5 | blocks-hold | 3 | true | 41147 | 0 | 2 | no |
| claude-sonnet-5-5 | blocks-hold | 4 | true | 41147 | 0 | 2 | no |
| claude-sonnet-5-5 | fork | 0 | false | 41138 | 0 | 2 | (writes it) |
| claude-sonnet-5-5 | fork | 1 | false | 364 | 40798 | 4 | yes |
| claude-sonnet-5-5 | fork | 2 | false | 364 | 40798 | 4 | yes |
| claude-sonnet-5-5 | fork | 3 | false | 364 | 40798 | 4 | yes |
| claude-sonnet-5-5 | fork | 4 | false | 364 | 40798 | 4 | yes |

Per form:

- claude-haiku-5-5 system-hold: 3 of 3 later workers read the list
- claude-haiku-5-5 system-all: 0 of 3 later workers read the list
- claude-haiku-5-5 message-hold: 0 of 3 later workers read the list
- claude-haiku-5-5 blocks-hold: 0 of 3 later workers read the list
- claude-haiku-5-5 fork: 4 of 4 later workers read the list
- claude-sonnet-5-5 system-hold: 3 of 3 later workers read the list
- claude-sonnet-5-5 system-all: 0 of 3 later workers read the list
- claude-sonnet-5-5 message-hold: 0 of 3 later workers read the list
- claude-sonnet-5-5 blocks-hold: 0 of 3 later workers read the list
- claude-sonnet-5-5 fork: 4 of 4 later workers read the list

## Fact 4: workers at once, and what refuses them (D120)

| width | started | answered | refused | start median ms | start max ms | answer median ms | answer max ms |
|---|---|---|---|---|---|---|---|
| 1 | 1 | 1 | 0 | 1398 | 1398 | 2806 | 2806 |
| 2 | 2 | 2 | 0 | 1382 | 1382 | 2608 | 2608 |
| 4 | 4 | 4 | 0 | 2286 | 2289 | 3687 | 3792 |
| 8 | 8 | 8 | 0 | 3238 | 3253 | 4850 | 4949 |
| 16 | 16 | 16 | 0 | 4579 | 4964 | 6362 | 6658 |
| 32 | 32 | 32 | 0 | 5857 | 6781 | 8107 | 8529 |

## Fact 5: whether a program can read the meter (D120)

Every request's stream carried these readings (`rate_limit_event`); the time is when the line arrived. How late a reading is needs a known workload alone: stage 3-P3.

| time | part | weekly | five-hour | status |
|---|---|---|---|---|
| 2026-12-09T17:16:09.449Z | meter | 0.27 | 0.2 | allowed_warning |
| 2026-12-09T17:16:39.810Z | meter | 0.27 | 0.2 | allowed_warning |
| 2026-12-09T17:17:59.115Z | meter | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:16:12.667Z | load | 0.27 | 0.2 | allowed_warning |
| 2026-12-09T17:16:15.851Z | load | 0.27 | 0.2 | allowed_warning |
| 2026-12-09T17:16:19.209Z | load | 0.27 | 0.2 | allowed_warning |
| 2026-12-09T17:16:22.858Z | load | 0.27 | 0.2 | allowed_warning |
| 2026-12-09T17:16:26.139Z | load | 0.27 | 0.2 | allowed_warning |
| 2026-12-09T17:16:29.330Z | load | 0.27 | 0.2 | allowed_warning |
| 2026-12-09T17:16:32.399Z | load | 0.27 | 0.2 | allowed_warning |
| 2026-12-09T17:16:35.816Z | load | 0.27 | 0.2 | allowed_warning |
| 2026-12-09T17:16:43.228Z | prefix | 0.27 | 0.2 | allowed_warning |
| 2026-12-09T17:16:47.224Z | prefix | 0.27 | 0.2 | allowed_warning |
| 2026-12-09T17:16:47.373Z | prefix | 0.27 | 0.21 | allowed_warning |
| 2026-12-09T17:16:47.308Z | prefix | 0.27 | 0.21 | allowed_warning |
| 2026-12-09T17:16:52.823Z | prefix | 0.27 | 0.21 | allowed_warning |
| 2026-12-09T17:16:52.821Z | prefix | 0.27 | 0.21 | allowed_warning |
| 2026-12-09T17:16:52.657Z | prefix | 0.27 | 0.21 | allowed_warning |
| 2026-12-09T17:16:52.708Z | prefix | 0.27 | 0.21 | allowed_warning |
| 2026-12-09T17:16:57.649Z | prefix | 0.27 | 0.21 | allowed_warning |
| 2026-12-09T17:17:01.703Z | prefix | 0.27 | 0.21 | allowed_warning |
| 2026-12-09T17:17:01.861Z | prefix | 0.27 | 0.21 | allowed_warning |
| 2026-12-09T17:17:01.791Z | prefix | 0.27 | 0.21 | allowed_warning |
| 2026-12-09T17:17:06.285Z | prefix | 0.27 | 0.21 | allowed_warning |
| 2026-12-09T17:17:12.141Z | prefix | 0.27 | 0.21 | allowed_warning |
| 2026-12-09T17:17:12.330Z | prefix | 0.27 | 0.21 | allowed_warning |
| 2026-12-09T17:17:11.978Z | prefix | 0.27 | 0.21 | allowed_warning |
| 2026-12-09T17:17:16.414Z | prefix | 0.27 | 0.21 | allowed_warning |
| 2026-12-09T17:17:21.181Z | prefix | 0.27 | 0.21 | allowed_warning |
| 2026-12-09T17:17:21.440Z | prefix | 0.27 | 0.21 | allowed_warning |
| 2026-12-09T17:17:21.365Z | prefix | 0.27 | 0.21 | allowed_warning |
| 2026-12-09T17:17:22.133Z | prefix | 0.27 | 0.21 | allowed_warning |
| 2026-12-09T17:17:25.841Z | prefix | 0.27 | 0.21 | allowed_warning |
| 2026-12-09T17:17:28.304Z | prefix | 0.27 | 0.22 | allowed_warning |
| 2026-12-09T17:17:28.272Z | prefix | 0.27 | 0.21 | allowed_warning |
| 2026-12-09T17:17:28.296Z | prefix | 0.27 | 0.22 | allowed_warning |
| 2026-12-09T17:17:33.001Z | prefix | 0.27 | 0.22 | allowed_warning |
| 2026-12-09T17:17:33.071Z | prefix | 0.27 | 0.22 | allowed_warning |
| 2026-12-09T17:17:32.936Z | prefix | 0.27 | 0.22 | allowed_warning |
| 2026-12-09T17:17:32.934Z | prefix | 0.27 | 0.22 | allowed_warning |
| 2026-12-09T17:17:37.135Z | prefix | 0.27 | 0.23 | allowed_warning |
| 2026-12-09T17:17:39.187Z | prefix | 0.27 | 0.23 | allowed_warning |
| 2026-12-09T17:17:39.472Z | prefix | 0.27 | 0.23 | allowed_warning |
| 2026-12-09T17:17:39.458Z | prefix | 0.27 | 0.23 | allowed_warning |
| 2026-12-09T17:17:44.138Z | prefix | 0.27 | 0.24 | allowed_warning |
| 2026-12-09T17:17:46.938Z | prefix | 0.27 | 0.25 | allowed_warning |
| 2026-12-09T17:17:46.942Z | prefix | 0.27 | 0.24 | allowed_warning |
| 2026-12-09T17:17:47.009Z | prefix | 0.27 | 0.25 | allowed_warning |
| 2026-12-09T17:17:51.000Z | prefix | 0.27 | 0.25 | allowed_warning |
| 2026-12-09T17:17:54.997Z | prefix | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:17:55.333Z | prefix | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:17:54.709Z | prefix | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:17:54.773Z | prefix | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:02.883Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:06.433Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:06.427Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:11.095Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:11.247Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:11.139Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:11.026Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:16.926Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:17.053Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:16.681Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:16.588Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:16.858Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:16.788Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:16.982Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:17.000Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:24.356Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:24.166Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:24.454Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:24.287Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:24.329Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:24.549Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:24.189Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:24.126Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:24.028Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:24.210Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:24.247Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:23.985Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:24.585Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:24.400Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:24.161Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:24.421Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:32.949Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:33.679Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:33.069Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:33.675Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:33.186Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:32.926Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:33.941Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:33.810Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:33.106Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:32.893Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:33.717Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:32.910Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:33.383Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:33.466Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:32.984Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:33.795Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:33.750Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:33.947Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:33.004Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:33.193Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:33.744Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:33.935Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:33.389Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:33.010Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:33.126Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:33.000Z | width | 0.27 | 0.26 | allowed_warning |
| 2026-12-09T17:18:33.674Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:33.818Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:33.659Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:34.029Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:33.810Z | width | 0.27 | 0.27 | allowed_warning |
| 2026-12-09T17:18:33.463Z | width | 0.27 | 0.27 | allowed_warning |

Tokens spent by the probe (every row, all four kinds): 1939647 of the cap 3000000 (`3-cap-P`). Share of the cap: 0.647.

## Correction, 10 Dec (fact 2)

Every probe above ran in a folder under the home folder (`~/kit3-work/probe-cwd`). The CLI reads `CLAUDE.md`,
`.claude/CLAUDE.md` and `.claude/rules` in every folder above its working folder, so each probe also carried the
person's own `~/.claude/CLAUDE.md` and rules, about 1,800 tokens (`NOTES.md` item 12, `3-cwd`). Measured 10 Dec with
Haiku and the worker's form (minimal system prompt, no tools): 2,972 input tokens from a folder under the home folder,
1,175 from `/private/tmp`, both for the same short question. So the leanest worker's fixed load is about 1,000–1,200
tokens, not about 2,600. Fact 1's cache findings do not change (the extra text sat in front of every request alike).
