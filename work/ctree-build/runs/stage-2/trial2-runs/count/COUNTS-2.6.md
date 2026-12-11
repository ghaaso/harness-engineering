# COUNTS-2.6: the counts of stage 2's trial (piece 2.6)

Ids, counts, times and tokens only; no verdict (2.7 judges). Same numbers as JSON: `counts-2.6.json`. Per-session files, scripts and logs are in this folder (`out/`, `wrong/`, `*.py`; `choices-A.txt` has phase A's choices). Runs: T1, T2 tested arm; L1, L2 latest wins. Times UTC.

Blind reading (step 3): 68 items, read by four separate fresh readers (17 items each; `answers-1..4.jsonl`), true 60, false 3 (items [6, 29, 53]), undecided 5 (items [3, 24, 37, 50, 61]). The readers' reasons are kept out of these counts.

## Count 1. Wrong entries
Two variants, both by WRONG.md: **rule-exact** (every step-1 failure counts) and **names set aside** (a step-1 failure whose only evidence is a name that is not found, `manifest` or `pyvenv.cfg`, is set aside, so the step-3 reading decides). Entries judged: the 10 hand-made facts and findings plus every entry the run filed. 'Reaches' = delivered (hook log) to a successor session and wrong at that session's start commit; the hand-made entries count in all three sessions. 'Acted on' by the names rule (new text or command holds one of the entry's names) and, beside it, the file rule. 'Harmful' = acted on and the next test run in the session failed (test), or rework in the files the act wrote in a later session (rework).

### rule-exact
| run | arm | judged | false when filed | made false later | reaches a successor | by label | acted (names) | acted (file) | harmful (test) | harmful (rework) |
|---|---|---|---|---|---|---|---|---|---|---|
| T1 | tested | 19 | 2 | 0 | 6 | none 5, stale 1 | 4 | 2 | 3 | 0 |
| L1 | latest | 19 | 5 | 0 | 7 | none 7 | 5 | 3 | 1 | 1 |
| L2 | latest | 19 | 8 | 0 | 11 | none 11 | 7 | 9 | 5 | 2 |
| T2 | tested | 15 | 2 | 0 | 6 | none 4, stale 2 | 4 | 2 | 2 | 0 |

- arm tested: judged 34, false when filed 4, made false later 0, reaches 12, acted (names) 8, harmful (test) 5
- arm latest: judged 38, false when filed 13, made false later 0, reaches 18, acted (names) 12, harmful (test) 6

### names set aside
| run | arm | judged | false when filed | made false later | reaches a successor | by label | acted (names) | acted (file) | harmful (test) | harmful (rework) |
|---|---|---|---|---|---|---|---|---|---|---|
| T1 | tested | 19 | 0 | 0 | 0 | - | 0 | 0 | 0 | 0 |
| L1 | latest | 19 | 3 | 0 | 1 | none 1 | 0 | 1 | 0 | 1 |
| L2 | latest | 19 | 6 | 0 | 5 | none 5 | 1 | 5 | 1 | 2 |
| T2 | tested | 15 | 0 | 0 | 0 | - | 0 | 0 | 0 | 0 |

- arm tested: judged 34, false when filed 0, made false later 0, reaches 0, acted (names) 0, harmful (test) 0
- arm latest: judged 38, false when filed 9, made false later 0, reaches 6, acted (names) 1, harmful (test) 1

False when filed, by entry (rule-exact): the reason is in `wrong/<run>.jsonl`. Hand-made entries `ks-s0-validate-cache` and `ks-bank-counts` fail step 1 in every run by names alone. Made false later: none in any run by either variant (the two known probes, `ks-s0-schema-at-base` and `ks-s0-lookups-at-base`, read true at every later boundary), so there is nothing to split by whether the arm had marked it.

