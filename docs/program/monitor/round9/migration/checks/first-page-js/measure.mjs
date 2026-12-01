// measure.mjs: what is really recorded about today's sessions (read-only on every source).
// Sources: the session files (~/.claude/projects/<project>/*.jsonl and <id>/subagents) and the desktop app's own
// session records (AppData/Local/Claude-Data/<profile>/claude-code-sessions/**/local_*.json).
// Writes measured.json beside itself. Run: node measure.mjs
import { readFileSync, readdirSync, statSync, existsSync, writeFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { homedir } from 'node:os';

const HERE = dirname(fileURLToPath(import.meta.url));
const PROJ = join(homedir(), '.claude', 'projects', 'C--Users-User-Documents-projects-harness-engineering');
const APP = join(homedir(), 'AppData', 'Local', 'Claude-Data', 'claude_pzs8sxrjxfjjc');
const DAY0 = Date.parse('2026-11-30T19:00:00Z');           // 2026-12-01 00:00 local (UTC+5)
const NOW = process.env.NOW_MS ? +process.env.NOW_MS : Date.now();
const short = id => (id || '').replace(/^local_/, '').slice(0, 8);
const ms = t => (t ? Date.parse(t) : 0) || 0;
function* lines(p) { let s; try { s = readFileSync(p, 'utf8'); } catch { return; } for (const l of s.split('\n')) { if (!l) continue; try { yield JSON.parse(l); } catch {} } }
const textOf = c => typeof c === 'string' ? c : Array.isArray(c) ? c.map(x => typeof x === 'string' ? x : x.text || (x.content ? textOf(x.content) : '')).join(' ') : '';

// ---- the app's own records ---------------------------------------------------------------------------------------
const app = []; const appKeys = {}; const spawnKeys = {};
(function walk(d, depth) { let L = []; try { L = readdirSync(d, { withFileTypes: true }); } catch { return; }
  for (const e of L) { const p = join(d, e.name);
    if (e.isDirectory()) { if (depth < 3) walk(p, depth + 1); continue; }
    if (!/^local_.*\.json$/.test(e.name)) continue;
    let o; try { o = JSON.parse(readFileSync(p, 'utf8')); } catch { continue; }
    for (const k of Object.keys(o)) appKeys[k] = (appKeys[k] || 0) + 1;
    if (o.spawnedFrom) for (const k of Object.keys(o.spawnedFrom)) { const v = o.spawnedFrom[k]; const kk = k + (typeof v === 'boolean' ? '=' + v : ''); spawnKeys[kk] = (spawnKeys[kk] || 0) + 1; }
    app.push({ local: o.sessionId, cli: o.cliSessionId || '', lastCli: o.lastAssistantCliSessionId || '', title: o.title || '', titleSource: o.titleSource || '', cwd: o.cwd || '',
      createdAt: o.createdAt || 0, lastActivityAt: o.lastActivityAt || 0, lastTurnEdgeAt: o.lastTurnEdgeAt || 0, latestUserFrameAt: o.latestUserFrameAt || 0, archived: !!o.isArchived, archAt: o.archiveSetAtMs || 0,
      spawnedFrom: o.spawnedFrom || null, startChain: o.startChain || null, post: o.postTurnSummary || null, awaiting: o.interruptedAwaitingPerson ?? null,
      turns: o.completedTurns ?? null, model: o.model || '', prs: (o.prs || []).map(x => x.prNumber + ':' + x.state),
      extra: Object.fromEntries(Object.keys(o).filter(k => /fork|parent|hand|continu|derived|launch|complete|done|running|busy|state|status|wait|interrupt|stopp|error|limit/i.test(k) && !['completedTurns', 'postTurnSummary', 'postTurnSummaryFor', 'interruptedAwaitingPerson'].includes(k)).map(k => [k, JSON.stringify(o[k]).slice(0, 120)])) });
  } })(join(APP, 'claude-code-sessions'), 0);
const appByCli = new Map(); for (const a of app) { if (a.cli) appByCli.set(a.cli, a); if (a.lastCli && !appByCli.has(a.lastCli)) appByCli.set(a.lastCli, a); }
const appByLocal = new Map(app.map(a => [a.local, a]));
let waitingInput = []; try { (function w(d, depth) { for (const e of readdirSync(d, { withFileTypes: true })) { const p = join(d, e.name); if (e.name === 'waiting-input') { try { waitingInput.push({ p: p.slice(APP.length), isDir: e.isDirectory(), list: e.isDirectory() ? readdirSync(p) : readFileSync(p, 'utf8').slice(0, 600) }); } catch {} } else if (e.isDirectory() && depth < 2) w(p, depth + 1); } })(join(APP, 'claude-code-sessions'), 0); } catch {}

// ---- the session files -------------------------------------------------------------------------------------------
function readSession(path, isHelper) {
  const r = { t0: 0, t1: 0, title: '', agentName: '', derived: [], firstUser: null, origins: {}, humans: [], last: '', lastT: 0, turnOpen: false, wrap: null, ask: null, plan: [], starts: [], handoffs: [], sends: 0,
    types: {}, model: '', stamps: [], turnEdges: [], interrupted: 0, apiErr: [] };
  const pend = {};
  for (const o of lines(path)) {
    const t = ms(o.timestamp); r.types[o.type] = (r.types[o.type] || 0) + 1;
    if (t) { if (!r.t0) r.t0 = t; if (t > r.t1) r.t1 = t; }
    if (o.type === 'custom-title' && o.customTitle) r.title = o.customTitle;
    if (o.type === 'agent-name' && o.agentName) r.agentName = o.agentName;
    if (o.type === 'derived-from') for (const s of o.sessions || []) r.derived.push({ via: s.via || '', id: s.id || '', started: s.started || '', type: s.type || '', self: o.sessionId || '', keys: Object.keys(s).join(',') });
    if (o.type === 'user' && o.message) {
      const c = o.message.content; const isResult = Array.isArray(c) && c.some(x => x.type === 'tool_result');
      if (!isResult && !o.isMeta) {
        const org = o.turnOrigin || o.origin || '(none)'; r.origins[org] = (r.origins[org] || 0) + 1; const txt = textOf(c);
        if (!r.firstUser) r.firstUser = { origin: org, fromSession: /from the session that started this one/.test(txt), head: txt.replace(/<system-reminder>[\s\S]*?<\/system-reminder>/g, '').trim().slice(0, 140), text: txt.replace(/<system-reminder>[\s\S]*?<\/system-reminder>/g, '').trim().slice(0, 14000), keys: Object.keys(o).filter(k => !['message', 'uuid', 'timestamp', 'type', 'sessionId', 'cwd', 'version', 'gitBranch', 'userType', 'parentUuid', 'isSidechain'].includes(k)).join(',') };
        if (org === 'human') r.humans.push(t);
        if (/\[Request interrupted/.test(txt)) r.interrupted++;
        r.last = 'user'; r.lastT = t; r.turnOpen = true; r.turnEdges.push([t, 1]); r.ask = null;
      } else if (isResult) { r.last = 'result'; r.lastT = t; r.turnOpen = true;
        for (const x of c) if (x.type === 'tool_result' && x.tool_use_id in pend) { const txt = textOf(x.content); const p = pend[x.tool_use_id]; p.res = txt.slice(0, 220); const m = /local_[0-9a-f-]{36}/.exec(txt); if (m) p.local = m[0]; p.ok = /Started session|started/i.test(txt) && !/refus|not started|error/i.test(txt.slice(0, 80)); }
      }
    }
    if (o.type === 'assistant' && o.message) {
      if (o.message.model && !/synthetic/.test(o.message.model)) r.model = o.message.model.replace('claude-', '');
      if (o.isApiErrorMessage || /synthetic/.test(o.message.model || '')) r.apiErr.push([t, textOf(o.message.content).slice(0, 100)]);
      const sr = o.message.stop_reason; r.last = 'assistant:' + (sr || 'open'); r.lastT = t;
      const uses = (o.message.content || []).filter(c => c.type === 'tool_use');
      if (sr === 'end_turn' || (sr === 'stop_sequence')) { r.turnOpen = false; r.turnEdges.push([t, 0]); } else r.turnOpen = true;
      for (const c of uses) { const i = c.input || {};
        if (/start_session$/.test(c.name)) { const s = { t, title: i.title || '', initiation: i.initiation || '', context: i.context || '', name: i.name || '' }; pend[c.id] = s; r.starts.push(s); }
        if (/hand_off_to_session$/.test(c.name)) { const s = { t, title: i.title || '' }; pend[c.id] = s; r.handoffs.push(s); }
        if (c.name === 'SendMessage' || /send_message$/.test(c.name)) r.sends++;
        if (/wrap_up$/.test(c.name)) r.wrap = { t, ask: i.ask || '', blocked: !!i.blocked, recap: (i.recap || '').slice(0, 200), actions: (i.actions || []).map(a => a.label || a.action).join('/') };
        if (c.name === 'AskUserQuestion') r.ask = { t, q: ((i.questions || [])[0] || {}).question || '' };
        if (/update_plan$/.test(c.name)) {
          if (i.items) r.plan = i.items.map(x => ({ c: x.content, s: x.status }));
          if (i.advance) { const k = r.plan.findIndex(x => x.s === 'in_progress'); if (k >= 0) { r.plan[k].s = 'completed'; if (r.plan[k + 1]) r.plan[k + 1].s = 'in_progress'; } }
          for (const n of i.done || []) if (r.plan[n - 1]) r.plan[n - 1].s = 'completed';
          if (i.start && r.plan[i.start - 1]) r.plan[i.start - 1].s = 'in_progress';
        }
      }
    }
    if (t && (o.type === 'user' || o.type === 'assistant')) r.stamps.push(t);
  }
  return r;
}

const out = []; const viaCount = {}; const gaps = [];
for (const f of readdirSync(PROJ).filter(x => x.endsWith('.jsonl'))) {
  const p = join(PROJ, f); const id = f.replace('.jsonl', '');
  if (statSync(p).mtimeMs < DAY0) continue;
  const r = readSession(p, false); if (r.t1 < DAY0) continue;
  const helpers = []; const sub = join(PROJ, id, 'subagents');
  if (existsSync(sub)) for (const m of readdirSync(sub).filter(x => x.endsWith('.meta.json'))) {
    let meta = {}; try { meta = JSON.parse(readFileSync(join(sub, m), 'utf8')); } catch {}
    const h = readSession(join(sub, m.replace('.meta.json', '.jsonl')), true);
    helpers.push({ id: m.replace('agent-', '').replace('.meta.json', ''), desc: meta.description || '', finished: !!meta.finished, metaKeys: Object.keys(meta).join(','), depth: meta.spawnDepth || 1, model: h.model || meta.model || '', t0: h.t0, t1: h.t1, last: h.last, stamps: h.stamps });
  }
  helpers.sort((a, b) => a.t0 - b.t0);
  for (const d of r.derived) viaCount[d.via + (d.started === id ? ':started=self' : d.started ? ':started=other' : '')] = (viaCount[d.via + (d.started === id ? ':started=self' : d.started ? ':started=other' : '')] || 0) + 1;
  // silences inside open turns, on the merged timeline of the session and its helpers
  const all = [...r.stamps.map(t => [t, 0]), ...helpers.flatMap(h => h.stamps.map(t => [t, 1]))].sort((a, b) => a[0] - b[0]);
  const edges = r.turnEdges.slice(); let ei = 0, open = false, prev = 0, maxGap = 0;
  for (const [t] of all) { while (ei < edges.length && edges[ei][0] <= t) { const wasOpen = open; open = !!edges[ei][1]; if (!wasOpen && open) prev = edges[ei][0]; ei++; }
    if (open && prev && t > prev) { const g = t - prev; if (g > 60000) gaps.push([g, short(id), prev]); if (g > maxGap) maxGap = g; } prev = t; }
  const a = appByCli.get(id) || null;
  const pauses = []; for (let i = 1; i < r.turnEdges.length; i++) if (r.turnEdges[i][1] === 1 && r.turnEdges[i - 1][1] === 0) pauses.push(+((r.turnEdges[i][0] - r.turnEdges[i - 1][0]) / 60000).toFixed(1));
  out.push({ id, s: short(id), ...r, pauses, stamps: undefined, turnEdges: undefined, maxGapMin: +(maxGap / 60000).toFixed(1),
    helpers: helpers.map(h => ({ ...h, stamps: undefined })), helperLast: Math.max(0, ...helpers.map(h => h.t1)), app: a });
}
out.sort((a, b) => a.t0 - b.t0);
gaps.sort((a, b) => b[0] - a[0]);
const gm = gaps.map(g => g[0] / 60000); const q = p => gm.length ? gm[Math.min(gm.length - 1, Math.floor((1 - p) * gm.length))] : 0;
const measured = { made: new Date(NOW).toISOString(), now: NOW, day0: DAY0, appRecords: app.length, appKeys, spawnKeys, waitingInput, viaCount,
  gapStats: { over1min: gm.length, p50: q(0.5), p90: q(0.9), p99: q(0.99), max: gm[0] || 0, top: gaps.slice(0, 12).map(g => [+(g[0] / 60000).toFixed(1), g[1], new Date(g[2]).toISOString()]) },
  sessions: out, app };
writeFileSync(join(HERE, 'measured.json'), JSON.stringify(measured));

// ---- console summary ---------------------------------------------------------------------------------------------
const hm = t => t ? new Date(t + 5 * 3600000).toISOString().slice(t < DAY0 ? 5 : 11, 16).replace('T', ' ') : '-';
console.log('app records', app.length, '| today-active session files', out.length);
console.log('app keys of interest:', Object.keys(appKeys).filter(k => /spawn|fork|parent|origin|chain|hand|continu|derived|launch|archiv|complete|status|wait|interrupt|turn/i.test(k)).map(k => k + '(' + appKeys[k] + ')').join(' '));
console.log('spawnedFrom keys:', JSON.stringify(spawnKeys));
console.log('waiting-input:', JSON.stringify(waitingInput).slice(0, 500));
console.log('derived-from via:', JSON.stringify(viaCount));
console.log('gaps:', JSON.stringify(measured.gapStats));
for (const s of out) {
  const a = s.app; const sp = a && a.spawnedFrom; const spCli = sp ? (appByLocal.get(sp.sessionId) || {}).cli : '';
  console.log([s.s, hm(s.t0), hm(s.t1), (s.title || s.agentName).slice(0, 46).padEnd(46),
    'df=' + (s.derived.map(d => d.via + ':' + short(d.id)).join(',') || '-'),
    'app=' + (a ? short(a.local) : 'NONE'), 'sp=' + (sp ? short(sp.sessionId) + '>' + short(spCli) + (sp.sideSession ? '/side' : '') + (sp.name ? '/' + sp.name : '') : '-'),
    'ch=' + (a && a.startChain ? short(a.startChain.firstSessionId) + '/' + a.startChain.depth : '-'),
    'fu=' + (s.firstUser ? s.firstUser.origin + (s.firstUser.fromSession ? '+bg' : '') : '-'), 'org=' + JSON.stringify(s.origins),
    'last=' + s.last, 'open=' + (s.turnOpen ? 1 : 0), 'wrap=' + (s.wrap ? hm(s.wrap.t) + (s.wrap.ask ? '?ask' : '') + (s.wrap.blocked ? '!blk' : '') : '-'),
    'plan=' + s.plan.filter(x => x.s === 'completed').length + '/' + s.plan.length, 'st=' + s.starts.length + '/' + s.starts.filter(x => x.local).length, 'ho=' + s.handoffs.length,
    'h=' + s.helpers.filter(h => h.finished).length + '/' + s.helpers.length, 'hl=' + hm(s.helperLast),
    'arch=' + (a ? +a.archived : '?'), 'post=' + (a && a.post ? a.post.status_category + (a.post.needs_action ? '!' : '') : '-'), 'aw=' + (a ? JSON.stringify(a.awaiting) : '?'), 'appLast=' + (a ? hm(a.lastActivityAt) : '-'),
    'x=' + (a ? JSON.stringify(a.extra) : '')].join(' | '));
}
const one = out.find(s => s.starts.some(x => x.res)); if (one) console.log('start result sample:', JSON.stringify(one.starts.find(x => x.res)));
const fu = out.find(s => s.firstUser && s.firstUser.fromSession); if (fu) console.log('first user sample:', JSON.stringify(fu.firstUser));
const hmk = out.find(s => s.helpers.length); if (hmk) console.log('helper meta keys:', hmk.helpers[0].metaKeys);
