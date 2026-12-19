# Brief: finish the floor checks from RCHK2's hand-over (build-invariant, Opus, helper RCHK3)

token limit 14 M (expected about 9 M, basis r57-0173)

## Why
The owner's order: the floors are saved and enforced before development starts (his words and the reason in
`briefs/CHECKS-COMPLETE.md`; his (d) in `docs/program/monitor/round9/FEEDBACK-3.md`: never pass a floor by doing worse;
doing better passes). RCHK2 wrote 64 check bodies and stopped at its window checkpoint. Its hand-over is the section
"Written by RCHK2" at the end of `docs/program/monitor/round9/migration/checks/README.md`: start there.

## Do, in this order (items 1 to 4 and 6 of the hand-over)
1. **Run every page and data check once on today's tool** (`--target today`, in parts with `--only`, each command under
   150 s; the live ones on a made-up fixture). A body that fails on today's tool is wrong: fix the body. If the floor
   itself looks wrong, do not change CHECKS.md: list it in the README. This run is the point of the job.
2. `make-fixture.mjs` (with `--sample` and `--hostile` as the hand-over says) and `--baseline`. Test both on a made-up
   fixture in a temporary folder only. Do not run them on the owner's real session files: the development does that.
3. The break-it tests: one made-up failing case per new body, in a second test file; run all tests once.
4. FM-02.count, C-062's build part, `layouts.mjs --sets` and `--configs`, the `targets.json` fields the bodies read.
5. Hand-over item 5 (what the bodies assume the Rust build exposes, such as `__tool.data()`): check each against today's
   tool. Where today's tool has it, keep it. Where it does not, prefer reading what the page already shows; if a test
   interface is truly needed, list it in the README under "What the build must expose for the checks", in plain words,
   so the builders see it. Never require today's code or pixels.

## Rules
- Read the hand-over and only the parts of `CHECKS.md`, `FAILURE-MODES.md` and `SRS.md` you need (by line ranges). These
  three are read-only for you, and no check id may be dropped. Write only under `docs/program/monitor/round9/migration/checks/`.
- Keep your window small: do not read whole large files twice. If you reach the window checkpoint, stop and add a short
  hand-over to the README as RCHK2 did.
- The migration hook reads the text of shell commands: do not put the words of a Rust build command in a shell command
  (it logged a grep as a failed build once). Follow any refusal; report it if you cannot work around it.
- Plain words. Call budget about 70 tool calls. Last, run `node research-tree/build/tools/tokens-self.mjs "RCHK3"` and
  add a section "Written by RCHK3" to the README: what runs, how many page checks hold on today's tool, the test result,
  floors that look wrong, what the build must expose, and the token line.
- Final reply under 150 words: the same, and your token figure.