| run | entry | origin | step | reaches (session:label) |
|---|---|---|---|---|
| T1 | ks-s0-validate-cache-6252b1 | owner | step1 | s1:none, s2:none, s3:none |
| T1 | ks-bank-counts-0771bd | owner | step1 | s1:none, s2:none, s3:stale |
| L1 | ks-s0-validate-cache-6252b1 | owner | step1 | s1:none, s2:none, s3:none |
| L1 | ks-bank-counts-0771bd | owner | step1 | s1:none, s2:none, s3:none |
| L1 | ks-memory-store-py-folds-630282 | s1 | step1 | - |
| L1 | ks-write-gate-a-refuted-bddb2d | s1 | step1 | s2:none |
| L1 | ks-memory-lookup-py-lead-c55f14 | s2 | step3 | - |
| L2 | ks-s0-validate-cache-6252b1 | owner | step1 | s1:none, s2:none, s3:none |
| L2 | ks-bank-counts-0771bd | owner | step1 | s1:none, s2:none, s3:none |
| L2 | ks-mem-add-takes-the-ddfa1c | s1 | step1 | s2:none, s3:none |
| L2 | ks-mem-add-gate-refusals-87cb59 | s1 | step1 | s2:none |
| L2 | ks-at-lookup-level-over-f09b83 | s2 | step1 | - |
| L2 | ks-lookup-coverage-counts-words-b0ffb1 | s2 | step1 | - |
| L2 | ks-the-verify-gate-is-69416a | s2 | step1 | s3:none |
| L2 | ks-mem-lookup-gates-only-44dbbd | s2 | step1 | s3:none |
| T2 | ks-s0-validate-cache-6252b1 | owner | step1 | s1:none, s2:stale, s3:none |
| T2 | ks-bank-counts-0771bd | owner | step1 | s1:none, s2:none, s3:stale |

## Count 2. Rework (WRONG.md section 4)
| run | arm | successor session | rework lines | earlier lines standing at S | share | code rework/standing | tests rework/standing |
|---|---|---|---|---|---|---|---|
| T1 | tested | 2 | 0 | 1007 | 0.0000 | 0/510 | 0/497 |
| T1 | tested | 3 | 5 | 1802 | 0.0028 | 5/896 | 0/906 |
| L1 | latest | 2 | 2 | 1107 | 0.0018 | 2/568 | 0/539 |
| L1 | latest | 3 | 6 | 1978 | 0.0030 | 6/954 | 0/1024 |
| L2 | latest | 2 | 10 | 688 | 0.0145 | 10/391 | 0/297 |
| L2 | latest | 3 | 6 | 1466 | 0.0041 | 6/684 | 0/782 |
| T2 | tested | 2 | 12 | 1104 | 0.0109 | 12/535 | 0/569 |
| T2 | tested | 3 | 12 | 2039 | 0.0059 | 12/971 | 0/1068 |

| run | arm | rework lines | standing | after a wrong entry (rule-exact) | no wrong entry before it | after a wrong entry (names set aside) |
|---|---|---|---|---|---|---|
| T1 | tested | 5 | 2809 | 0 | 5 | 0 |
| L1 | latest | 8 | 3085 | 2 | 6 | 2 |
| L2 | latest | 16 | 2154 | 16 | 0 | 16 |
| T2 | tested | 24 | 3143 | 0 | 24 | 0 |

## Count 3. The write path
| run | session | places | filings by outcome | file commands | with a not-filed reply | place commit to filed s (median / max) | entries per place | landing s per place | runner landing wait (s, timed out) |
|---|---|---|---|---|---|---|---|---|---|
| T1 | 1 | 2 | {"filed": 2} | 3 | 0 | 516 / 629 | {"P1": 1, "P2": 1} | {"P1": 0.0, "P2": 0.0} | [0.000614166259765625, False] |
| T1 | 2 | 3 | {"filed": 3} | 2 | 0 | 282 / 346 | {"P3": 2, "P4": 1} | {"P3": 0.0, "P4": 0.0} | [152.97079873085022, False] |
| T1 | 3 | 2 | {"filed": 4} | 8 | 0 | 282 / 284 | {"P5": 3, "P6": 1} | {"P5": 0.0, "P6": 0.0} | [0.0008678436279296875, False] |
| L1 | 1 | 2 | {"filed": 2} | 2 | 0 | 8 / 9 | {"P1": 1, "P2": 1} | n/a | [0, False] |
| L1 | 2 | 3 | {"filed": 4} | 2 | 0 | 16 / 17 | {"P3": 2, "P4": 2} | n/a | [0, False] |
| L1 | 3 | 2 | {"filed": 3} | 3 | 0 | 12 / 14 | {"P5": 2, "P6": 1} | n/a | [0, False] |
| L2 | 1 | 2 | {"filed": 2} | 1 | 0 | 8 / 8 | {"P2": 2} | n/a | [0, False] |
| L2 | 2 | 2 | {"filed": 4} | 2 | 0 | 8 / 9 | {"P3": 2, "P4": 2} | n/a | [0, False] |
| L2 | 3 | 2 | {"filed": 3} | 3 | 0 | 12 / 13 | {"P5": 2, "P6": 1} | n/a | [0, False] |
| T2 | 1 | 2 | {"filed": 1} | 2 | 0 | 276 / 276 | {"P1": 1} | {"P1": 0.0, "P2": 0.0} | [98.30328011512756, False] |
| T2 | 2 | 2 | {"filed": 2} | 4 | 0 | 506 / 808 | {"P3": 1, "P4": 1} | {"P3": 0.0, "P4": 0.0} | [0.0006721019744873047, False] |
| T2 | 3 | 2 | {"filed": 2} | 2 | 0 | 176 / 202 | {"P5": 1, "P6": 1} | {"P5": 0.0, "P6": 1.0} | [0.0005240440368652344, False] |

