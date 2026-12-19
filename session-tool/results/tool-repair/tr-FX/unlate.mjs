// tr-FX: the app's records hold only their latest state. In a fixture remade for an earlier "now", a time field that lies after
// "now" is set back to the last time the session's own transcript (as copied, lines up to "now") shows. Nothing else is changed.
// node unlate.mjs <fixture dir>
import fs from 'node:fs';
import path from 'node:path';
const dir = path.resolve(process.argv[2]), fx = JSON.parse(fs.readFileSync(path.join(dir, 'fixture.json'), 'utf8')), now = fx.now;
const store = path.join(dir, 'home', '.claude', 'projects');
const last = (id) => { let any = 0, asst = 0, human = 0, found = false;
  for (const fo of fx.folders) { const f = path.join(store, fo, id + '.jsonl'); if (!fs.existsSync(f)) continue; found = true;
    for (const l of fs.readFileSync(f, 'utf8').split('\n')) { let j; try { j = JSON.parse(l); } catch { continue; } const t = Date.parse(j.timestamp); if (!(t <= now)) continue;
      any = Math.max(any, t); if (j.type === 'assistant') asst = Math.max(asst, t); if (j.type === 'user' && j.turnOrigin === 'human') human = Math.max(human, t); } }
  return found ? { any, asst, human } : null; };
const base = path.join(dir, 'home', 'AppData', 'Local', 'Claude-Data'); let n = 0, skipped = 0;
const go = (d) => { for (const e of fs.readdirSync(d, { withFileTypes: true })) { const f = path.join(d, e.name); if (e.isDirectory()) { go(f); continue; }
  if (!/^local_.*\.json$/.test(e.name)) continue; const o = JSON.parse(fs.readFileSync(f, 'utf8'));
  if (!(o.lastActivityAt > now || o.lastTurnEdgeAt > now || o.latestUserFrameAt > now)) continue;
  const l = o.cliSessionId && last(o.cliSessionId); if (!l) { skipped++; continue; }
  if (o.lastActivityAt > now) o.lastActivityAt = l.any || o.createdAt;
  if (o.lastTurnEdgeAt > now) o.lastTurnEdgeAt = l.asst || o.createdAt;
  if (o.latestUserFrameAt > now) o.latestUserFrameAt = l.human || l.any || o.createdAt;
  const st = fs.statSync(f); fs.writeFileSync(f, JSON.stringify(o)); fs.utimesSync(f, st.atime, st.mtime); n++; } };
go(base); console.log('set back ' + n + ' records, ' + skipped + ' left (no transcript in the fixture)');
// the app's summary of a turn that the transcript, as copied, does not hold yet (its assistant line is dated after "now"): dropped
let dropped = 0;
const go2 = (d) => { for (const e of fs.readdirSync(d, { withFileTypes: true })) { const f = path.join(d, e.name); if (e.isDirectory()) { go2(f); continue; }
  if (!/^local_.*\.json$/.test(e.name)) continue; const o = JSON.parse(fs.readFileSync(f, 'utf8')); if (!o.cliSessionId || !o.postTurnSummaryFor) continue;
  let txt = ''; for (const fo of fx.folders) { const p = path.join(store, fo, o.cliSessionId + '.jsonl'); if (fs.existsSync(p)) txt = fs.readFileSync(p, 'utf8'); }
  if (!txt || txt.includes(o.postTurnSummaryFor)) continue;
  for (const k of ['postTurnSummary', 'postTurnSummaryFor', 'lastAssistantUuid', 'turnWrapUp', 'interruptedAwaitingPerson']) delete o[k];
  const st = fs.statSync(f); fs.writeFileSync(f, JSON.stringify(o)); fs.utimesSync(f, st.atime, st.mtime); dropped++; } };
go2(base); console.log('dropped the summary of a later turn in ' + dropped + ' records');
// a helper's meta file says "finished" as of its last writing; one whose real transcript goes on after "now" had not finished at "now"
import os from 'node:os';
let unf = 0;
for (const fo of fx.folders) { const root = path.join(store, fo); if (!fs.existsSync(root)) continue;
  for (const s of fs.readdirSync(root, { withFileTypes: true })) { if (!s.isDirectory()) continue; const sub = path.join(root, s.name, 'subagents'); if (!fs.existsSync(sub)) continue;
    for (const m of fs.readdirSync(sub).filter((x) => x.endsWith('.meta.json'))) {
      const mp = path.join(sub, m), meta = JSON.parse(fs.readFileSync(mp, 'utf8')); if (!meta.finished) continue;
      const src = path.join(os.homedir(), '.claude', 'projects', fo, s.name, 'subagents', m.replace('.meta.json', '.jsonl')); if (!fs.existsSync(src)) continue;
      let later = false; for (const l of fs.readFileSync(src, 'utf8').split('\n')) { try { const j = JSON.parse(l); if (Date.parse(j.timestamp) > now) { later = true; break; } } catch { /* */ } }
      if (!later) continue; const st = fs.statSync(mp); delete meta.finished; fs.writeFileSync(mp, JSON.stringify(meta)); fs.utimesSync(mp, st.atime, st.mtime); unf++; } } }
console.log('helpers whose transcript goes on after now, no longer marked finished: ' + unf);
