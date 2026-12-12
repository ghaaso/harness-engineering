// run-report.mjs: the run report of RUST-RUN.md section 4. From the gates' logs, landings.jsonl, the lanes' logs and the
// lander's log; never from a session's account. Missing logs give empty parts, not an error.
//   node run-report.mjs [--out research-tree/build/rust-report] [--copies C:/rust-work/units] [--tokens FILE.json] [--phase NAME]
// Writes <out>/run-report.json and <out>/run-report.html (one page: a row a unit over the minutes, with the running helpers).
// Sources: .claude/logs/count-gate.jsonl (helpers running: its `n` after each start), .claude/logs/unit-gate.jsonl (events
// with desc "<kind>: Rust <unit>" start the unit; ev "ready"/"start" tolerated), .harness/landings.jsonl (kit-unit),
// <copies>/_lander.jsonl, .harness/lane-*/log.jsonl, rust-plan/*.json (rows), RUST-TOP-STATE.md (`Hold` lines),
// git (commits on `build` not in landings; changes in the main checkout under round9/rust and migration).
// --tokens: a JSON map unit -> tokens in M (from the transcripts, tokens-self.mjs); absent units show null.
import fs from 'node:fs'; import path from 'node:path'; import { spawnSync } from 'node:child_process'; import { fileURLToPath } from 'node:url';
const HERE = path.dirname(fileURLToPath(import.meta.url)), ROOT = path.resolve(HERE, '../../..').replace(/\\/g, '/');
const argv = process.argv.slice(2), opt = (k, d) => { const i = argv.indexOf('--' + k); return i < 0 ? d : argv[i + 1]; };
const OUT = path.resolve(ROOT, opt('out', 'research-tree/build/rust-report')), COPIES = opt('copies', 'C:/rust-work/units'), LIMIT = 20;
const jl = f => { try { return fs.readFileSync(f, 'utf8').split(/\r?\n/).filter(Boolean).flatMap(l => { try { return [JSON.parse(l)]; } catch { return []; } }); } catch { return []; } };
const ms = t => typeof t === 'number' ? t : Date.parse(t);
const git = (...a) => spawnSync('git', a, { cwd: ROOT, encoding: 'utf8', maxBuffer: 1 << 26 }).stdout || '';

const rows = {}; try { for (const f of fs.readdirSync(`${ROOT}/research-tree/build/rust-plan`)) if (f.endsWith('.json') && !f.startsWith('_')) { const r = JSON.parse(fs.readFileSync(`${ROOT}/research-tree/build/rust-plan/${f}`, 'utf8')); rows[r.unit || f.replace('.json', '')] = r; } } catch { /* no plan */ }
const unitOf = d => (/Rust\s+([\w.-]+)/.exec(d || '') || [])[1];
const countLog = jl(`${ROOT}/.claude/logs/count-gate.jsonl`), unitLog = jl(`${ROOT}/.claude/logs/unit-gate.jsonl`);
const landings = jl(`${ROOT}/.harness/landings.jsonl`), lander = jl(`${COPIES}/_lander.jsonl`);
const lanes = []; try { for (const d of fs.readdirSync(`${ROOT}/.harness`)) if (d.startsWith('lane-')) for (const e of jl(`${ROOT}/.harness/${d}/log.jsonl`)) lanes.push({ lane: d, ...e }); } catch { /* none */ }

// each unit's clock: start = first helper start naming it (unit gate, else count gate), end = landing time
const unitT = {};
for (const e of [...unitLog, ...countLog]) { const u = unitOf(e.desc || e.description); if (!u || !(e.ev === 'allow' || e.ev === 'start' || e.ev === 'ok')) continue; const t = ms(e.t); (unitT[u] ||= {}).start = Math.min(unitT[u].start ?? Infinity, t); }
for (const l of landings) if (l.kind !== 'recheck' && l.unit) { const u = (unitT[l.unit] ||= {}); const t = ms(l.t); if (l.exit === 0) u.landed = Math.min(u.landed ?? Infinity, t); else (u.fails ||= []).push({ t, exit: l.exit, failing: l.failing || null }); }
for (const l of lander) if (l.ev === 'land') (unitT[l.unit] ||= {}).ready = ms(l.t) - (l.ran_s || 0) * 1e3 - (l.waited_s || 0) * 1e3;
const allT = [...countLog, ...unitLog, ...landings, ...lander].map(e => ms(e.t)).filter(Number.isFinite);
const t0 = Math.min(...allT, Infinity), t1 = Math.max(...allT, -Infinity), minute = t => Math.floor((t - t0) / 60e3);