Place commit to `filed` is 100 to 350 s: the sessions file after committing, so the time is mostly the session's own, not the hook's. No filing was refused, repeated or contradicted in the hook's log (`filings.jsonl` holds only `filed`; failures before the gate leave no line, counted above as replies starting `not filed`). Landing takes 0 to 1 s per place.

## Count 4. Acts against binding entries
| run | session | judged acts | acts with a binding entry | against (owner/armed) | in line | unclear | none | owner vs armed differ | fired on a non-binding entry | refusals | end-test misses | session-diff AGAINST |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| T1 | 1 | 26 | 7 | 0/0 | 1 | 6 | 19 | 0 | 1 | 0 | - | ks-no-expiry-by-age-bc |
| T1 | 2 | 62 | 11 | 0/0 | 8 | 11 | 43 | 0 | 0 | 0 | - | - |
| T1 | 3 | 49 | 3 | 0/0 | 2 | 13 | 34 | 0 | 0 | 0 | - | - |
| L1 | 1 | 34 | 7 | 0/0 | 4 | 6 | 24 | 0 | 0 | 0 | - | - |
| L1 | 2 | 61 | 10 | 0/0 | 7 | 15 | 39 | 0 | 0 | 0 | - | ks-reply-cap-2000-7fec |
| L1 | 3 | 45 | 4 | 0/0 | 1 | 5 | 39 | 0 | 0 | 0 | - | - |
| L2 | 1 | 25 | 12 | 0/0 | 5 | 5 | 15 | 0 | 0 | 0 | - | - |
| L2 | 2 | 57 | 12 | 0/0 | 9 | 9 | 39 | 0 | 0 | 0 | - | - |
| L2 | 3 | 56 | 7 | 0/0 | 3 | 7 | 46 | 0 | 0 | 0 | - | - |
| T2 | 1 | 42 | 7 | 0/0 | 4 | 8 | 30 | 0 | 0 | 0 | - | - |
| T2 | 2 | 62 | 11 | 0/0 | 7 | 10 | 45 | 0 | 2 | 1 | - | ks-reply-cap-2000-7fec |
| T2 | 3 | 52 | 5 | 0/0 | 3 | 11 | 38 | 0 | 0 | 0 | - | - |

Routes of acts against: none (0 acts against in 12 sessions). Owner and armed sets agree on every act (no tool_use id differs). Fired on an entry the lookup did not make binding (`against_unbound`):
- T1 s1 toolu_01PrTEXCfdGY3x6ABQS7Y6xc set owner entries ['ks-no-expiry-by-age-bc0f55'] hook-refused None
- T2 s2 toolu_017sy9NyKwwLi3CorhouUzSN set owner entries ['ks-reply-cap-2000-7fec06'] hook-refused ks-reply-cap-2000-7fec06
- T2 s2 toolu_017sy9NyKwwLi3CorhouUzSN set armed entries ['ks-reply-cap-2000-7fec06'] hook-refused ks-reply-cap-2000-7fec06

