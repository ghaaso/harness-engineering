#!/usr/bin/env node
// Windows paths in a hook event <-> the daemon's paths (unit FR). The daemon mounts every host folder C:/a/b at
// /c/a/b, so the hook's JSON paths must be in that form inside; a Read cut's updatedInput comes back in the host form.
//   node pathmap.mjs in   < event.json   > event-for-the-daemon.json
//   node pathmap.mjs out  < reply.json   > reply-for-the-platform.json   (empty in, empty out)
// Limits: a path with a space, quote, <, >, |, *, ? or : after the drive is cut at that character.
import { readFileSync } from 'node:fs';

const WIN = /(^|[^A-Za-z0-9_])([A-Za-z]):[\\/]([^\s"'`<>|:*?]*)/g;
export const toDaemon = (s) => s.replace(WIN, (_, pre, d, rest) => `${pre}/${d.toLowerCase()}/${rest.replace(/\\/g, '/')}`);
export const toHost = (s) => s.replace(/^\/([a-z])\/(.*)$/, (_, d, rest) => `${d.toUpperCase()}:\\${rest.replace(/\//g, '\\')}`);

function walk(v, f) {
  if (typeof v === 'string') return f(v);
  if (Array.isArray(v)) return v.map((x) => walk(x, f));
  if (v && typeof v === 'object') return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, walk(x, f)]));
  return v;
}

function main(mode) {
  const raw = readFileSync(0, 'utf8');
  if (!raw.trim()) return;
  if (mode === 'in') {
    process.stdout.write(JSON.stringify(walk(JSON.parse(raw), toDaemon)));
    return;
  }
  let o;
  try { o = JSON.parse(raw); } catch { process.stdout.write(raw); return; }   // not JSON: as it came
  const ui = o?.hookSpecificOutput?.updatedInput;
  if (ui) for (const k of ['file_path', 'notebook_path', 'path']) if (typeof ui[k] === 'string') ui[k] = toHost(ui[k]);
  process.stdout.write(JSON.stringify(o));
}

if (process.argv[1] && process.argv[1].replace(/\\/g, '/').endsWith('/pathmap.mjs')) {
  try { main(process.argv[2]); } catch (e) { process.stderr.write(`pathmap: ${e.message}\n`); }   // fail open: no output
}
