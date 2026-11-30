// Level 2, unit l2-checks-3 (skeleton by A-skel-checks, 2026-11-30): the page bodies of FM-15.calls and FM-29.grow judged in
// node, not by the page (M-TAUTOLOGICAL-TESTS: the glue must not grade itself), the damaged copies that prove the checks
// bite (PLAN row 2.0: "the new checks run and fail on a damaged copy"), and the level-2 part of FM-01.breakit.
//
//   FM-15.calls  the page records window.__wasmCalls (a running count of boundary calls) once per animation frame for 6 s at
//                60x; the samples come back to node and mostCallsInFrame judges them. Pass: at most 3 (FAILURE-MODES FM-15).
//   FM-29.grow   the check, not the glue, grows window.__wasm.memory by 1024 pages (64 MB) between two frames; it reads the
//                draw list after the next frame (__tool.drawList(): { nums, strings }, copied out of Wasm memory) and the draw
//                list of a fresh instance given the same data and state (__tool.freshDrawList()); sameDrawList compares
//                them here. The glue's own __tool.growTest(mb) verdict is not used.
//   damaged      damagedCopy(frontDir, kind, outDir) copies the built page (targets.json build.frontDir) to outDir (outside
//                the repository) with one injected script: 'calls' makes one extra pair of boundary calls each frame (FM-15.calls
//                must fail), 'stale' keeps one typed view across frames so the drawing goes empty after a grow (FM-29.grow
//                must fail). dropOne(sets) removes one element of the Wasm sets (FM-01.picture must fail: FM-01.breakit).
//
// The wiring (l2-checks-3): fm-more.mjs's bodies of FM-01.picture (the frozen sets of l2-baselines.mjs and missingElements of
// l2-sets.mjs), FM-15.calls and FM-29.grow call these; FM-01.breakit gains the picture break; targets.json build.wasmLayoutCmd
// and build.wasmPkg are set. No check id is dropped (FM-02).
import { pathToFileURL } from 'node:url';

/** The most boundary calls in one frame. samples: per-frame readings of window.__wasmCalls, either the running count (a
 * number) or an object { lastFrame } that already holds the frame's own count. */
export function mostCallsInFrame(samples) {
  void samples;
  return 0;
}

/** Compares two draw lists { nums, strings }: { equal, firstDiff } (firstDiff -1 when equal, else the first differing index
 * of nums, or nums.length + the index of the first differing string). NaN equals NaN; -0 and 0 differ (FM-04). */
export function sameDrawList(a, b) {
  void a; void b;
  return { equal: false, firstDiff: 0 };
}

/** The page body of FM-15.calls: { value, pass }. */
export async function fm15calls(ctx) {
  void ctx;
  return { value: '', pass: false };
}

/** The page body of FM-29.grow: { value, pass }. */
export async function fm29grow(ctx) {
  void ctx;
  return { value: '', pass: false };
}

/** A damaged copy of the built page: kind 'calls' or 'stale'; outDir must be outside the repository and empty or absent.
 * Returns { dir, injected } (injected: the file name of the script added). The original is not changed. */
export function damagedCopy(frontDir, kind, outDir) {
  void frontDir; void kind; void outDir;
  return { dir: '', injected: '' };
}

/** The Wasm sets with one element removed from the first non-empty set: { sets, dropped: "<index>: <element>" }. */
export function dropOne(sets) {
  void sets;
  return { sets: [], dropped: '' };
}

async function main(argv) {
  void argv;
  console.log('l2-page.mjs: --damage calls|stale --out <dir> (copies targets.json build.frontDir)');
  return 2;
}

if (import.meta.url === pathToFileURL(process.argv[1] || '').href) process.exit(await main(process.argv.slice(2)));
