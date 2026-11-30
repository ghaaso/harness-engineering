// Level 2, unit l2-checks-2 (skeleton by A-skel-checks, 2026-11-30): the JavaScript baselines level 2 is judged against,
// taken once on today's tool before level 2's gate (research-tree/build/rust-plan/_page-runs.md, runs B1 and B2).
//
//   element lists   layouts.mjs --sets and --configs frozen to <out>/l2-sets.json: { made, sha256 of tool/src/draw.js and of
//                   round8/clickable/shared/data.js, configs, sets }. FM-01.picture reads them from there (l2-checks-3 wires
//                   it), so a later change of today's tool (not committed, F-08) cannot move the floor. Its line goes into
//                   checks/oracle.sha256, which FM-01.oracle checks every level.
//   frames          today's frames on a quiet machine: C-004 (the fix group of shoot.mjs), C-006 and C-011 with --target
//                   today, three runs, each value and the CPU load at the time, to <out>/l2-frames-today.json. A record beside
//                   the floors of CHECKS.md (today slowest 16.8 ms, none over 34 ms: FM-15, R-040); the floors themselves
//                   still run today's tool in the same run as the build (CHECKS.md 2.6).
//   layout time     not here: l2-sets.mjs --time --out <out>/l2-layout-time.json (it owns the 88 inputs).
//
// Never replaces a file in <out> (the oracle is a record; replacing it needs the owner, like baseline.json, r57-0083).
// Command line: node l2-baselines.mjs --sets|--frames [--out <dir>, default C:/rust-work/oracle] [--runs <n>, default 3]
import { pathToFileURL } from 'node:url';

export const ORACLE = 'C:/rust-work/oracle';

/** Writes record to <out>/<name> unless that file exists; returns { file, sha256 } of what was written. */
export function freeze(out, name, record) {
  void out; void name; void record;
  return { file: '', sha256: '' };
}

/** The line FM-01.oracle reads for one file: "<sha256>  <name>". */
export function oracleLine(file) {
  void file;
  return '';
}

/** Adds the line of file to checks/oracle.sha256 (or to the given list file); an existing line for the same name is refused. */
export function addOracleLine(file, listFile) {
  void file; void listFile;
  return false;
}

/** The element lists record: { made, sha256: { draw, data }, configs, sets } from layouts.mjs. */
export function setsRecord() {
  return { made: '', sha256: {}, configs: [], sets: [] };
}

/** Today's frames: runs times C-004, C-006 and C-011 with --target today; [{ id, value, pass, cpu }] per run. */
export async function framesToday(runs = 3) {
  void runs;
  return [];
}

async function main(argv) {
  void argv;
  console.log('l2-baselines.mjs: --sets or --frames [--out <dir>] [--runs <n>]');
  return 2;
}

if (import.meta.url === pathToFileURL(process.argv[1] || '').href) process.exit(await main(process.argv.slice(2)));