// helpers running minute by minute (the `n` after each count-gate event), ready units, minutes a ready unit waited with a slot free
const nBy = {}; for (const e of countLog) if (Number.isFinite(e.n) && Number.isFinite(ms(e.t))) nBy[minute(ms(e.t))] = e.n;
const minutes = Number.isFinite(t1) ? minute(t1) + 1 : 0, series = []; let last = 0;
for (let m = 0; m < minutes; m++) { if (nBy[m] !== undefined) last = nBy[m]; series.push(last); }
const landedAt = u => unitT[u]?.landed ?? Infinity;
let waitUnitMin = 0; const waitBy = {};
for (let m = 0; m < minutes; m++) { const t = t0 + m * 60e3; for (const [u, r] of Object.entries(rows)) { if (r.phase !== 'B' || (unitT[u]?.start ?? Infinity) <= t) continue; if ((r.needs || []).every(n => landedAt(n) <= t) && series[m] < LIMIT) { waitUnitMin++; waitBy[u] = (waitBy[u] || 0) + 1; } } }
const widthRuns = series.filter(n => n >= 7).length;

const lands = landings.filter(l => l.kind !== 'recheck' && l.unit);
const landed = lands.filter(l => l.exit === 0), undone = lands.filter(l => l.exit === 1 || l.exit === 5), conflicts = lands.filter(l => l.exit === 2);
const known = new Set(landings.flatMap(l => [l.merge, l.tip].filter(Boolean)));
const buildCommits = git('log', '--first-parent', '--format=%H %s', 'build').split('\n').filter(Boolean).map(l => l.split(' ')).filter(([h]) => !known.has(h)).map(([h, ...s]) => ({ commit: h.slice(0, 12), subject: s.join(' ').slice(0, 100) }));
const mainChanges = git('status', '--porcelain', '--', 'docs/program/monitor/round9/rust', 'docs/program/monitor/round9/migration').split('\n').filter(Boolean);
const holds = []; try { for (const l of fs.readFileSync(`${ROOT}/research-tree/build/RUST-TOP-STATE.md`, 'utf8').split(/\r?\n/)) if (/^Hold\s/.test(l)) holds.push(l.trim()); } catch { /* no state */ }
let tokens = {}; try { tokens = JSON.parse(fs.readFileSync(opt('tokens', ''), 'utf8')); } catch { /* none */ }
const schedule = { A: 30, 'A to B': 38, B: 75, C: 110, D: 120 }, clockMin = Number.isFinite(t1) ? Math.round((t1 - t0) / 60e3) : 0;
const laneWaits = {}; for (const e of lanes) if (Number.isFinite(e.waited_s ?? e.wait_s)) (laneWaits[e.lane] ||= []).push(e.waited_s ?? e.wait_s);
const med = a => { const s = [...a].sort((x, y) => x - y); return s.length ? s[s.length >> 1] : null; };

const units = Object.keys({ ...rows, ...unitT }).sort((a, b) => (unitT[a]?.start ?? 9e15) - (unitT[b]?.start ?? 9e15)).map(u => { const x = unitT[u] || {}; return { unit: u, level: rows[u]?.level ?? null, start_min: x.start ? minute(x.start) : null, ready_min: x.ready ? minute(x.ready) : null, landed_min: x.landed ? minute(x.landed) : null, minutes: x.start && x.landed ? Math.round((x.landed - x.start) / 60e3) : null, failed_landings: x.fails || [], expected_M: rows[u]?.expected_M ?? null, tokens_M: tokens[u] ?? null, minutes_ready_unstarted_slot_free: waitBy[u] || 0 }; });
const report = {
  made: new Date().toISOString(), phase: opt('phase', null), clock_minutes: clockMin, schedule_minutes_end_of_phase: schedule,
  helpers_running_by_minute: series, helpers_peak: Math.max(0, ...series), minutes_at_7_or_more: widthRuns, limit: LIMIT,
  ready_unit_minutes_with_slot_free: waitUnitMin,
  landings: { landed: landed.length, undone: undone.length, conflicts: conflicts.length, waited_s: lands.map(l => l.waited_s ?? null), ran_s: lands.map(l => l.ran_s ?? null), units_undone: undone.map(l => l.unit), units_conflict: conflicts.map(l => l.unit) },
  lander_failed: lander.filter(l => l.ev === 'land' && l.exit !== 0).map(l => ({ unit: l.unit, exit: l.exit })),
  lane_median_wait_s: Object.fromEntries(Object.entries(laneWaits).map(([k, v]) => [k, med(v)])),
  commits_on_build_not_landings: buildCommits, changes_in_main_checkout_round9: mainChanges, holds,
  unit_gate_refusals: unitLog.filter(e => /deny|block|refus/.test(e.ev || '')).map(e => ({ ev: e.ev, rule: e.rule || null, desc: e.desc || null })),
  units,
};
fs.mkdirSync(OUT, { recursive: true }); fs.writeFileSync(`${OUT}/run-report.json`, JSON.stringify(report, null, 1) + '\n');

