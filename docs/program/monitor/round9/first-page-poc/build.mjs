// build.mjs: from measured.json (session files + the app's records) and data.json (the tool's own data, for the hooks)
// work out starters, take-overs and statuses by named rules, write facts.json and draw page.html (1870 px, light).
// Run: node measure.mjs && node build.mjs   then shoot page.html with headless Edge (see README.md).
import { readFileSync, writeFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { homedir } from 'node:os';
const HERE = dirname(fileURLToPath(import.meta.url));
const PROJ = join(homedir(), '.claude', 'projects', 'C--Users-User-Documents-projects-harness-engineering');
const M = JSON.parse(readFileSync(join(HERE, 'measured.json'), 'utf8'));
const D = JSON.parse(readFileSync(join(HERE, 'data.json'), 'utf8'));
const NOW = M.now, DAY0 = M.day0, MIN = 60000;
const short = id => (id || '').replace(/^local_/, '').slice(0, 8);
const esc = s => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const MON = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
const hm = t => { if (!t) return '?'; const d = new Date(t + 5 * 3600000); const h = d.toISOString().slice(11, 16); return t < DAY0 ? d.getUTCDate() + ' ' + MON[d.getUTCMonth()] + ' ' + h : h; };
const ago = t => { const m = Math.round((NOW - t) / MIN); return m < 1 ? 'under a minute ago' : m < 90 ? m + ' min ago' : Math.floor(m / 60) + ' h ' + (m % 60) + ' min ago'; };
const cut = (s, n) => { s = String(s || '').replace(/\s+/g, ' ').trim(); return s.length > n ? s.slice(0, n - 1).replace(/[\s,;:]+\S*$/, '') + '…' : s; };
const textOf = c => typeof c === 'string' ? c : Array.isArray(c) ? c.map(x => typeof x === 'string' ? x : x.text || '').join(' ') : '';

// ---- 1. sessions: one per app session; a second file of the same session is merged in ------------------------------
const fileById = new Map(M.sessions.map(f => [f.id, f]));
const appByLocal = new Map(M.app.map(a => [a.local, a])); const appByCli = new Map(M.app.filter(a => a.cli).map(a => [a.cli, a]));
const contOf = new Map();   // second file -> first file
// rule: the file carries a fork record from the first file, the first file has no app record of its own, and the app's
// one record (now pointing at the second file) was created when the first file began
for (const f of M.sessions) { const fk = f.derived.filter(d => (d.via === 'fork' || d.via === 'clear') && (d.started || d.self) === f.id); const d = fk[fk.length - 1];
  if (d && fileById.has(d.id) && !fileById.get(d.id).app && f.app && Math.abs(f.app.createdAt - fileById.get(d.id).t0) < 5 * MIN) contOf.set(f.id, d.id); }
const S = []; const sessOfFile = new Map();
for (const f of M.sessions) { if ([...contOf.values()].includes(f.id)) continue;
  const files = contOf.has(f.id) ? [fileById.get(contOf.get(f.id)), f] : [f]; const first = files[0], last = files[files.length - 1];
  const s = { id: last.id, s: last.s, files: files.map(x => x.id), title: last.title || last.agentName || first.title, app: last.app,
    t0: (last.app && last.app.createdAt) || first.t0, t1: Math.max(...files.map(x => x.t1)), lastRec: last.lastT || last.t1, turnOpen: last.turnOpen,
    helpers: files.flatMap(x => x.helpers), text: (first.firstUser && first.firstUser.text) || '', origin: first.firstUser ? first.firstUser.origin : '',
    lastHuman: Math.max(0, ...files.flatMap(x => x.humans)), wrap: last.wrap || first.wrap, pauses: files.flatMap(x => x.pauses || []), children: [], hidden: false };
  s.lastT = Math.max(s.t1, ...s.helpers.map(h => h.t1 || 0));
  S.push(s); for (const x of files) sessOfFile.set(x.id, s); }
// a starter that is not among today's sessions is read from its own file and kept as a faded box
function readHidden(id) { let raw; try { raw = readFileSync(join(PROJ, id + '.jsonl'), 'utf8'); } catch { return null; }
  const h = { id, s: short(id), files: [id], title: '', t0: 0, t1: 0, origin: '', text: '', derived: [], helpers: [], children: [], hidden: true, pauses: [], lastHuman: 0, wrap: null, turnOpen: false, app: appByCli.get(id) || null };
  for (const l of raw.split('\n')) { if (!l) continue; let o; try { o = JSON.parse(l); } catch { continue; } const t = Date.parse(o.timestamp || '') || 0; if (t) { if (!h.t0) h.t0 = t; if (t > h.t1) h.t1 = t; }
    if (o.type === 'custom-title' && o.customTitle) h.title = o.customTitle;
    if (o.type === 'derived-from') for (const x of o.sessions || []) h.derived.push({ via: x.via, id: x.id, started: x.started });
    if (!h.text && o.type === 'user' && o.message && !o.isMeta) { const c = o.message.content; if (!(Array.isArray(c) && c.some(x => x.type === 'tool_result'))) { h.text = textOf(c).replace(/<system-reminder>[\s\S]*?<\/system-reminder>/g, '').trim().slice(0, 14000); h.origin = o.turnOrigin || ''; } } }
  h.lastT = h.lastRec = h.t1; return h; }

// ---- 2. who started it: recorded, or not known (no rule guesses a starter) ----------------------------------------
const hiddenList = [];
function sessionFor(fileId) { if (sessOfFile.has(fileId)) return sessOfFile.get(fileId); const h = readHidden(fileId); if (!h) return null; sessOfFile.set(fileId, h); hiddenList.push(h); starterOf(h, h.derived); return h; }
function starterOf(s, derived) {
  const own = [...new Set(derived.filter(d => d.via === 'launch' && s.files.includes(d.started)).map(d => d.id))];
  const cands = [...new Set(own.map(id => sessOfFile.get(id) || null))];
  let p = null; for (const id of own) { const x = sessionFor(id); if (x && x !== s) p = p || x; }
  const viaApp = s.app && s.app.spawnedFrom ? (appByLocal.get(s.app.spawnedFrom.sessionId) || {}).cli : '';
  if (p) { const appP = viaApp ? sessOfFile.get(viaApp) : null;
    s.starter = { kind: 'session', by: p, how: 'recorded', where: 'launch record in its own file' + (appP === p ? ', and the app\'s record of the session agrees' : ''), both: appP === p, t: s.t0 }; p.children.push(s); }
  else if (s.origin === 'human') s.starter = { kind: 'you', how: 'recorded', where: 'its first message is marked as typed by you; no launch record', t: s.t0 };
  else s.starter = { kind: 'unknown', how: 'not known', where: 'no launch record and the first message is not marked as typed by you' };
}
for (const s of S.slice()) starterOf(s, s.files.flatMap(id => fileById.get(id).derived));
const ALL = [...S, ...hiddenList];
const byShort = new Map(ALL.flatMap(s => s.files.map(id => [short(id), s])));

// ---- 3. who took over from whom: worked out from the wording, by two named rules ----------------------------------
const words = t => t.toLowerCase().replace(/[^a-z0-9' ]+/g, ' ').split(/\s+/).filter(Boolean);
function commonRun(a, b) { let best = 0; for (let i = 0; i < a.length; i++) for (let j = 0; j < b.length; j++) { let k = 0; while (i + k < a.length && j + k < b.length && a[i + k] === b[j + k]) k++; if (k > best) best = k; } return best; }
for (const s of ALL) {
  const mt = /\b(after|successor of)\s+([0-9a-f]{8})\b/i.exec(s.title); const mx = /(successor of|previous top,?|previous session \(transcript)\s+([0-9a-f]{8})\b/i.exec(s.text);
  const m = mt || mx; let pred = m ? byShort.get(m[2]) : null;
  if (m && !pred) { const full = M.sessions.find(f => f.s === m[2]); pred = full ? sessionFor(full.id) : null; }
  if (pred && pred !== s) { s.takes = { from: pred, rule: 'names the session it follows', quote: mt ? 'title: "' + mt[0] + '"' : 'first message: "' + mx[0].replace(/\s+/g, ' ') + '"' }; continue; }
  const m2 = /you are the successor of ([^.\n]{5,100})/i.exec(s.text);
  if (m2 && s.starter.kind === 'session') { const ph = words(m2[1]); const sib = s.starter.by.children.filter(c => c !== s && c.t0 < s.t0);
    const sc = sib.map(c => [commonRun(ph, words(c.title + ' ' + c.text.slice(0, 3000))), c]).sort((a, b) => b[0] - a[0]);
    if (sc.length && sc[0][0] >= 3 && (sc.length < 2 || sc[0][0] > sc[1][0])) s.takes = { from: sc[0][1], rule: 'says it is the successor of a job one earlier session of the same starter had', quote: 'first message: "successor of ' + cut(m2[1], 60) + '"' }; }
}
for (const s of ALL.slice().sort((a, b) => a.t0 - b.t0)) if (s.takes && !s.takes.from.takenBy) s.takes.from.takenBy = s;

// ---- 4. status: five words, each by a named rule on recorded facts -------------------------------------------------
const gapsOver1 = M.gapStats.over1min; const G = Math.ceil(M.gapStats.top[2] ? M.gapStats.top[2][0] : 16);   // all but two of today's in-turn silences are shorter
const pausesAll = S.flatMap(s => s.pauses).sort((a, b) => a - b); const X = Math.ceil(pausesAll[Math.floor(pausesAll.length * 0.95)] || 60);
const helperWorking = s => s.helpers.some(h => !h.finished && NOW - (h.t1 || 0) < G * MIN);
for (const s of ALL) if (s.turnOpen && NOW - s.lastT < G * MIN) s.status = { word: 'working', how: 'worked out', rule: 'in a turn', since: s.lastRec, why: 'in a turn; last record ' + ago(s.lastT) };
const subWorking = s => (s.status && s.status.word === 'working') || helperWorking(s) || s.children.some(subWorking);
const underIt = s => helperWorking(s) || s.children.filter(c => !(c.takes && c.takes.from === s)).some(subWorking);
for (const s of ALL) { if (s.status) continue; const a = s.app; const edge = (a && a.lastTurnEdgeAt) || s.lastRec;
  const ask = s.wrap && s.wrap.ask && s.lastHuman < s.wrap.t ? { t: s.wrap.t, q: s.wrap.ask, src: 'asked you in its closing report, not answered' } : (a && a.post && a.post.status_category === 'blocked' && a.post.needs_action && s.lastHuman < edge) ? { t: edge, q: a.post.needs_action, src: 'asked you (the app’s summary of its last turn; no message from you since)' } : null;
  if (ask && !s.takenBy) s.status = { word: 'waits for you', how: 'worked out', rule: 'asked you', since: ask.t, why: ask.src + ': "' + cut(ask.q, 70) + '"' };
  else if (underIt(s)) s.status = { word: 'quiet', how: 'worked out', rule: 'work under it', since: edge, why: 'its turn ended ' + hm(edge) + '; sessions or helpers under it still work' };
  else if (a && a.archived) s.status = { word: 'finished', how: 'recorded', rule: 'archived', since: a.archAt || edge, why: 'archived in the app' + (a.archAt ? ' at ' + hm(a.archAt) : '') };
  else if (s.takenBy) s.status = { word: 'finished', how: 'worked out', rule: 'handed over', since: s.takenBy.t0, why: 'handed over ' + hm(s.takenBy.t0) + ' to "' + cut(s.takenBy.title, 46) + '"' };
  else if (a && a.post && a.post.status_category === 'completed') s.status = { word: 'finished', how: 'worked out', rule: 'said done', since: edge, why: 'said done (the app’s summary of its last turn): "' + cut(a.post.status_detail, 60) + '"' };
}
for (let again = true; again;) { again = false; for (const s of ALL) if (!s.status && s.starter.kind === 'session' && s.starter.by.status && s.starter.by.status.word === 'finished' && s.starter.by.lastT >= s.lastT) { s.status = { word: 'finished', how: 'worked out', rule: 'its starter is done', since: s.lastRec, why: 'the session that started it finished after it stopped' }; again = true; } }
for (const s of ALL) { if (s.status) continue; const idle = (NOW - s.lastT) / MIN;
  if (!s.lastT) s.status = { word: 'not known', how: 'not known', rule: 'no record', since: 0, why: 'no record to tell' };
  else if (idle < X) s.status = { word: 'quiet', how: 'worked out', rule: 'just stopped', since: s.lastRec, why: 'its turn ended ' + ago(s.lastT) + ', not said done; under the ' + X + ' min after which pauses are rarely picked up' };
  else s.status = { word: 'abandoned', how: 'worked out', rule: 'left unfinished', since: s.lastRec, why: 'stopped ' + ago(s.lastT) + ', not said done, nothing asked, nothing under it, nobody took over' }; }

// ---- 5. boxes of the first page: every session you started (or whose starter is not known) holds all that came of it -
const WORDS = ['working', 'waits for you', 'quiet', 'finished', 'abandoned', 'not known']; const cls = w => 's-' + w.split(' ')[0];
const members = r => { const out = []; (function go(s) { out.push(s); s.children.sort((a, b) => a.t0 - b.t0).forEach(go); })(r); return out; };
const roots = ALL.filter(s => s.starter.kind !== 'session').sort((a, b) => a.t0 - b.t0);
const boxes = roots.map(r => { const mem = members(r); let holder = r; while (holder.takenBy && mem.includes(holder.takenBy)) holder = holder.takenBy;
  return { r, mem, holder, handed: mem.filter(s => s !== r && s.takes && mem.includes(s.takes.from)).length, helpers: mem.reduce((n, s) => n + s.helpers.length, 0) }; });
const boxOf = s => boxes.find(b => b.mem.includes(s));
let order = boxes.slice(); for (const b of boxes) if (b.r.takes && boxOf(b.r.takes.from) && boxOf(b.r.takes.from) !== b) { order = order.filter(x => x !== b); order.splice(order.indexOf(boxOf(b.r.takes.from)) + 1, 0, b); b.after = boxOf(b.r.takes.from); }
const countsOf = list => WORDS.map(w => [w, list.filter(s => !s.hidden && s.status.word === w).length]).filter(x => x[1]);
const today = S; const total = countsOf(today);

// ---- 6. the counts, and every statement the page makes with the record under it ------------------------------------
const cnt = { sessions: today.length, files: M.sessions.length, secondFiles: contOf.size,
  starter: { recorded: today.filter(s => s.starter.how === 'recorded').length, byYou: today.filter(s => s.starter.kind === 'you').length, bySession: today.filter(s => s.starter.kind === 'session').length,
    bothRecordsAgree: today.filter(s => s.starter.kind === 'session' && s.starter.both).length, byASessionNotOfToday: today.filter(s => s.starter.kind === 'session' && s.starter.by.hidden).length, workedOut: 0, notKnown: today.filter(s => s.starter.kind === 'unknown').length },
  takeOver: { workedOut: today.filter(s => s.takes).length, namesTheSession: today.filter(s => s.takes && /names/.test(s.takes.rule)).length, sameStarterJob: today.filter(s => s.takes && !/names/.test(s.takes.rule)).length },
  status: { recorded: today.filter(s => s.status.how === 'recorded').length, workedOut: today.filter(s => s.status.how === 'worked out').length, notKnown: today.filter(s => s.status.how === 'not known').length, words: Object.fromEntries(WORDS.map(w => [w, today.filter(s => s.status.word === w).length])) },
  params: { G_minutes: G, G_basis: 'all but two of the ' + gapsOver1 + ' silences over a minute seen inside turns today are shorter', X_minutes: X, X_basis: '95 % of the ' + pausesAll.length + ' pauses between turns that were picked up again today are shorter' },
  oldPage: (() => { const top = D.sessions.filter(s => !s.parent).map(s => { const f = M.sessions.find(f => f.s === s.id); return f ? sessOfFile.get(f.id) : null; }); const yours = new Set(top.filter(s => s && s.starter.kind === 'you')); return { boxes: D.sessions.length, drawnUnderYou: top.length, sessionsYouStarted: yours.size, secondFiles: top.filter(s => s && s.starter.kind === 'you').length - yours.size, startedByAnotherSession: top.filter(s => s && s.starter.kind === 'session').length }; })() };
writeFileSync(join(HERE, 'facts.json'), JSON.stringify({ asOf: new Date(NOW).toISOString(), counts: cnt, sessions: ALL.map(s => ({ id: s.s, files: s.files.map(short), title: s.title, today: !s.hidden,
  starter: { kind: s.starter.kind, by: s.starter.by ? s.starter.by.s : undefined, how: s.starter.how, record: s.starter.where },
  tookOverFrom: s.takes ? { from: s.takes.from.s, how: 'worked out', rule: s.takes.rule, record: s.takes.quote } : null,
  status: { word: s.status.word, how: s.status.how, rule: s.status.rule, record: s.status.why }, started: hm(s.t0), lastRecord: hm(s.lastT), helpers: s.helpers.length })) }, null, 1));

// ---- 7. the page ---------------------------------------------------------------------------------------------------
const W = 1870, H = 1494; const mark = how => how === 'recorded' ? '<span class="m rec" title="recorded">●</span>' : how === 'worked out' ? '<span class="m wo">◇</span>' : '<span class="m nk">?</span>';
const chip = (st, extra = '') => `<span class="chip ${cls(st.word)} ${st.how === 'recorded' ? 'rec' : st.how === 'worked out' ? 'wo' : 'nk'}">${esc(st.word)}${extra}</span>`;
const dots = list => '<div class="dots">' + list.map(s => `<i class="dot ${cls(s.status.word)}${s.hidden ? ' old' : ''}"></i>`).join('') + '</div>';
const countLine = list => countsOf(list).map(([w, n]) => `<b class="c ${cls(w)}">${n}</b> ${esc(w === 'waits for you' ? (n === 1 ? 'waits for you' : 'wait for you') : w)}`).join(' · ');
const startedLine = s => s.starter.kind === 'you' ? `${mark('recorded')} started by you, ${hm(s.t0)}` : s.starter.kind === 'session' ? `${mark('recorded')} started by “${esc(cut(s.starter.by.title, 34))}”, ${hm(s.t0)}` : `${mark('not known')} starter not known`;
function boxHtml(b, x, y, w, h, opts = {}) { const st = b.holder.status; const r = b.r; const n = b.mem.filter(s => !s.hidden).length; const old = b.mem.filter(s => s.hidden).length;
  const sub2 = b.holder !== r ? `<div class="sub">${mark('worked out')} handed on ${b.handed} time${b.handed === 1 ? '' : 's'}${b.mem.includes(b.holder) && b.holder.status.word !== 'finished' ? '; now “' + esc(cut(b.holder.title, 44)) + '”' : ''}</div>` : '';
  const took = r.takes && opts.showTook !== false ? `<div class="sub">${mark('worked out')} took over from the box on its left (${/names/.test(r.takes.rule) ? 'its ' + esc(r.takes.quote.split(': "')[0]) + ' names a session in that box as the one it follows' : 'its ' + esc(r.takes.quote.split(': "')[0]) + ' says “' + esc(cut(r.takes.quote.replace(/^[^"]*"/, '').replace(/"$/, ''), 42)) + '”'})</div>` : '';
  const inside = `<div class="inside"><span class="open">⊞</span> <b>${n} session${n === 1 ? '' : 's'}</b> · ${b.helpers} helpers${dots(b.mem)}<div class="cl">${countLine(b.mem)}${old ? ' <span class="oldnote">(faded: yesterday’s)</span>' : ''}</div></div>`;
  return `<div class="box ${cls(st.word)}b${r.hidden ? ' oldbox' : ''}" style="left:${x}px;top:${y}px;width:${w}px;height:${h}px"><i class="bar ${cls(st.word)}"></i>
<div class="t">${esc(r.title)}</div><div class="sub">${opts.inset ? mark('recorded') + ' started by the box above, ' + hm(r.t0) : startedLine(r)}${r.hidden ? ' <span class="oldnote">(yesterday’s session)</span>' : ''}</div>${took}${sub2}
<div>${chip(st, st.since ? ` <small>since ${hm(st.since)}</small>` : '')}</div><div class="why">${mark(st.how)} ${esc(st.why)}</div>${inside}</div>`; }

const BW = 262, BY = 286, BH = 344, GAP = 22, TGAP = 150; let x = Math.round((W - (order.length * BW + (order.length - 1) * GAP + order.filter(b => b.after).length * (TGAP - GAP))) / 2);
const youX = W / 2, youY = 206, busY = 264; let boxesHtml = '', svg = '';
for (const b of order) { if (b.after) x += TGAP - GAP; b.x = x; boxesHtml += boxHtml(b, x, BY, BW, BH); const cx = x + BW / 2;
  if (b.r.starter.kind === 'you') svg += `<path class="ln rec" d="M${youX} ${youY + 36} V${busY} H${cx} V${BY}"/>`; else svg += `<path class="ln nk" d="M${cx} ${BY - 26} V${BY}"/><text x="${cx + 8}" y="${BY - 10}" class="q">? starter not known</text>`;
  if (b.after) { const ax = b.after.x + BW, ay = BY + 96; svg += `<path class="ln wo arrow" d="M${ax + 4} ${ay} H${x - 8}"/><rect x="${ax + 31}" y="${ay - 36}" width="88" height="24" rx="12" class="tag"/><text x="${ax + 75}" y="${ay - 19}" class="tagt">took over</text><text x="${ax + 75}" y="${ay + 20}" class="tags">◇ worked out,</text><text x="${ax + 75}" y="${ay + 36}" class="tags">see the box</text>`; }
  x += BW + GAP; }

// the opened group: the box with the most sessions that is not a plain row of take-overs
const openBox = boxes.filter(b => b.holder === b.r).sort((a, b) => b.mem.length - a.mem.length)[0]; const IY = 660, IX = 30, IW = 990, IH = 490;
const kids = openBox.r.children.slice().sort((a, b) => a.t0 - b.t0); const kb = kids.map(k => { const mem = members(k); let holder = k; while (holder.takenBy && mem.includes(holder.takenBy)) holder = holder.takenBy; return { r: k, mem, holder, handed: mem.filter(s => s !== k && s.takes && mem.includes(s.takes.from)).length, helpers: mem.reduce((n, s) => n + s.helpers.length, 0) }; });
const KW = 300, KH = 340, KY = IY + 134, KGAP = 140; const kx0 = IX + 30; let inset = `<div class="card" style="left:${IX}px;top:${IY}px;width:${IW}px;height:${IH}px"></div>
<div class="h2" style="left:${IX + 20}px;top:${IY + 12}px"><span class="open">⊞</span> Inset: the box “${esc(openBox.r.title)}” opened, one layer in</div>
<div class="rootmini ${cls(openBox.r.status.word)}b" style="left:${kx0 + KW + KGAP / 2 - 190}px;top:${IY + 48}px;width:380px"><i class="bar ${cls(openBox.r.status.word)}"></i><b>${esc(openBox.r.title)}</b> ${chip(openBox.r.status)}</div>`;
const rootCx = kx0 + KW + KGAP / 2, rootBot = IY + 48 + 46, kbus = KY - 18;
kb.forEach((b, i) => { const kx = kx0 + i * (KW + KGAP); b.x = kx; inset += boxHtml(b, kx, KY, KW, KH, { showTook: true, inset: true }); svg += `<path class="ln rec" d="M${rootCx} ${rootBot} V${kbus} H${kx + KW / 2} V${KY}"/>`;
  if (b.r.takes && kb.some(o => o.r === b.r.takes.from)) { const o = kb.find(o => o.r === b.r.takes.from); const ax = o.x + KW, ay = KY + 70; svg += `<path class="ln wo arrow" d="M${ax + 4} ${ay} H${kx - 8}"/><rect x="${ax + 26}" y="${ay - 36}" width="88" height="24" rx="12" class="tag"/><text x="${ax + 70}" y="${ay - 19}" class="tagt">took over</text>`; } });
inset += `<div class="note" style="left:${kx0 + 2 * KW + KGAP + 24}px;top:${IY + 60}px;width:${IW - (2 * KW + KGAP + 74)}px"><b>Layers.</b> A box holds everything that came of the session. Opening shows only what it started itself; each of those is again one box.<br><br>Every small square is one session further in, coloured by its state. A square leads straight to that session.<br><br>${mark('recorded')} lines down: started (launch record).<br>${mark('worked out')} arrows across: took over (from the wording).</div>`;

// the hooks block (from the tool's own data, as saved)
const hk = {}; for (const e of D.events) if (e.t >= D.replayStart && /^hook:/.test(e.part)) { const p = hk[e.part] = hk[e.part] || { passed: 0, refused: 0, failed: 0 }; p[e.result] = (p[e.result] || 0) + (e.n || 1); }
const hname = id => { const p = D.parts.find(p => p.id === id); return p ? p.name : id.replace('hook:', '').replace(/-/g, ' ').replace(/^./, c => c.toUpperCase()); };
const hooks = Object.entries(hk).map(([id, v]) => ({ name: hname(id), ...v })).sort((a, b) => (b.refused + b.failed) - (a.refused + a.failed) || b.passed - a.passed); const hmax = Math.max(...hooks.map(h => h.refused + h.failed), 1);
const HX = 1040, HW = 800; const dataAt = hm(D.madeMs);
let hooksHtml = `<div class="card" style="left:${HX}px;top:${IY}px;width:${HW}px;height:${IH}px;padding:12px 20px"><div class="h2s">Hooks today <span class="sub">${mark('recorded')} the hooks' own logs, as the tool read them at ${dataAt}</span></div>
<div class="hrow hhead"><span>hook</span><span>stopped a call (refused · failed)</span><span>let through</span></div>` + hooks.map(h => `<div class="hrow"><span class="hn">${esc(h.name)}</span><span class="hbar"><i class="r" style="width:${Math.round(h.refused / hmax * 330)}px"></i><i class="f" style="width:${Math.round(h.failed / hmax * 330)}px"></i><em>${h.refused ? h.refused + ' refused' : ''}${h.refused && h.failed ? ' · ' : ''}${h.failed ? h.failed + ' failed' : ''}${!h.refused && !h.failed ? 'none' : ''}</em></span><span class="hp">${h.passed.toLocaleString('en-US')}</span></div>`).join('') + '</div>';

// legend
const n = cnt; const wcount = w => n.status.words[w];
const LY = IY + IH + 16, LH = 212; const legend = `<div class="card" style="left:30px;top:${LY}px;width:720px;height:${LH}px;padding:12px 20px"><div class="h2s">How each thing on the page is known</div>
<div class="lg"><svg width="64" height="18"><path d="M2 9 H62" class="ln rec"/></svg><span class="chip s-finished rec sm">word</span> <span class="lt">${mark('recorded')} <b>recorded</b>: read in a file (a launch record, or a first message typed by you)</span></div>
<div class="lg"><svg width="64" height="18"><path d="M2 9 H62" class="ln wo"/></svg><span class="chip s-finished wo sm">word</span> <span class="lt">${mark('worked out')} <b>worked out</b>: by a named rule; the record it used is shown beside it</span></div>
<div class="lg"><svg width="64" height="18"><path d="M32 2 V16" class="ln nk"/><text x="38" y="14" class="q">?</text></svg><span class="chip s-unknown nk sm">word</span> <span class="lt">${mark('not known')} <b>not known</b>: a loose stub with a question mark, never a line from you (none today)</span></div>
<div class="lgn">Today: who started it is recorded for ${n.starter.recorded} of ${n.sessions} sessions (${n.starter.byYou} by you, ${n.starter.bySession} by another session), worked out for 0, not known for ${n.starter.notKnown}. Took over: worked out for ${n.takeOver.workedOut}. Today's tool draws ${n.oldPage.drawnUnderYou} boxes under you: ${n.oldPage.sessionsYouStarted} are sessions you started, ${n.oldPage.secondFiles} is a second file of one of them, ${n.oldPage.startedByAnotherSession} was started by yesterday's session.</div></div>
<div class="card" style="left:770px;top:${LY}px;width:1070px;height:${LH}px;padding:12px 20px"><div class="h2s">The five status words and the rule behind each <span class="sub">(${n.status.recorded} recorded, ${n.status.workedOut} worked out, ${n.status.notKnown} not known today)</span></div>
<div class="st"><span class="chip s-working wo sm">working</span><span>in a turn, and its last record is under ${G} min old</span><b>${wcount('working')}</b></div>
<div class="st"><span class="chip s-waits wo sm">waits for you</span><span>its last turn ended with a question or a step for you, no message from you since, nobody took the job over</span><b>${wcount('waits for you')}</b></div>
<div class="st"><span class="chip s-quiet wo sm">quiet</span><span>idle but alive: its turn is over and sessions or helpers under it still work (or it stopped under ${X} min ago)</span><b>${wcount('quiet')}</b></div>
<div class="st"><span class="chip s-finished wo sm">finished</span><span>its purpose is over: archived (recorded), or said done, or handed over, or the session that started it is done</span><b>${wcount('finished')}</b></div>
<div class="st"><span class="chip s-abandoned wo sm">abandoned</span><span>stopped over ${X} min ago, not said done, nothing asked of you, nothing under it, nobody took over</span><b>${wcount('abandoned')}</b></div></div>`;

const asOf = hm(NOW); const verdict = total.map(([w, c]) => `<span class="v"><i class="dot ${cls(w)}"></i><b>${c}</b> ${esc(w === 'waits for you' && c > 1 ? 'wait for you' : w)}</span>`).join('') + (wcount('abandoned') ? '' : '<span class="v dim"><b>0</b> abandoned</span>') + (wcount('not known') ? '' : '<span class="v dim"><b>0</b> not known</span>');
const html = `<!doctype html><html><head><meta charset="utf-8"><title>Session tool: first page, proof of concept</title><style>
*{box-sizing:border-box}body{margin:0;width:${W}px;height:${H}px;background:#f3f4f7;font-family:"Segoe UI",system-ui,sans-serif;color:#1b2230;position:relative;overflow:hidden}
.card{position:absolute;background:#fff;border:1px solid #d6dae2;border-radius:12px}
h1{position:absolute;left:34px;top:14px;margin:0;font-size:26px;font-weight:650}h1 small{font-size:16px;font-weight:400;color:#566072;margin-left:14px}
.verdict{position:absolute;right:34px;top:20px;font-size:17px}.v{margin-left:22px}.v .dot{display:inline-block;vertical-align:-2px;margin-right:7px}.v.dim{color:#8a93a3}
.ctl{left:30px;top:66px;width:1810px;height:112px;display:flex;align-items:center;gap:18px;padding:0 22px}
.ctl-lab{font-size:17px;font-weight:650}.stepb{border:1.5px solid #2b3345;border-radius:9px;padding:8px 14px;font-size:16px;font-weight:650;text-align:center;line-height:1.2;background:#fff}
.stepb small,.seg small{display:block;font-size:12.5px;font-weight:400;color:#566072}.stepb.off{border-color:#c3c8d2;color:#9aa2b0;background:#f3f4f7}.stepb.off small{color:#8a93a3}
.grp{position:relative;border-radius:12px;padding:26px 14px 10px;display:flex;align-items:center}.grp.solid{border:2px solid #2b3345}.grp.dash{border:2px dashed #9aa2b0;background:#fafbfc}
.grp-lab{position:absolute;left:14px;top:5px;white-space:nowrap;font-size:12.5px;letter-spacing:.3px;text-transform:uppercase;font-weight:650;color:#2b3345}.grp.dash .grp-lab{color:#6b7484}
.seg{border:1.5px solid #2b3345;border-radius:8px;padding:6px 14px;font-size:16px;font-weight:650;background:#fff;text-align:center;line-height:1.2;min-width:150px}.seg.on{background:#1f2a44;color:#fff}.seg.on small{color:#cfd6e6}
.seg.ghost{border:1.5px dashed #9aa2b0;color:#8a93a3;background:transparent}.rail{width:30px;height:0;border-top:2px solid #2b3345}.rail.far{width:26px;border-top:2px dotted #9aa2b0}
.picked{margin-left:auto;font-size:14px;color:#3d4656;line-height:1.35;max-width:330px}
.you{position:absolute;left:${youX - 62}px;top:${youY}px;width:124px;height:36px;border-radius:18px;background:#1f2a44;color:#fff;font-size:18px;font-weight:650;text-align:center;line-height:36px}
.box{position:absolute;background:#fff;border:1.5px solid #c3c9d4;border-radius:11px;padding:11px 12px 8px 21px;overflow:hidden;display:flex;flex-direction:column}
.bar{position:absolute;left:0;top:0;bottom:0;width:9px}.t{font-weight:650;font-size:17px;line-height:1.22}
.sub{font-size:13px;color:#4b5565;margin-top:3px;line-height:1.3;font-weight:400}.oldnote{color:#7a8394;font-style:italic}
.chip{display:inline-block;font-size:16px;font-weight:650;padding:2px 11px 3px;border-radius:15px;margin-top:8px;white-space:nowrap}.chip small{font-size:13px;font-weight:400}
.chip.rec{border:2px solid currentColor}.chip.wo{border:2px dashed currentColor}.chip.nk{border:2px dotted #666}.chip.sm{font-size:14px;margin-top:0;padding:1px 9px 2px}
.why{font-size:13px;color:#333c4b;margin-top:6px;line-height:1.32;display:-webkit-box;-webkit-line-clamp:3;-webkit-box-orient:vertical;overflow:hidden}
.inside{margin-top:auto;border-top:1px solid #dfe3ea;padding-top:7px;font-size:14px}.open{display:inline-block;font-size:17px;line-height:14px;color:#1f2a44;font-weight:700}
.dots{display:flex;flex-wrap:wrap;gap:3px;margin:6px 0 4px}.dot{width:14px;height:14px;border-radius:3px;display:inline-block}.dot.old{opacity:.45;outline:1.5px dashed #5b6576;outline-offset:-1px}
.cl{font-size:13px;color:#333c4b;line-height:1.35}.c{font-weight:700}
.s-working{color:#1848c4;background:#dce8ff}.s-waits{color:#9a3a06;background:#ffe3bd}.s-quiet{color:#465166;background:#e6e9ef}.s-finished{color:#17653a;background:#daf2e2}.s-abandoned{color:#8a1c1c;background:#f7d9d9}.s-not,.s-unknown{color:#555;background:repeating-linear-gradient(45deg,#fff,#fff 4px,#e9e9e9 4px,#e9e9e9 8px)}
i.s-working,.dot.s-working{background:#2f6bea}i.s-waits,.dot.s-waits{background:#f08a00}i.s-quiet,.dot.s-quiet{background:#98a3b5}i.s-finished,.dot.s-finished{background:#58b77b}i.s-abandoned,.dot.s-abandoned{background:#c22626}.dot.s-not{background:#fff;outline:1.5px dotted #666}
b.c.s-working,b.c.s-waits,b.c.s-quiet,b.c.s-finished,b.c.s-abandoned{background:none}
.s-waitsb{border-color:#f08a00;border-width:2.5px;background:#fffaf2}.s-workingb{border-color:#2f6bea;border-width:2px}.oldbox{background:#fafafb}.oldbox .t{color:#566072}
.m{font-size:11px;vertical-align:1px;margin-right:2px}.m.rec{color:#1f2a44}.m.wo{color:#1f2a44;font-size:12px}.m.nk{color:#666;font-weight:700;font-size:13px}
svg.ov{position:absolute;left:0;top:0;pointer-events:none}.ln{fill:none;stroke:#2b3345;stroke-width:2.2}.ln.wo{stroke-dasharray:7 5}.ln.nk{stroke:#777;stroke-dasharray:2 4}
.arrow{marker-end:url(#ah)}.tag{fill:#fff;stroke:#2b3345;stroke-width:1.6;stroke-dasharray:5 4}.tagt{font-size:14px;font-weight:650;text-anchor:middle;fill:#1b2230}.tags{font-size:12.5px;text-anchor:middle;fill:#4b5565}.q{font-size:13px;fill:#555}
.h2{position:absolute;font-size:18px;font-weight:650}.h2s{font-size:18px;font-weight:650;margin-bottom:8px}.h2s .sub{margin-left:10px}
.rootmini{position:absolute;height:46px;border:1.5px solid #c3c9d4;border-radius:10px;background:#fff;padding:7px 12px 0 20px;font-size:15.5px;overflow:hidden;white-space:nowrap}.rootmini .chip{margin:0 0 0 8px;font-size:14px}
.note{position:absolute;font-size:13.5px;line-height:1.4;color:#333c4b}
.hrow{display:grid;grid-template-columns:150px 1fr 90px;align-items:center;height:30px;font-size:15px;border-top:1px solid #edf0f4}.hhead{font-size:12.5px;color:#6b7484;text-transform:uppercase;letter-spacing:.3px;border-top:0;height:24px}.hn{font-weight:650}
.hbar{display:flex;align-items:center}.hbar i{display:inline-block;height:15px}.hbar .r{background:#f08a00;border-radius:3px 0 0 3px}.hbar .f{background:#c22626;border-radius:0 3px 3px 0}.hbar em{font-style:normal;font-size:14px;margin-left:9px;color:#333c4b}.hp{text-align:right;color:#566072}
.lg{display:flex;align-items:center;gap:10px;font-size:14px;height:31px}.lg b{margin-right:2px}.lgn{font-size:13.5px;color:#333c4b;margin-top:7px;line-height:1.4;border-top:1px solid #edf0f4;padding-top:7px}
.st .chip{justify-self:start}.lt{white-space:nowrap}.st{display:grid;grid-template-columns:150px 1fr 34px;align-items:center;height:30px;font-size:14.5px;border-top:1px solid #edf0f4}.st b{text-align:right;font-size:16px}
.foot{position:absolute;left:34px;top:${LY + LH + 14}px;font-size:14.5px;color:#333c4b;line-height:1.55}
</style></head><body>
<h1>Sessions<small>Tuesday 1 December 2026 · read from the files at ${asOf} · ${n.sessions} sessions of today</small></h1><div class="verdict">${verdict}</div>
<div class="card ctl"><span class="ctl-lab">View</span>
<span class="stepb off">◀ Wider<small>nothing wider than step 1</small></span>
<span class="grp solid"><span class="grp-lab">change this page at once</span><span class="seg on">1 · All sessions<small>you are here</small></span><span class="rail"></span><span class="seg">2 · Hooks<small>which session each hook stopped</small></span></span>
<span class="rail far"></span>
<span class="grp dash"><span class="grp-lab">need a session: click a box first</span><span class="seg ghost">3 · One session<small>pick a box first</small></span><span class="rail far"></span><span class="seg ghost">4 · Its files<small>pick a box first</small></span></span>
<span class="stepb">Narrower ▶<small>goes to step 2 · Hooks</small></span>
<span class="picked"><b>One ladder, four steps.</b> Wider and Narrower move one step along it. Steps 3 and 4 light up once a box is picked. Picked now: none.</span></div>
<div class="card" style="left:30px;top:190px;width:1810px;height:${BY + BH + 14 - 190}px"></div><div class="you">You</div>
${boxesHtml}${inset}${hooksHtml}${legend}
<svg class="ov" width="${W}" height="${H}"><defs><marker id="ah" markerWidth="10" markerHeight="10" refX="8" refY="5" orient="auto"><path d="M1 1 L9 5 L1 9" fill="none" stroke="#2b3345" stroke-width="1.8"/></marker></defs>${svg}</svg>
<div class="foot"><b>Not drawn, because a still picture cannot show it:</b><br>1. Dragging: every box, the hooks block too, can be pulled to where you want it; its lines follow and the placement is kept.<br>2. Your place on the page: changing the view updates the page where you are; nothing jumps to the top.<br>3. History: it uses the same closed boxes, so it shows less at once, and larger.</div>
</body></html>`;
writeFileSync(join(HERE, 'page.html'), html);

// ---- console: what was worked out -----------------------------------------------------------------------------------
console.log('as of', asOf, '| G', G, 'min | X', X, 'min (pauses ' + pausesAll.length + ') | counts', JSON.stringify(cnt.starter), JSON.stringify(cnt.takeOver), JSON.stringify(cnt.status));
for (const b of order) console.log('BOX', b.r.s, JSON.stringify(b.r.title), 'members', b.mem.length, 'holder', b.holder.s, b.holder.status.word, 'handed', b.handed, 'helpers', b.helpers, b.after ? 'after ' + b.after.r.s : '');
for (const s of ALL) console.log(s.s, hm(s.t0), hm(s.lastT), (s.hidden ? 'OLD ' : '') + s.starter.kind + (s.starter.by ? ':' + s.starter.by.s : '') + (s.starter.both ? '+app' : ''), '|', s.takes ? 'takes ' + s.takes.from.s + ' [' + s.takes.quote.slice(0, 50) + ']' : '-', '|', s.status.word, '/', s.status.rule, '|', cut(s.title, 40));
