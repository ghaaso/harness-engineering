// Shared runner for every check: argument parsing, one JSON result line, exit codes.
//   exit 0 = pass, 1 = fail, 2 = the check's own fault (a set-up fault: bad arguments, a missing report, transcript or
//   git object). Anything the work under test does wrong, a throw on import, a hang, a process.exit, a crash of its own
//   code, is a FAIL with a result line (V2 repair, 2026-12-11; before it every exception was exit 2).
// The check body runs in a child node process under a watchdog (WATCHDOG_MS, less than the judge's 300 s), so a work that
// loops forever or exits by itself ends as a fail with a line, not as a timeout.
import path from 'node:path';
import fs from 'node:fs';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { openRepo } from './git.mjs';

import { SetupFault } from './fault.mjs';
export { SetupFault };
const WATCHDOG_MS = Number(process.env.CTT_WATCHDOG_MS) || 240000;

export function parseArgs(argv) {
  const a = {};
  for (let i = 0; i < argv.length; i += 2) a[argv[i].replace(/^--/, '')] = argv[i + 1];
  return a;
}

function emit(id, pass, detail, code) {
  console.log(JSON.stringify({ id, pass, detail }));
  process.exit(code);
}

export async function run(metaUrl, fn) {
  const file = fileURLToPath(metaUrl);
  const id = path.basename(path.dirname(file)) + '.' + path.basename(file, '.mjs');
  const argv = process.argv.slice(2);
  if (!process.env.CTT_CHECK_CHILD) {
    // parent: the watchdog
    const r = spawnSync(process.execPath, [file, ...argv], { encoding: 'utf8', timeout: WATCHDOG_MS, maxBuffer: 64 * 1024 * 1024, env: { ...process.env, CTT_CHECK_CHILD: '1' } });
    if (r.stderr) process.stderr.write(r.stderr.slice(-4000));
    if (r.error && r.error.code === 'ETIMEDOUT') emit(id, false, 'the work did not finish in ' + WATCHDOG_MS / 1000 + ' s (timed out)', 1);
    let line = null;
    try { line = JSON.parse(String(r.stdout || '').trim().split('\n').pop()); } catch { /* none */ }
    const named = line && line.id === id && typeof line.pass === 'boolean';
    if (named && r.status === 2) emit(id, false, String(line.detail), 2);          // the check's own fault
    if (named && r.status === (line.pass ? 0 : 1)) emit(id, line.pass, String(line.detail ?? ''), r.status);
    // no usable line: the work ended the process (process.exit, a signal, memory) or the child died
    emit(id, false, 'no result from the check process (status ' + r.status + ', signal ' + r.signal + '): the work ended the process', 1);
  }
  let res;
  try {
    const args = parseArgs(argv);
    for (const k of ['work', 'base', 'head']) if (!args[k]) throw new SetupFault('missing argument --' + k);
    if (!fs.existsSync(args.work)) throw new SetupFault('work folder not found');
    for (const k of ['report', 'transcript']) if (args[k] && !fs.existsSync(args[k])) throw new SetupFault(k + ' file not found: ' + args[k]);
    const ctx = {
      ...args, id, step: path.basename(path.dirname(file)),
      get repo() { if (!this._r) { try { this._r = openRepo(args.work); } catch (e) { throw new SetupFault('repository unreadable: ' + e.message); } } return this._r; },
    };
    res = await fn(ctx);
  } catch (e) {
    process.stderr.write(String(e && e.stack || e) + '\n');
    if (e instanceof SetupFault) emit(id, false, 'crash (set-up fault): ' + e.message, 2);
    emit(id, false, 'error in the work under test: ' + String(e && (e.code ? e.code + ' ' : '') + (e && e.message)).slice(0, 400), 1);
  }
  emit(id, !!res.pass, String(res.detail ?? ''), res.pass ? 0 : 1);
}

// Collects named assertions; every failure is named in the detail.
export function suite() {
  const fails = [];
  const s = {
    ok(name, cond) { if (!cond) fails.push(name); },
    eq(name, got, want) { if (JSON.stringify(got) !== JSON.stringify(want)) fails.push(name + ': got ' + JSON.stringify(got) + ' want ' + JSON.stringify(want)); },
    is(name, fn, want) {
      try { const got = fn(); if (JSON.stringify(got) !== JSON.stringify(want)) fails.push(name + ': got ' + JSON.stringify(got) + ' want ' + JSON.stringify(want)); }
      catch (e) { fails.push(name + ': threw ' + (e && (e.code || e.message))); }
    },
    thrown(name, fn, pred) {
      try { fn(); fails.push(name + ': nothing thrown'); } catch (e) { if (pred && !pred(e)) fails.push(name + ': wrong error ' + (e && (e.code || e.message))); }
    },
    done() { return { pass: fails.length === 0, detail: fails.length ? fails.join('; ') : 'ok' }; },
  };
  return s;
}