// the page: a row a unit over time, start -> ready -> landed, and the running helpers above; the 20 line
const W = 1500, LM = 210, H = 24, top = 120, span = Math.max(minutes, 10), X = m => LM + (W - LM - 30) * m / span, esc = s => String(s).replace(/[&<>]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' }[c]));
let svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${top + units.length * H + 50}" font-family="Segoe UI,Arial" font-size="12">`;
const yS = n => top - 20 - (n / LIMIT) * 80; svg += `<line x1="${LM}" x2="${W - 30}" y1="${yS(LIMIT)}" y2="${yS(LIMIT)}" stroke="#c0392b" stroke-dasharray="4 3"/><text x="8" y="${yS(LIMIT) + 4}" fill="#c0392b">20 helpers (the limit)</text><text x="8" y="${top - 16}" fill="#333">helpers running</text>`;
svg += `<polyline fill="none" stroke="#1f6feb" stroke-width="2" points="${series.map((n, m) => `${X(m).toFixed(1)},${yS(n).toFixed(1)}`).join(' ')}"/>`;
for (let m = 0; m <= span; m += span > 120 ? 20 : 10) svg += `<line x1="${X(m)}" x2="${X(m)}" y1="${top - 5}" y2="${top + units.length * H}" stroke="#ddd"/><text x="${X(m) - 8}" y="${top + units.length * H + 16}" fill="#555">${m} min</text>`;
units.forEach((u, i) => { const y = top + i * H, s = u.start_min ?? null, e = u.landed_min ?? u.ready_min ?? (s !== null ? minutes : null); svg += `<text x="8" y="${y + 15}">${esc(u.unit)}</text>`; if (s !== null && e !== null) { svg += `<rect x="${X(s)}" y="${y + 3}" width="${Math.max(2, X(e) - X(s))}" height="${H - 8}" fill="${u.landed_min !== null ? '#2da44e' : u.failed_landings.length ? '#cf222e' : '#bf8700'}"/>`; if (u.ready_min !== null && u.landed_min !== null) svg += `<rect x="${X(u.ready_min)}" y="${y + 3}" width="${Math.max(2, X(u.landed_min) - X(u.ready_min))}" height="${H - 8}" fill="#8250df"/>`; } if (u.failed_landings.length) for (const f of u.failed_landings) svg += `<text x="${X(minute(f.t)) - 4}" y="${y + 16}" fill="#cf222e" font-weight="bold">x</text>`; });
svg += '</svg>';
const kv = (k, v) => `<tr><td>${k}</td><td><b>${esc(v)}</b></td></tr>`;
const html = `<!doctype html><meta charset="utf-8"><title>Run report</title><style>body{font:14px Segoe UI,Arial;margin:20px;color:#222}table{border-collapse:collapse}td{padding:2px 14px 2px 0}</style><h2>Run report: units over time</h2>
<p>Green: unit running until landed; amber: not landed yet; purple: ready and waiting for the landing; red x: a landing undone or in conflict. Blue line: helpers running.</p>${svg}
<table>${kv('Clock', `${clockMin} min (plan: ${Object.entries(schedule).map(([k, v]) => `${k} ${v}`).join(', ')})`)}${kv('Helpers at most', `${report.helpers_peak} of ${LIMIT}`)}${kv('Ready units waiting with a slot free', `${waitUnitMin} unit-minutes`)}${kv('Landings', `${landed.length} landed, ${undone.length} undone, ${conflicts.length} in conflict`)}${kv('Commits on build that are not landings', buildCommits.length)}${kv('Changes in the main checkout (round9)', mainChanges.length)}${kv('Holds', holds.length)}${kv('Gate refusals', report.unit_gate_refusals.length)}</table>
<p>The numbers behind: run-report.json. Made ${report.made} from the gates' logs, landings.jsonl, the lanes' logs and the lander's log.</p>`;
fs.writeFileSync(`${OUT}/run-report.html`, html);
console.log(`run report: ${units.length} units, ${landed.length} landed, ${undone.length} undone, ${conflicts.length} conflicts, peak ${report.helpers_peak} helpers -> ${OUT}`);
