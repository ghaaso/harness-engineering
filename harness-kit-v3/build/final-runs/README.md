# Kit v3 final test: raw run data

The data behind `../REPORT.md` (tag `final`, 10 Dec 2026), sent on Bilal's ask of 11 Dec. Fact times are milliseconds
since 1970 (UTC); the times below are the Mac's local time, PKT (UTC+5).

## Folders

| folder | job | kit lane (tag) | kit ran (first to last fact) | head and strong model | stock transcript |
|---|---|---|---|---|---|
| `f1-r1` | f1 (Fomi) | `j13` | 17:28–20:47 | Fable 5.2 | `542ff8fd…` |
| `f2-r1` | f2 (Fomi) | `jf2` | 19:22–22:03 | Fable 5.2 | `eb546a80…` |
| `f3-r1` | f3 (Fomi) | `jsm` | 19:22–19:30 | Fable 5.2 | `49def831…` |
| `t1-r1` | t1 (go-toml) | `jsm` | 19:31–19:49 | Fable 5.2 | `566018ec…` |
| `e1-r1` | e1 (expr) | `jsm` | 20:16–20:43 | Fable 5.2 | `524ad5c5…` |
| `e1-r2` | e1 (expr) | `jsm2` | 20:50–21:14 | Opus 5.5 | `3ae02c4b…` |
| `f3-r2` | f3 (Fomi) | `jsm2` | 21:15–21:20 | Opus 5.5 | `ed7fbd6a…` |
| `t1-r2` | t1 (go-toml) | `jsm2` | 21:21–21:32 | Opus 5.5 | `1e0180d6…` |

- `kit/`: the kit's run folder (`runs/<lane>-r1/<job>` on the Mac).
- `stock/`: the stock session's stream (`<ms>\t<json>` lines) and the transcript Claude Code saved for it.
- `judge/`: the held-out test output for both arms (public jobs only).
- `rows/`: each lane's rows and schedule, and the merged `final` rows (`merge_final.py` relabelled each lane's run 1 as
  run 1 or 2).
- `build/`: the configs and the source difference (below).
- `MACHINE.md`: the machine during the runs.

Every lane ran its pairs one after another; the stock session of a pair ran at the same time as its kit run.

## Build and config

- One binary started all 8 pairs: `~/kit3-work/bin/kit3-pair14`, sha256
  `e72fb11072c04921ee3253f32ba5007ae58ac24906a22d896672a09d684ea709`, built 17:28:24 from the working tree.
- Its source is commit `aba7737c` except `pipe3.rs`, where `aba7737c` adds the item 52 fix:
  `build/pipe3-as-run-vs-aba7737c.diff`. No other source file changed after the build.
- Lanes j13, jf2 and jsm read `build/config-j13-jf2-jsm.json` (`config.json` from 17:28:38 to 20:49:38).
- Lane jsm2 read `build/config-jsm2.json`: the same, with the head and the strong model on Opus 5.5 (decision
  `3-no-fable`).
- Commands: `kit3-pair14 pair --config build/config.json run --tag j13`; `… --tag jf2 --jobs f2 --runs 1`;
  `… --tag jsm --jobs e1,f3,t1 --runs 2`; `… --tag jsm2 --jobs e1,f3,t1 --runs 1`.
- Stock arm: Claude Code CLI 2.1.328 on `claude-opus-5-5`; its settings are decision `3-stock` in the config.

## What was changed

- **e1 and t1** (public projects): every file is as it was, except the account email Claude Code writes into each stock
  transcript, replaced by `<email removed>` (3 times in each of the 4 transcripts).
- **f1, f2 and f3** (Fomi, private): prompt and response text is removed. Every number, time, id, model, place, round,
  try and pass/fail is kept.
  - In `facts.jsonl`, `row.json` and `rows/`, these fields read `<removed: N chars>`: `how`, `template_need`,
    `look.brief`, `template.problems`, every check `tail`, `judge.heldout_unbuilt_text`, `judge.whole_brief` and the
    stock `answer`. Each `places_left` reason keeps its first line.
  - In streams and transcripts every string is replaced the same way, except ids, types, models, roles, tool names,
    stop reasons, statuses and timestamps.
  - A run's request streams are joined into `kit/streams-text-removed.jsonl.gz`, one line per stream line
    (`file`, `ms`, `line`). It is gzipped because f1's is 83 MB.
  - Left out here, and in the zip Eashah sends directly: the original streams, the plans (`template-*.txt`),
    `HANDBACK.md`, the held-out test output, and one saved tool output of f1's stock session.
- The `.err` file beside each request stream is empty in all 8 runs (7,269 files), so none was copied.

## Reading the kit facts

- One JSON fact per line. `t` is when the fact was written.
- `request` facts (roles scan, head, write, look, second start):
  - `request.name` reads `g<round>-w<worker>-p<place>-t<try>-v<variant>`.
  - `request.model` and `request.usage` (input, cache_write, cache_read, output).
  - `request.ms` is the whole request; `request.begun_ms` is the time to the first token; `charge` is in points.
- A write's program check is its `look` (`passed`, `failed`, `ms`, `steps` with their ms).
  - The fact is written after the check, so the check ends at about `t` and starts at about `t − look.ms`.
  - The request ends at about the check's start, and starts at about that end minus `request.ms`.
  - For the other roles the request ends at about `t`.
  - Exact times are in the streams: the number before the tab on each line.
- Rounds:
  - `generation` is written as a round starts and lists its places.
  - Then come `levels`, `snapshot` (the stub build: `ms`, `stubbed`) and `whole check` (`record.t0`, `record.t1`,
    steps with ms, `passed`).
  - When a whole check fails: `split`, `split named nothing`, `open place`, `open stub`.
- The plan of a round: the `template` fact (counts), and `template-g<round>-a<try>.txt` for the public jobs.

## Reading the stock side

- Tokens: the row's `usage` and `models`, and each assistant message's `usage` in the transcript.
- Tool steps and their times: the transcript (a `timestamp` per message) and the stream (ms per line).
- Size of the final diff: `judge.lines_changed` in the rows.

## Not recorded

- Kit requests keep no Claude Code transcript (`--no-session-persistence`); their stream is the whole record.
- A request's start time is not a field. It can be worked out as above, or read from its stream.
- Which change a model look (role `look`) read: its `place` is empty, and its name holds only a counter.
- Which passing variant was kept is not recorded per request. Per run, `row.json` has `places_accepted` and
  `places_left`.
- Place sizes were not recorded. `request.request.chars` is the length of the written answer.
- Tokens per stock tool step: none; there are only tokens per message.
- Machine load was not sampled on a schedule (see `MACHINE.md`).
- Left out as not results: j13's start of its f2 pair (stopped at 20:48:59) and jsm's t1 run 2 (stopped at 20:50,
  run again as jsm2).
