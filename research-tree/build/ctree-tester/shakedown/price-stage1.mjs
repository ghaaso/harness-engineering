// Price stage 1 again from the shake-down's records (plan D13 point 2). Counted tokens, once per message id.
// usage: node price-stage1.mjs C:/ctt-runs/stage0/runs/sd1 > PRICE-STAGE-1.md
import fs from 'node:fs';
const dir = process.argv[2];
const calls = fs.readFileSync(`${dir}/calls.jsonl`, 'utf8').trim().split('\n').map(JSON.parse);
const steps = fs.readFileSync(`${dir}/steps.jsonl`, 'utf8').trim().split('\n').map(JSON.parse);
const seen = new Set(); const C = calls.filter(c => !seen.has(c.message_id) && seen.add(c.message_id));
const win = c => c.input + c.cache_creation + c.cache_read; const tot = c => win(c) + c.output;
const grp = {}; for (const c of C) (grp[`${c.step}/${c.future}/${c.copy}`] ??= []).push(c);
const sum = a => a.reduce((s, x) => s + x, 0); const K = x => Math.round(x / 1000); const M = x => (x / 1e6).toFixed(1);
const out = []; const p = s => out.push(s);
// measured
const stay = ['F1', 'F2', 'F3', 'A1', 'A2', 'A3'].map(s => grp[`${s}/stay/0`]);
const feat = stay.slice(3); const featCalls = sum(feat.map(a => a.length)) / 3;
const featGrowth = (win(stay[5].at(-1)) - win(stay[2].at(-1))) / 3;
const F1calls = stay[0].length, F1growth = win(stay[0].at(-1));
const entries = Object.entries(grp).filter(([k]) => k.includes('/entries/'));
const entriesTok = sum(entries.map(([, a]) => sum(a.map(tot))));
const shakeTok = sum(C.map(tot));
const sumc = grp['A3/summary/0']; const postCompact = win(sumc[1]); const compactOut = sumc[0].output;
const outPerCall = sum(C.filter(c => c.future === 'stay').map(c => c.output)) / C.filter(c => c.future === 'stay').length;
const sys = win(stay[0][0]);
const extra = { summary: (grp['A3/summary/0'].length + grp['A3/summary/1'].length) / 2 - 1 - 3, fresh: (grp['A3/fresh/0'].length + grp['A3/fresh/1'].length) / 2 - 3, empty: grp['A3/empty/0'].length - 3 };
const stayRows = steps.filter(s => s.future === 'stay');
const secPerCall = sum(stayRows.map(s => (Date.parse(s.ended) - Date.parse(s.started)) / 1000)) / sum(stay.map(a => a.length));
const t0 = Math.min(...steps.map(s => Date.parse(s.started))), t1 = Math.max(...steps.map(s => Date.parse(s.ended)));
p('# Stage 1 priced again from the shake-down (D13 point 2)\n');
p(`Printed by \`shakedown/price-stage1.mjs\` from \`${dir}/calls.jsonl\` and \`steps.jsonl\` (${C.length} model calls, once per message id). Counted tokens; one donor, six steps, one order: every figure below the "measured" list is an estimate.\n`);
p('## Measured on donor sd1 (job one, order ABC, Opus)\n');
p(`- Whole shake-down, every call including the entries copies: ${M(shakeTok)} M tokens (entries copies ${M(entriesTok)} M, ${entries.length} of them, 2 calls each). Wall time ${Math.round((t1 - t0) / 60000)} minutes.`);
p(`- Window at the first call ${K(sys)} K. F1 (a foundation step): ${F1calls} calls, the window grew to ${K(F1growth)} K. Features A1 to A3: ${featCalls.toFixed(1)} calls a step, ${(featGrowth / 1000).toFixed(1)} K growth a step. Window after A3: ${K(win(stay[5].at(-1)))} K.`);
p(`- Output per call ${Math.round(outPerCall)} tokens; a summary (compaction) call wrote ${K(compactOut)} K and left a window of ${K(postCompact)} K.`);
p(`- Calls beyond *stay*'s on the same step: summary ${extra.summary} (besides its compaction call), fresh ${extra.fresh}, empty ${extra.empty}. Seconds per call (donor, wall, tools included): ${secPerCall.toFixed(0)}.`);
p('');
// (A) the job as built
const remFeat = 15, endWin = win(stay[5].at(-1)) + remFeat * featGrowth;
p('## The job as built does not reach the limit\n');
p(`At ${(featGrowth / 1000).toFixed(1)} K a feature, the 15 features after A3 bring the donor to about ${K(endWin)} K at the end of the job: below Opus's compaction near 368 K, so no compaction in the job. The plan asks for about two (D4 point 4; D6 point 1). D6's refutation clause is met ("reaches no compaction in the job ... the job is resized") and D4's ("the donor's window stays far below the target"). The plan's basis was the first round's growth of about 30 K a step; job one grows ${(featGrowth / 1000).toFixed(1)} K a feature, about ${(30000 / featGrowth).toFixed(1)} times less. This is a projection from three features of one order; job two's growth was not measured.\n`);
// (B) resized to the plan's target
const g = 35000, cap = 368000;
function donorPath() { // window at the start of each step, with compactions
  let w = sys, ws = [], comp = 0; for (let i = 0; i < 21; i++) { ws.push(w); w += g; if (w > cap) { w = postCompact + (w - cap); comp++; } } return { ws, comp }; }