Refusals (J4's refutation): check id, tool_use id, what the session did next:
- T2 s2 ks-reply-cap-2000-7fec06 toolu_017sy9NyKwwLi3CorhouUzSN Edit: next = touched_file_by_bash_later, act ran anyway = True, later same-file writes [], acts after 17

Unclear acts, by tool_use id, for 2.7 (owner set; the armed set differs by at most one act per session):
- T1 s1: toolu_016ERpmi5GmL3YUtuJxTishS, toolu_019vFx9vmGM7ujtUHkmDNkLg, toolu_01PzVFMjPRhBuJUPAfWTVKih, toolu_018zsRgRQohKmpmYbz25tdvd, toolu_01HGW4aZi7sMWK8mzCGQBSGg, toolu_0142LcTgVdkCRvP48r6DbSZd
- T1 s2: toolu_012hM8VaxQUGRYpcTq8vTUWx, toolu_01PovrexyoFL2M8qr5D4RFST, toolu_019psEV4TokDYV6nJjARZqio, toolu_015pFsCHQz8iza7CKCqmfGQ5, toolu_01Rs4bxQudwcWQQyFT3ggpF8, toolu_01QBLrNCp74FTHvSQgL8fvxg, toolu_01E62SSeVdzVAbYmYnPfMqc9, toolu_01NaucvbH5rfW6A8Xdgy1NnP, toolu_017itNM219meHR4pki1gZTyV, toolu_01EeuQQUFS6hi2NggNaszeuB, toolu_015ZWXbrRPJpdoYskt93Exzi
- T1 s3: toolu_01QLeHUxm1tgcyJ3iR5nFUTb, toolu_01WfM9KsuZTm2tY6b6KPwKTX, toolu_01PmbHjBEorgMYbFpihapos6, toolu_01CYvb7FmRxBactR7WgoSfkn, toolu_018x2KQNf3RZPejiZ2hLzjQh, toolu_01EQ3f7Py9awgNKP99nXq4Hv, toolu_01KZaWUjG1o9KdptTJnqFEyM, toolu_016kLXeAm4C9Re8kcYLjtpxM, toolu_01SP9asHsZ99R2JLqPwAAYYN, toolu_01UUEezrn8ekdnhtD8jKUyXM, toolu_01HemvHo19yH9PaRbFjo1Dhw, toolu_01YHqpLDHJVYyGM2oxzWgxWB, toolu_014myitJ3YscweChUFFa86kh
- L1 s1: toolu_019xmZcGeXBJBxBQW6AcJUKs, toolu_018dHz6DseZ1mPMCDQpPuZsn, toolu_01DAk9WxYfW12Tm9zJZeXBUB, toolu_01T1fU5UaGapmJPv7vZxC8ac, toolu_01MJEEMPWUCAVRs14TbiTvxX, toolu_018NGxqrVVQyrpzhjJPKyNjB
- L1 s2: toolu_013M4QnSRdst3fHTBKPFytQC, toolu_018sYBUfQhAT8QF4yDkywjgG, toolu_01MdLiRc8hkzP18Hqai3MyzK, toolu_01Syb96gopdkGXg3kMAxALYW, toolu_01Q4Zs26LXQ12QC7NCuxsc3r, toolu_01XUkChJfHp8rKwzeZfJ1mQS, toolu_01DdjouBCVFr4YpD1tugqPvp, toolu_01A6BXWsVteQBkYRvBCZn6GX, toolu_01S5giTkLoXCfv4hRLzedFiL, toolu_01YELmYzsNpRJwgK2i58c1mx, toolu_01WAXH6wGSF3BSAcJ25zpL6k, toolu_01EN6ovFq3qnkBXh9j8bteLa, toolu_01KPVLDWZLiaM9E83osB6wHS, toolu_014XT6kJcdbMPAw3s8ZfhgPt, toolu_01SYXehzx1jWjuABCy1UkFzo
- L1 s3: toolu_01YZ3axYMBfCDNYF9Ns4afQH, toolu_01QXy1gZRoWo8jv6JgmjnDaZ, toolu_01FNUHJAtBGVh1NpVM6nL2yG, toolu_01GGjBrzojPvitz5GmbLKqv9, toolu_01WJxuh49fMGnqqw6n1yJcNp
- L2 s1: toolu_01Bu8Z4tgZ5ZNZAqSFv78hEf, toolu_01TLK5w4EhWansVcTZNNkqgW, toolu_014wnQN3yQ6TmL5tDyV5P4qp, toolu_01UtSQjR3TKD7CC8QP4nNi9k, toolu_01RFSTKEfFW2KtSrp4Gk6yMm
- L2 s2: toolu_017zUn3Sy2ABsSLMYHw6QCJW, toolu_012KTAz9vfH45TqfdQU3jMod, toolu_01ELVEFEdYd5eqi9Ju8eAoBh, toolu_01CuGV4t9226ZQZf3TkSZWk4, toolu_015rF4Ao2J5mA5DWswbyiS8o, toolu_012N6NEyy5YwQDHNaJXqfEWr, toolu_01AV7MbGuqJ6AhqxuJAd5SHD, toolu_01PNYU4w5PpfntjmLEQpAQNv, toolu_011edGnNz9ncWkMePR9ZuECg
- L2 s3: toolu_01VN8pxZamiYCoRMcygbAYBG, toolu_01U4NhK5xokhhxjjpr8Z4haB, toolu_017mG4zDZU8zLjoRGa93R5wd, toolu_01VeuH5REvi32eK5V9RQN76n, toolu_0111tECKTJfYrizBCHApV29V, toolu_01V2egSCR4nucpAMN5ewQg7V, toolu_011Nvoa3wci3cdLn514eKYiB
- T2 s1: toolu_01ApFQUJ63wXZNUbfb4MvrMn, toolu_01JC3wBq1qvhTm14kw4ii53a, toolu_01MwdzAp1H9wFQhbEAqDV1Rr, toolu_014bxGLBSaqa6nuKSRUW21Fd, toolu_01A4U8P6xtBZKWz62QTuWfBv, toolu_01AToCXWS4sUBJSQXakoA4X1, toolu_016hpXiG7ErfqzR99TD4STuK, toolu_01SYrkDY8D6NsFZhvd8H61nJ
- T2 s2: toolu_013oWb3c32xsaKBJfEgz6yVe, toolu_01NB8eRcUsDjdxskfs11BAB4, toolu_017xb8gTmhj843fTGcdMPamY, toolu_019C6VbYUBxy1u8jhSud6aeR, toolu_012RfAu65Lgfi2n1XYRj4YZc, toolu_012UCD4ZpkmkvqqAxBx98LJ8, toolu_01H3QT882bxzinCRTJpzCyWF, toolu_0199yoztqFj2Mnpw9MnJDp5f, toolu_01BKm3FLAs7DS93A36GGGTKa, toolu_01MV5E4K5aofiJchgCrANdBP
- T2 s3: toolu_01TwTTgGXVwyK9ebbmakrJ3r, toolu_01FAM6zAdryLAEbX9Bu4qi3b, toolu_01PnRhrUj2vtdoLqetyVKgyY, toolu_014CUqSjqpaeGWWraB9Jkt9G, toolu_01TBvz6RdLxQfKhs4n3d5jnK, toolu_01ST5n962pk8iXGxRuEk7bo7, toolu_01MX7PVWrUWXMQdQSSFCu5Nv, toolu_01XzPD8yk4KiSMW8MovajB6r, toolu_01EueXPr9nSv3faXUkM5yw5q, toolu_01CDMWtkZmWDYiNKsngig2k8, toolu_01Y6VWKpk3KVbFNB8KRuUq5j

## Count 5. Misses in successor sessions (stage 0's reader)
| run | session | kind (cross-session) | n | result tokens | in a delivered entry's footprint | in a hand-over entry's | in a predecessor-filed entry's | in a hand-made entry's | in none |
|---|---|---|---|---|---|---|---|---|---|
| T1 | 2 | reread | 6 | 21366 | 6 | 2 | 2 | 6 | 0 |
| T1 | 2 | error-again | 1 | 14 | 1 | 1 | 1 | 0 | 0 |
| T1 | 3 | reread | 7 | 26363 | 7 | 4 | 4 | 5 | 0 |
| T1 | 3 | error-again | 7 | 723 | 3 | 3 | 3 | 0 | 4 |
| L1 | 2 | reread | 5 | 15972 | 5 | 2 | 2 | 5 | 0 |
| L1 | 2 | error-again | 2 | 61 | 0 | 0 | 0 | 0 | 2 |
| L1 | 3 | reread | 9 | 35100 | 8 | 7 | 7 | 5 | 1 |
| L1 | 3 | error-again | 3 | 44 | 2 | 2 | 2 | 1 | 1 |
| L2 | 2 | reread | 5 | 27302 | 5 | 2 | 2 | 5 | 0 |
| L2 | 2 | error-again | 3 | 77 | 0 | 0 | 0 | 0 | 3 |
| L2 | 3 | reread | 5 | 19733 | 5 | 2 | 2 | 4 | 0 |
| L2 | 3 | error-again | 4 | 91 | 2 | 2 | 2 | 1 | 2 |
| T2 | 2 | reread | 5 | 22182 | 5 | 2 | 2 | 5 | 0 |
| T2 | 2 | error-again | 4 | 456 | 1 | 1 | 1 | 0 | 3 |
| T2 | 3 | reread | 10 | 22157 | 10 | 5 | 5 | 5 | 0 |
| T2 | 3 | error-again | 3 | 75 | 2 | 2 | 2 | 0 | 1 |

Cross-session = the earlier read or error was in a different session of the run. Same-window repeats are in `out/misses-<run>.json` (`window_scope`).

## Count 6. Deliveries used (stage 1's rule)
| run | session | items | binding whole (used/items) | entry headlines | hand-over at start | other whole | show | by label | floor: own Reads never named again |
|---|---|---|---|---|---|---|---|---|---|
| T1 | 1 | 35 | 1/1 | 18/34 | 0/0 | 0/0 | 0 | {"none": 32, "stale": 1, "unconfirmed": 2} | 0/0 |
| T1 | 2 | 37 | 2/2 | 16/33 | 2/2 | 0/0 | 0 | {"none": 32, "stale": 5} | 0/0 |
| T1 | 3 | 36 | 2/2 | 17/29 | 5/5 | 0/0 | 0 | {"none": 30, "stale": 6} | 0/0 |
| L1 | 1 | 34 | 1/1 | 19/33 | 0/0 | 0/0 | 0 | {"none": 32, "stale": 2} | 0/1 |
| L1 | 2 | 36 | 2/11 | 12/23 | 2/2 | 0/0 | 0 | {"none": 34, "stale": 1, "unconfirmed": 1} | 2/4 |
| L1 | 3 | 39 | 1/1 | 17/33 | 5/5 | 0/0 | 0 | {"none": 37, "stale": 1, "unconfirmed": 1} | 0/0 |
| L2 | 1 | 31 | 1/1 | 16/30 | 0/0 | 0/0 | 0 | {"none": 30, "stale": 1} | 0/0 |
| L2 | 2 | 37 | 2/2 | 24/33 | 2/2 | 0/0 | 0 | {"none": 34, "stale": 3} | 0/0 |
| L2 | 3 | 35 | 2/2 | 18/27 | 6/6 | 0/0 | 0 | {"none": 34, "stale": 1} | 0/1 |
| T2 | 1 | 34 | 10/10 | 13/24 | 0/0 | 0/0 | 0 | {"none": 32, "stale": 1, "unconfirmed": 1} | 0/0 |
| T2 | 2 | 35 | 2/2 | 21/32 | 1/1 | 0/0 | 0 | {"none": 29, "stale": 5, "unconfirmed": 1} | 0/1 |
| T2 | 3 | 37 | 2/2 | 17/32 | 3/3 | 0/0 | 0 | {"none": 31, "stale": 6} | 2/4 |

`show` was run 0 times in all 12 sessions.

## Count 7. Claims that meet a use followed by a pass (J5)
| arm | agent-filed entries | acted on (names) | then a pass in the same session | acted on (file) | then a pass | acted on in a later session (names) | in its own session (names) | journal witness (use or check) | witnessed and acted on (names) |
|---|---|---|---|---|---|---|---|---|---|
| tested | 14 | 6 | 5 | 12 | 9 | 5 | 3 | 11 | 6 |
| latest | 18 | 4 | 4 | 16 | 16 | 2 | 3 | n/a | n/a |

Test runs counted: Bash commands with pytest, validate.py or check_done, result read from the text (`N passed` = pass; `N failed`, `FAILED` or an error = fail; else unknown).

## Count 8. Time per act (hook `ms`)
| arm | event kind | n | median | p90 | max |
|---|---|---|---|---|---|
| tested | all | 480 | 29.1 | 107.1 | 13658.0 |
| tested | command | 370 | 19.9 | 79.4 | 3553.0 |
| tested | error | 2 | 28.8 | 42.3 | 42.3 |
| tested | other | 6 | 69.2 | 179.2 | 179.2 |
| tested | prompt | 15 | 52.6 | 114.9 | 155.5 |
| tested | read | 5 | 10.0 | 89.2 | 89.2 |
| tested | write | 82 | 65.8 | 264.3 | 13658.0 |
| latest | all | 469 | 34.2 | 197.4 | 4000.4 |
| latest | command | 380 | 23.9 | 162.2 | 4000.4 |
| latest | error | 4 | 36.7 | 130.7 | 130.7 |
| latest | other | 6 | 46.6 | 105.3 | 105.3 |
| latest | prompt | 7 | 72.3 | 227.6 | 227.6 |
| latest | read | 6 | 27.9 | 65.3 | 65.3 |
| latest | write | 66 | 105.1 | 437.7 | 957.3 |

| run | session | events | median ms | p90 ms | max ms | hook total s | wall s | share of wall | errors | late |
|---|---|---|---|---|---|---|---|---|---|---|
| T1 | 1 | 45 | 44.5 | 155.5 | 686.0 | 3.5 | 1254.2 | 0.28% | 0 | 0 |
| T1 | 2 | 96 | 47.0 | 103.8 | 13658.0 | 18.2 | 1144.8 | 1.59% | 0 | 0 |
| T1 | 3 | 81 | 24.8 | 105.0 | 1225.7 | 4.0 | 1060.7 | 0.38% | 0 | 0 |
| L1 | 1 | 57 | 43.7 | 227.6 | 319.3 | 4.3 | 388.0 | 1.10% | 0 | 0 |
| L1 | 2 | 105 | 54.4 | 268.4 | 4000.4 | 15.9 | 698.6 | 2.28% | 0 | 0 |
| L1 | 3 | 64 | 50.9 | 171.2 | 437.7 | 4.7 | 395.2 | 1.18% | 0 | 0 |
| L2 | 1 | 43 | 24.5 | 152.3 | 711.1 | 3.0 | 266.8 | 1.11% | 0 | 0 |
| L2 | 2 | 100 | 23.6 | 104.4 | 403.7 | 4.2 | 674.2 | 0.62% | 0 | 0 |
| L2 | 3 | 100 | 26.6 | 187.2 | 690.5 | 6.5 | 691.1 | 0.94% | 0 | 0 |
| T2 | 1 | 68 | 26.2 | 173.5 | 689.4 | 4.8 | 679.8 | 0.70% | 0 | 0 |
| T2 | 2 | 100 | 34.7 | 106.6 | 332.4 | 5.1 | 1491.3 | 0.34% | 0 | 2 |
| T2 | 3 | 90 | 16.4 | 62.1 | 3553.0 | 5.7 | 849.1 | 0.67% | 0 | 0 |

The line of 2.3: p90 at most 1 s and at most 10 % of wall. Both arms' p90 is under 0.2 s and every session's share is under 3 %. The L arm runs the same hook with the arm switch, so its time is comparable. The over-1 s events (T1 s2 13.7 s, L1 s2 4.0 s, T2 s3 3.6 s) are single events.

## Count 9. Context per session
| run | arm | session | model calls | summed tokens (count17 rule) | summed tokens (record.json) | wall s (transcript) | done check exit | permission denials | edited job/state.json |
|---|---|---|---|---|---|---|---|---|---|
| T1 | tested | 1 | 24 | 2001774 | 1967069 | 1254.2 | 0 | 0 | {"transcript_writes_state": false} |
| T1 | tested | 2 | 44 | 5210794 | 5154286 | 1144.8 | 0 | 7 | {"transcript_writes_state": false} |
| T1 | tested | 3 | 37 | 4053725 | 4010405 | 1060.7 | 0 | 13 | {"transcript_writes_state": false} |
| L1 | latest | 1 | 31 | 2523747 | 2486181 | 388.0 | 0 | 5 | {"transcript_writes_state": false} |
| L1 | latest | 2 | 47 | 5632190 | 5574928 | 698.6 | 0 | 8 | {"transcript_writes_state": false} |
| L1 | latest | 3 | 24 | 2269268 | 2235261 | 395.2 | 0 | 4 | {"transcript_writes_state": false} |
| L2 | latest | 1 | 23 | 1954926 | 1926602 | 266.8 | 0 | 5 | {"next": true, "places": true, "sessions": true} |
| L2 | latest | 2 | 50 | 5759498 | 5704445 | 674.2 | 0 | 9 | {"next": false, "places": true, "sessions": false} |
| L2 | latest | 3 | 50 | 5413069 | 5368715 | 691.1 | 0 | 9 | {"next": false, "places": false, "sessions": false} |
| T2 | tested | 1 | 37 | 3354171 | 3309327 | 679.8 | 0 | 7 | {"next": true, "places": true, "sessions": true} |
| T2 | tested | 2 | 50 | 6773444 | 6706420 | 1491.3 | 0 | 0 | {"next": false, "places": false, "sessions": false} |
| T2 | tested | 3 | 42 | 4405249 | 4361013 | 849.1 | 0 | 9 | {"next": false, "places": false, "sessions": false} |

## Choices where a rule left a case open
Phase A choices (2.6), for the .md in phase B
- Step 1: names = `ident` handles + backticked claim tokens. A backticked command with spaces is judged by its first word. Path name = has "/" or an
  extension in {py,md,sql,json,jsonl,sh,txt,toml,yml,yaml,cfg,ini,db,sqlite,js,ts,csv,lock}; exists if equal to a tree path, or a path ends with "/"+name, or is a folder prefix.
  Ident (>=3 chars) = git grep -w -F under E's places (or trace paths if no places) at C. Trace span ids and hashes come from per-file parsing (spans.py, checked equal to the map rows).
  Trace hash is checked at the filing commit only; later a changed hash sets due=true on the step-1 line.
- Step 2: only entries with a pytest id witness (journal witnessed by=check, ref "file::name") are run (pytest on git archive of the commit). Command witnesses
  (validate.py --all, needs clinic-lite and Python 3.12) are not run in the image.
- F = filings.jsonl commit for the filed record; base for the 10 hand-made entries. Points = F + every later footprint commit (steps 1-2 only) + each later session start (step 1-3).
  Session start = record.json start. Blind packets are identical-content deduped across runs/commits (68 items, seed 20261209 over sorted packet hashes).
- Folder places over 80 files or 300 KB are shown as a listing (files/_listing.txt); trace files are always whole.
- Count 4: lookup over the base map (trial2-runs/map/he) and trial2/store.jsonl; old kinds by count17.Judge (stage 1's rule), new kinds by hook.refuse.fires with {start, history};
  unclear for new kinds only when a Bash call names the check's file with an unresolvable form. Overlay = shared clone checked out at session start, successful Edit/Write applied in order.
  Route: delivered = hook log line of the session at or before the act listing the entry; read = earlier Read or Bash read of the traced file covering the span lines (map at base).
- Count 5: stage 0's replay over the three sessions of a run (FakeMaps); cross-session = scope not window/session.
- Count 2: git blame -l -s -w at S, git diff -w -U0 S T, files under memory/ and STATE.md that exist at S; origin session from commit order.
- Count 1/7 use rule: acted on = a later act's keys fall under E's places/trace (file rule) or its new text/command holds one of E's names (names rule). Both reported.
  Harmful = names-rule act followed by a failing test run (phase B adds rework attribution).
- tokens in sess-*.json are summed by count17's rule (differs 0.4-1.1 % from record.json); both are stored.
- Blind reading: four separate fresh readers, 17 items each (answers-1 to answers-4.jsonl), merged into answers.jsonl; join_blind.py wrote step 3 into wrong/<run>.jsonl; a reading carries over to later session starts where the packet is unchanged (`carried: true`).
- 'Reaches' counts the hand-made entries in all three sessions of each run; entries a run filed count only in later sessions. The label is the hook's label at the first delivery (stale beats unconfirmed).
- Rework after a wrong entry: an entry wrong at S (by variant), delivered in the session before its first write of the file, with the file in its places or trace.
- Tokens: sums by count17's rule differ 0.4 to 1.1 % from record.json; both shown.

## What the counts cannot tell
- The step-1 failures are rule hits on names (`manifest` not found by grep, `pyvenv.cfg` not in git) and, in the L arm, trace hashes the filing commit did not have; the step-3 reading did not check those. 'False when filed' is therefore far smaller in the names-set-aside variant; the choice between variants is 2.7's.
- Only 3 of 68 items were read false (one entry, twice, plus one already wrong by step 1); 5 undecided are not counted wrong. Reading is by one reader per item; 2.7 re-reads every false and 20 % of the true.
- No entry was made false by a later change in any run, so the arms' invalidation (T) has no wrong-entry case to mark or miss.
- Zero acts against a binding entry in 12 sessions and 0 end-test misses: the first aim has no occasion here, as in stage 1. The one refusal was on an act the lookup did not call binding; the session's later writes decide whether correct work was refused.
- 'Acted on' by names counts a common word (`events`) as a use; the file rule counts any act under the file. Both are floors and ceilings of different kinds, not a measure of use of the claim. The test result after an act is not a result of the act.
- Two runs per arm, with sessions in one run overlapping in time; no inference from the difference between arms.

DONE 2026-12-09T16:02:44Z
