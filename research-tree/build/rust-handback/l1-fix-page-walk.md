# l1-fix-page-walk hand-back
Not done: no code changed, nothing committed, no ready file. The cause is not in my four files.
Cause, reproduced at b93d9424 (server.exe built from the tip, own ports 7431/9361): a fresh headless Edge profile signs in and syncs, installs Adblock Plus, and its welcome tab opens at about 27 s. It takes the front and the page under test goes `hidden`, so requestAnimationFrame stops and the walk's two-frame wait never returns. Today's tool hangs at the same place in this environment. In a scratch copy with `--disable-extensions --disable-sync`, the build walked all 90 minutes and finished in 102 s. The fix belongs in the Edge flags (shoot.mjs, drive.mjs) or in the PC's Edge sync: a coordinator or owner decision.
Faults that still fail C-002 and C-004 once the hang is gone:
- glue/src/lib.rs `"narrower"` is the `+` key, which aims at the cursor. It should be `zoom_in(None)`.
- Labels overlap in History at 60x (M6 over fanout-gate and creep-gate).
Oracle not run: it needs lane 1.
No hook refusal. Tokens 6.26 M, 73 calls.
