# A-lanes hand-back (step 2.0)

**Proof failed for build lanes.** On lane 3, C-025 passed (build's server, headless Edge: 4 arrows). In the program's own window it failed (6). Only one copy of the program can run (port 7449).

**Done** (checks/run.mjs, drive.mjs):
- Edge and server ports come from the lane-page slot (capacity 4). Slot 1 keeps 7419/9341; the others use free ports, never 9342.
- `--lanes n`: lanes run side by side, then frame/timing, fix and non-page checks alone on lane 1.
- With the build as target, every check stays on lane 1 (refused elsewhere). Only `--target today` gets the speed-up.

**Tests:** today on 4 lanes: 4/4 hold; refusals hold. The one-lane build run crashed (undici assert, a check-body fault); live checks show no data on both.

**Not done:** today proof; C-011 frame flake.

**Refusals:** two taskkills of my own runs.

**Tokens:** 10.25 M, over the 6.5 M limit.
