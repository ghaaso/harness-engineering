// Count 4 (D65, long commands): shell commands that ran over 60 s, in main sessions and helpers. Mode: started in the
// background, moved to the background by the tool's timeout (a completion notice for a foreground call), or foreground.
// End = the completion notice for background ones, the result otherwise. Start-to-use = from the start to the thread's
// first model message after the end (the next call that could use the result). Work meanwhile = the thread's own tool
// calls between the start and the end.
import { loadThreads, SIZE, stats, out, notifMap, resMap } from './lib.mjs';
const T = loadThreads(); const NM = notifMap(T); const rows = [];
for (const th of T) {
  const rm = resMap(th);
  for (const u of th.uses) {
    if (u[2] !== 'Bash' && u[2] !== 'PowerShell') continue; const r = rm.get(u[1]); if (!r) continue;
    const n = NM.get(u[1]); const bg = !!u[5]?.bg; const mode = bg ? 'background' : n ? 'auto-moved' : 'foreground';
    const end = (bg || n) ? (n ? n[0] : null) : r[0]; if (!end) continue; const dur = (end - u[0]) / 1e3; if (dur <= 60 || dur > 6 * 3600) continue;
    const next = th.msgs.find(m => m[0] > end); const between = th.uses.filter(x => x[0] > u[0] && x[0] < end).length;
    rows.push({ main: !th.agent, mode, kind: u[3], dur: Math.round(dur), startToUse: next ? Math.round((next[0] - u[0]) / 1e3) : null, idleAfter: next ? Math.round((next[0] - end) / 1e3) : null, between });
  }
}
const by = (rs) => ({ n: rs.length, dur: stats(rs.map(r => r.dur)), startToUse: stats(rs.filter(r => r.startToUse !== null).map(r => r.startToUse)), shareWithWorkMeanwhile: +(rs.filter(r => r.between > 0).length / Math.max(1, rs.length)).toFixed(3), secondsTotal: rs.reduce((a, r) => a + r.dur, 0) });
const modes = ['foreground', 'auto-moved', 'background'];
out('count4-long', { summary: { all: by(rows), shareByMode: Object.fromEntries(modes.map(m => [m, +(rows.filter(r => r.mode === m).length / rows.length).toFixed(3)])), ...Object.fromEntries(modes.map(m => [m, by(rows.filter(r => r.mode === m))])), byKind: Object.fromEntries(['test', 'build', 'shell'].map(k => [k, by(rows.filter(r => r.kind === k))])), mainOnly: by(rows.filter(r => r.main)), helpersOnly: by(rows.filter(r => !r.main)) }, rows });
