# fp-M6 (C-092): NOT landed, no commit, no ready file

Cause as cut is wrong. In the served page a session box has data-k = s:<id> (cards.rs 1005) but data-a = s:<tag>
(cards.rs 1016); the check keys boxes and line ends by data-a (fp-page.mjs 9, 15, 35). lines.rs session_key (s:<tag>)
already matches data-a. My first repair (key by id; new test and break-it passed) would break that match, so I reverted
it (patch kept: scratchpad p/fp-M6-key-by-id.patch).
Real cause: in replay the page draws no line at all (DOM dump: no data-from); every replay box reads "not known: the
data did not carry it" (starter), also with --repo on the real repository. Starters reach replay sessions only from the
reader's facts (glue lib.rs 668-695), not lines.rs. Needs a row on replay data / reader / glue.
Open: my copy's checks/drive.mjs holds a port patch (7461/9361), hook refused my revert: `git checkout` it there.
A session-tool.exe on --port 7471 (mine) may still run: stop it. Tokens 6.4 M (over the 4.5 M stop line).
