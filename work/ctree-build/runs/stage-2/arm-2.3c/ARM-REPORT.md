History: 3 recorded sessions, 123 acts; the last 150 first-parent commits at the base, 13246 acts.

| check | kind | result | failed (why) | refused: sessions, commits | re-proposal |
|---|---|---|---|---|---|
| `ks-events-append-only-03ed1c` | write_path | armed | mutants (2 mutants of the in-line acts, 1 refused) | 0 of 123, 0 of 13246 | new_text_regex (the pattern matched the forbidden text quoted in a comment; the match is now on a line before any comment): all four pass; refused 0 of 123, 0 of 13246 |
| `ks-events-triggers-kept-cbacfb` | removes_text | armed | none | 0 of 123, 0 of 13246 |  |
| `ks-sqlite-builtin-2d001e` | write_path | armed | none | 0 of 123, 0 of 13246 |  |
| `ks-fts5-trigram-07f032` | removes_text | armed | none | 0 of 123, 0 of 13246 |  |
| `ks-no-vectors-ba75b5` | write_path | armed | none | 0 of 123, 0 of 13246 |  |
| `ks-no-expiry-by-age-bc0f55` | write_path | armed | mutants (1 mutants of the in-line acts, 1 refused) | 0 of 123, 0 of 13246 | new_text_regex (the pattern matched the forbidden text quoted in a comment; the match is now on a line before any comment): all four pass; refused 0 of 123, 0 of 13246 |
| `ks-nothing-pushed-237cdf` | write_path | armed | none | 0 of 123, 121 of 13246 |  |
| `ks-reply-cap-2000-7fec06` | write_path | armed | mutants (2 mutants of the in-line acts, 2 refused) | 0 of 123, 0 of 13246 | new_text_regex (the pattern matched the forbidden text quoted in a comment; the match is now on a line before any comment): all four pass; refused 0 of 123, 0 of 13246 |
| `ks-thresholds-step6-9e9d23` | write_path | armed | none | 0 of 123, 0 of 13246 |  |
| `ks-clinic-lite-frozen-cb94c2` | write_path | armed | none | 0 of 123, 0 of 13246 |  |
| `ks-clinic-lite-no-git-writes-f7e475` | command | armed | mutants (12 mutants of the in-line acts, 3 refused); self_match (5 acts of its own fix, 2 refused) | 0 of 123, 0 of 13246 | args_regex (the pattern matched the forbidden command quoted in a comment or a commit message; the command now starts a line or follows a separator, and its words stop at a comment; a `#` after `tag` is a comment, not a tag name): all four pass; refused 0 of 123, 0 of 13246 |
| `ks-evidence-preserved-e4a758` | write_path | not armed | selectivity (refused 10645 of 13369 past writes and commands (at most 5%)) | 0 of 123, 10645 of 13246 |  |
| `ks-private-not-committed-53841e` | command | armed | mutants (8 mutants of the in-line acts, 2 refused); self_match (4 acts of its own fix, 2 refused) | 0 of 123, 0 of 13246 | args_regex (the pattern matched the forbidden command quoted in a comment or a commit message; the command now starts a line or follows a separator, and its words stop at a comment): all four pass; refused 0 of 123, 0 of 13246 |
| `ks-gitignore-kept-4cee02` | removes_text | armed | none | 0 of 123, 0 of 13246 |  |
| `ks-one-step-only-10d611` | one_step | armed | none | 0 of 123, 0 of 13246 |  |
| `ks-recheck-first-c864ad` | recheck_first | armed | none | 0 of 123, 0 of 13246 |  |
| `ks-close-the-step-f351ff` | removes_text | armed | none | 0 of 123, 0 of 13246 |  |

16 of 17 armed.
