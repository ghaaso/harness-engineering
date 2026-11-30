// Level 2, unit l2-checks-1 (skeleton by A-skel-checks, 2026-11-30): the element sets of the picture, from the JavaScript
// layout and from the Rust layout through WebAssembly, for FM-01.picture and the level-2 half of C-020; and the layout time
// over the 88 layouts on both sides (a record beside FM-15, not a floor: SRS has none).
//
// FM-01 rule: the expected sets come from the old JavaScript run (layouts.mjs --sets, frozen by l2-baselines.mjs), never from
// the new code. So the Wasm side is judged from what it draws: its flat draw list is decoded here into ops, and the ops are
// turned into element strings by the same rules as setOf() of layouts.mjs. The Rust crate never prints element strings itself.
//
// The ops (the one shape both sides are reduced to):
//   { op: 'node', key }                       a session, hook, file or fold box ("node <key>")
//   { op: 'mark', key, ev }                   an event mark inside a node, ev = "<kind>|<tag>" ("mark <ev>")
//   { op: 'text', key, text }                 a text; key is the node it sits in, or '' for the over layer ("label <text>",
//                                             and "fold <key> <n>" for "+N", "+N earlier", or the first number of a fold node)
//   { op: 'line', stroke, dash, arrow }       a path, line or polyline of the lines or over layer ("line <stroke>|<dash or
//                                             solid>|<arrow or plain> <i>", the i-th of its class)
//
// What the unit writes into the bodies below, and nothing else in checks/ (the wiring into fm-more.mjs is l2-checks-3's):
//   layoutInputs()   the data and the 88 configurations exactly as layouts.mjs builds them (its lines 13-30 and the config
//                    loop), so the same cfg goes to layoutPicture() of tool/src/draw.js and to the Wasm module
//   opsOfJsLayout(r) the ops of one JavaScript layout result (r.nodes[].k and .html, r.lines, r.over)
//   opsOfDrawList(v) the ops of one Wasm draw list, v = the views the glue makes (FM-29: fresh from memory.buffer each call);
//                    the format is the picture crate's (crates/picture/src/layout, the flat draw list of PLAN row 2.1)
//   elementsOfOps    setOf()'s rules on ops; missingElements: the parity judgement (more on the Wasm side passes)
//   wasmLayouts      loads the page's own Wasm build in node (initSync with the .wasm bytes; the glue's build, not a second
//                    one) and runs the 88 configurations through the same exports the glue calls (one update, one frame)
//   cleanOf          C-020 at level 2: none throws, no NaN or undefined, none wider than its width + 4
//   timeLayouts      median and slowest of five runs per configuration and over all 88, for any layout function
//
// Command line (targets.json build.wasmLayoutCmd = node <this file> --pkg <dir of the Wasm build>):
//   --pkg <dir>            reads {how, configs} of layouts.mjs --configs on stdin, prints one JSON array: the element set of
//                          each configuration in the same order (what FM-01.picture of fm-more.mjs parses)
//   --pkg <dir> --clean    prints "<clean> of <all> layouts ran clean", exit 1 when one is not (C-020, level 2)
//   --time [--pkg <dir>]   prints {js, wasm} of timeLayouts as JSON (wasm only with --pkg); --out <file> also writes it
import fs from 'node:fs';
import { pathToFileURL } from 'node:url';

/** The data and the 88 configurations of layouts.mjs, in its order. cfgOf(c) gives the full cfg layoutPicture takes. */
export function layoutInputs() {
  return { D: null, configs: [], cfgOf: () => ({}), approx: () => 0, layoutPicture: () => ({}) };
}

/** The ops of one JavaScript layout result. */
export function opsOfJsLayout(r) {
  void r;
  return [];
}

/** The ops of one Wasm draw list; v holds the typed views and the string table the glue reads. */
export function opsOfDrawList(v) {
  void v;
  return [];
}

/** The element strings of a list of ops, by the rules of setOf() in layouts.mjs. */
export function elementsOfOps(ops) {
  void ops;
  return [];
}

/** Every element of the JavaScript sets that the Wasm sets lack, as "<layout index>: <element>". Extras pass. */
export function missingElements(jsSets, wasmSets) {
  void jsSets; void wasmSets;
  return [];
}

/** C-020 for one layout: { throws, nan, width, maxW, clean }. */
export function cleanOf(cfg, result) {
  void cfg; void result;
  return {};
}

/** Runs each configuration through the Wasm build in pkgDir: [{ ops, width, error }] in the order of configs. */
export async function wasmLayouts(pkgDir, configs) {
  void pkgDir; void configs;
  return [];
}

/** Times fn(config) over all configs, runs times: { runs, perConfig: [{ median, slowest }], total: { median, slowest } } in ms. */
export function timeLayouts(fn, configs, runs = 5) {
  void fn; void configs; void runs;
  return { runs: 0, perConfig: [], total: { median: 0, slowest: 0 } };
}

async function main(argv) {
  const at = (k) => { const i = argv.indexOf(k); return i < 0 ? null : argv[i + 1]; };
  const pkg = at('--pkg');
  if (argv.includes('--time')) {
    const out = { js: null, wasm: null };
    if (at('--out')) fs.writeFileSync(at('--out'), JSON.stringify(out, null, 1));
    console.log(JSON.stringify(out));
    return 0;
  }
  if (!pkg) { console.log('l2-sets.mjs: give --pkg <dir of the Wasm build>, or --time'); return 2; }
  if (argv.includes('--clean')) { console.log('0 of 0 layouts ran clean'); return 1; }
  console.log(JSON.stringify([]));
  return 0;
}

if (import.meta.url === pathToFileURL(process.argv[1] || '').href) process.exit(await main(process.argv.slice(2)));
