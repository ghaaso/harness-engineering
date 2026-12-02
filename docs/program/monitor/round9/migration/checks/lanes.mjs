// The build's side lane (plan step 5.0, unit fp-L). With the build as target the page checks stay on lane 1: one copy of
// the program can run (main.rs holds its one-start port 7449 for every copy), and its server in headless Edge is not its
// window (30 Nov: C-025 held there and failed in the window). What can run beside lane 1 is a check that starts no program,
// no browser and holds no port: the cargo checks of the workspace. They run on one side lane, and only while lane 1 runs
// C-044 (memory: ten minutes of today's tool, then ten of the build), so no frame, timing or other page check of the run
// ever has a build beside it. Their cargo calls share one build folder and its lock, so a second side lane would only wait:
// lanes 3 and 4 have nothing safe to take on the build.
//   The claim: lane 1 writes `companion-started` before C-044 and `companion-past` after it; the side lane waits for the
//   first, claims `side.json` with an exclusive create, and gives the claim back when the second is already there; lane 1,
//   past C-044, waits while a claim stands with no `side-done` and its lane is alive. Whatever the side lane did not run
//   goes to phase Q on lane 1, in the registry's order, as before.
import fs from 'node:fs';
import path from 'node:path';

// the cargo checks (fm.mjs, fm-more.mjs): cargo in the workspace folder, no program, browser or port of the checks
export const CARGO_IDS = ['FM-base.fmt', 'FM-base.clippy', 'FM-base.test', 'FM-base.release', 'FM-16.allow', 'FM-24.features', 'FM-24.wasm', 'FM-10.tail', 'FM-22.table'];
export const COMPANION = 'C-044';
export const SIDE = 'side.json';

const norm = (p) => path.resolve(p).split(path.sep).join('/').replace(/\/+$/, '').toLowerCase();
// whether file lies in dir (a sibling whose name only starts the same, target-l2 beside target, does not)
export const under = (file, dir) => { const f = norm(file), d = norm(dir); return f === d || f.startsWith(d + '/'); };

// why the cargo checks may not run beside the build (null: they may): cargo writes its target folder, so no file the checks
// run or read (every path in targets.json's build entry) may lie there
export function sideRefusal(build, targetDir) {
  if (!targetDir) return "cargo named no target folder (cargo metadata failed), so it is not known what the cargo checks write";
  const hits = [];
  for (const [k, v] of Object.entries(build || {})) {
    const s = typeof v === 'string' ? v : JSON.stringify(v ?? '');
    for (const m of s.matchAll(/[A-Za-z]:[\\/][^"'\s,\]]*/g)) if (under(m[0], targetDir) && !hits.includes(k)) hits.push(k);
  }
  return hits.length ? 'build.' + hits.join(', build.') + " lie in cargo's target folder " + targetDir + ', which the cargo checks write' : null;
}

export const marks = (dir) => ({ started: path.join(dir, 'companion-started'), past: path.join(dir, 'companion-past'), claim: path.join(dir, 'took', SIDE + '.claim'), done: path.join(dir, 'side-done') });
const wait = (ms) => new Promise((r) => setTimeout(r, ms));

// a side lane: true when it holds the side unit. Waits for lane 1's C-044 to start (up to waitS), never claims once it has
// ended, and gives the claim back when C-044 ended between the look and the claim.
export async function sideClaim(dir, label, waitS = 150, stepMs = 2000) {
  const m = marks(dir), end = Date.now() + waitS * 1e3;
  while (!fs.existsSync(m.started)) { if (fs.existsSync(m.past) || Date.now() > end) return false; await wait(stepMs); }
  if (fs.existsSync(m.past)) return false;
  try { fs.writeFileSync(m.claim, label, { flag: 'wx' }); } catch { return false; }
  if (fs.existsSync(m.past)) { fs.rmSync(m.claim, { force: true }); return false; }
  return true;
}
export const sideStart = (dir) => fs.writeFileSync(marks(dir).started, String(Date.now()));
export const sideDone = (dir) => fs.writeFileSync(marks(dir).done, String(Date.now()));
// lane 1, past C-044: no new claim; then waits while a claim stands, the side unit is not done and its lane is alive
// (alive(label) false: its worker has left its slot). Returns the seconds waited.
export async function sideFence(dir, alive, maxS = 3600, stepMs = 2000) {
  const m = marks(dir), t0 = Date.now(); fs.writeFileSync(m.past, String(t0));
  for (;;) {
    if (!fs.existsSync(m.claim) || fs.existsSync(m.done) || Date.now() - t0 > maxS * 1e3) break;
    let label = ''; try { label = fs.readFileSync(m.claim, 'utf8').trim(); } catch { break; }
    if (!alive(label)) break;
    await wait(stepMs);
  }
  return Math.round((Date.now() - t0) / 1000);
}
