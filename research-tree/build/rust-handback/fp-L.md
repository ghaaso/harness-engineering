# fp-L hand-back (step 5.0)

**Done, commit 8f6b9313 in the copy:** the build's page checks cannot go on lanes 2 to 4. main.rs fixes the one-copy port 7449, and on 30 Nov headless Edge did not match the window. So lanes on the build run only the cargo checks, on lane 2, while lane 1 runs C-044 (memory). Lane 1 then waits for them. No side lane if a tested file is in cargo's target folder. Gain: about 4 of 45 min, not 20. Getting to 25 min needs several copies allowed in main.rs and C-044's two sides at once, both outside fp-L.

**Tests:** lanes.test.mjs 7/7, run.test.mjs 11/11. On the real queue, the 7 cargo checks ran on lane 2 beside C-044 (234 s).

**Not done:** the level-2 proof. A copy of the program (pid 28036, port 7533) holds 7449. I left it running, so no build page check can start.

**Refusals:** unit gate U3 on a write to the scratchpad.

**Tokens:** 4.22 M, 41 calls.