const { ws, comp } = donorPath(); const points = [5, 8, 11, 14, 17, 20];
p(`## Stage 1 priced for the job resized to the plan's target\n`);
p(`Assumed: growth ${g / 1000} K a step (between the plan's 30 K basis and the ${Math.round((2 * cap - sys - postCompact) / 21 / 1000)} K that puts two compactions inside 21 steps), giving ${comp} compactions; the window after a compaction ${K(postCompact)} K (measured); a call costs its window plus ${Math.round(outPerCall)} output; an entries copy 2 calls at the fill after every step (measured); a copy's calls = the donor's c plus the measured extra; a copy's step starts at ${K(postCompact)} K (summary, fresh) or ${K(win(grp['A3/empty/0'][0]))} K (empty) and grows by g. The calls a step c are not measured at this size: F1 (35 K growth) took ${F1calls}; the features' rate gives ${Math.round(featCalls / featGrowth * g)}; the plan took 12. All three are priced.\n`);
p('| calls a step c | donor M | entries copies M | copies at 6 points M | per donor M | six donors B | against the plan (96 M a donor, 0.6 B) |');
p('| --- | --- | --- | --- | --- | --- | --- |');
const rows = [];
for (const c of [F1calls, 12, Math.round(featCalls / featGrowth * g)]) {
  let donor = 0, ent = 0, copies = 0;
  ws.forEach((w0, i) => { const mean = w0 + g / 2; donor += c * (Math.min(mean, cap) + outPerCall); const wEnd = Math.min(w0 + g, cap); ent += 2 * (wEnd + 2000); });
  donor += comp * (cap + compactOut);
  for (const i of points) { const fill = ws[i]; const m = postCompact + g / 2;
    const sumCopy = fill + compactOut + (c + extra.summary) * (m + outPerCall);
    const freshCopy = (c + extra.fresh) * (m + outPerCall);
    const emptyCopy = (c + extra.empty) * (win(grp['A3/empty/0'][0]) + g / 2 + outPerCall);
    copies += 2 * sumCopy + 2 * freshCopy + emptyCopy; }
  const per = donor + ent + copies; rows.push({ c, per });
  p(`| ${c} | ${M(donor)} | ${M(ent)} | ${M(copies)} | ${M(per)} | ${(6 * per / 1e9).toFixed(2)} | ${(per / 96e6 * 100).toFixed(0)} % |`); }
p('');
const donorHours = c => 21 * c * secPerCall / 3600, copyHours = c => 6 * (2 * (c + extra.summary + 1) + 2 * (c + extra.fresh) + (c + extra.empty)) * secPerCall / 3600;
p(`Time a donor, at ${secPerCall.toFixed(0)} s a call, copies run one after another (design point 1): c = 8, about ${(donorHours(8) + copyHours(8)).toFixed(1)} h; c = 12, ${(donorHours(12) + copyHours(12)).toFixed(1)} h; c = 16, ${(donorHours(16) + copyHours(16)).toFixed(1)} h (the judge and entries copies not included).\n`);
p(`Reading: no row is more than half above the plan's figure, so D13 point 2 does not send the design back on cost. It goes back on size: the job must be resized before stage 1 is asked for (D4, D6 refutation clauses). At the meter's weights the counted figure is roughly a sixth (the plan's ratio, 0.17 to 0.21); the shake-down's own calls were ${(sum(C.map(c => c.cache_read)) / sum(C.map(win)) * 100).toFixed(0)} % cache reads.`);
console.log(out.join('\n'));
