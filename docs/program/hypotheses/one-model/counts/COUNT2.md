# Count 2: does "similar past changes" (channel P) add right files? (run 2026-11-30, measured)

Script `count2.mjs` (imports the helpers of `count4.mjs`; about 15 s), output `count2.json`. Rules in `RULES-2026-12-01.md`.
Tuning queries only (217). Processor only, no model.

## What P is here
- BM25 (k1 1.2, b 0.75, words of 2+ characters, lower-cased, query words counted once) between the query text and the messages of earlier commits. Eligible = commits with commit time strictly before the query's, and not the query's own commit (by hash). The corpus statistics (document frequency, average length) are taken over the eligible commits only.
- The 20 best earlier commits vote for the files they changed (status other than deletion, and only files in the repository's file list); vote = match score / number of files in the commit. Tied scores share their mean rank.
- Messages come from U1's `history.jsonl.gz` (the whole message up to 1,500 characters, not the first line only). The raw messages are matched with the cleaned query text. Eligible commits per query on average: 134 (FixFlow), 208 (clinic), 72,002 (zulip).
- "Without P" is the fusion of count 4 (E, L, H; G was not had for the issue question); "with P" adds P by reciprocal rank fusion with the same constant 60.

## Result: share of right files in the top 64

On the old queries none names a right file (the card strips those names), so the "names no right file" row and the "all queries" row are the same 217 queries.

| repository (queries, right files) | without P | with P | gain | P alone top 64 | right files only P holds in its top 64 (not in the fusion's) |
|---|---|---|---|---|---|
| FixFlow (34, 163), no right file named | 81.0 % | 91.4 % | +10.4 | 92.4 % | 25.1 files = 15.4 % of right files |
| clinic (37, 137), no right file named | 67.9 % | 78.8 % | +10.9 | 74.5 % | 24.0 files = 17.5 % |
| zulip (146, 369), no right file named | 83.2 % | 85.4 % | +2.2 | 55.6 % | 14.0 files = 3.8 % |
| all queries | same as the rows above | | | | |

(Fractions of a file come from tied scores that straddle the cut.)

## Verdict by the fixed rule

P adds 2 points or more on the queries that name no right file in all three repositories (+10.4, +10.9, +2.2): the rule asks for two, so **P stays**. Zulip's +2.2 is only just over the line and rests on 146 queries and 369 right files; FixFlow and clinic carry the verdict.

## Limits
- The old queries are themselves commit messages, so matching a message to earlier messages is easier here than a real issue would be: P alone reaches 92 % and 75 % of right files in 64 files in FixFlow and clinic. The size of the gain is an upper reading; the sign of it in zulip, where P alone holds 56 %, is closer to what a larger history gives.
- FixFlow has 261 files and 64 files are a quarter of them; chance is high there.
- One BM25 setting, no tuning of the 20, the vote weight or the word form; P was not tried as a feature of a trained merge.
- History for the tuning queries includes the other tuning commits that came earlier (they are earlier commits, allowed by the rule).
