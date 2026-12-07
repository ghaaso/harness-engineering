// Draws the static pictures of the session tool's repaired screens from one reading of the tool's data
// (data.json, read 2026-12-08 02:58:38 local) and from measured.json (measure.mjs). Writes screens/*.html and
// facts.json: every statement a screen makes, how it is known and the record under it.
// Nothing here is the tool: no screen is built, the pictures are not interactive.
import fs from 'fs'; import path from 'path';
const here = path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1'));
const d = JSON.parse(fs.readFileSync(path.join(here, 'data.json'), 'utf8'));
const m = JSON.parse(fs.readFileSync(path.join(here, 'measured.json'), 'utf8'));
fs.mkdirSync(path.join(here, 'screens'), { recursive: true });

// ---------- facts ----------
const READ = d.madeMs, TZ = 5 * 3600e3;
const S = Object.fromEntries(d.sessions.map(s => [s.id, s])), M = m.sessions;
const esc = s => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const ms = t => typeof t === 'number' ? t : Date.parse(t);
const DAYS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
const clock = t => { const x = new Date(ms(t) + TZ); return String(x.getUTCHours()).padStart(2, '0') + ':' + String(x.getUTCMinutes()).padStart(2, '0'); };
const when = t => { const x = new Date(ms(t) + TZ), r = new Date(READ + TZ); return (x.getUTCDate() === r.getUTCDate() ? '' : DAYS[x.getUTCDay()] + ' ') + clock(t); };
const ago = t => { const n = Math.round((READ - ms(t)) / 60000); return n < 60 ? n + ' min' : Math.floor(n / 60) + ' h ' + String(n % 60).padStart(2, '0') + ' min'; };
const Mt = n => (n / 1e6 >= 10 ? (n / 1e6).toFixed(1) : (n / 1e6).toFixed(n / 1e6 < 0.95 ? 2 : 1)) + ' M';
const NAME = {
  e3838c4f: 'Session tool Rust migration orchestration', '4823c588': 'Harness architecture v2 design gaps',
  '105f73d5': 'Session tool screens from real sessions', ac010da2: 'Session tool repair under the screen',
  '0cc9281a': 'Trial of the session tool as a new operator', e3e10580: 'Rust or C++ for each part of the session tool',
  '6368d9f3': 'An assistant inside the session tool, yes or no', ea63a51b: 'Get and store the lost genetics and chemistry',
  c44b17e7: 'Get and store what the session tree lost', '1bf6598b': 'Get and store what the kit’s other fields lost',
  '56f1e498': 'Read the lost genetics and chemistry texts', f63f1085: 'Read the session tree’s lost texts, group 1',
  c0d9c864: 'Read the kit’s other fields’ lost texts', d7381d54: 'Side chat', '0a4f6d29': 'Model build, preparation stage',
  '47075aa1': 'Model build, top session 3' };
// the title rule: the session's own title with the kind of job taken off the front and the first letter raised
for (const id in NAME) { const t = (M[id].title || '').replace(/^[a-z-]+:\s*/, ''); const want = NAME[id].replace(/’/g, "'");
  if (t.charAt(0).toUpperCase() + t.slice(1) !== want) throw new Error('title rule broken for ' + id + ': ' + t); }
const APPNAME = { '0cc9281a': 'tool-trial', e3e10580: 'tool-lang', '6368d9f3': 'tool-assist', '105f73d5': 'tool-picture', ac010da2: 'tool-under' };
for (const id in APPNAME) if (!(M[id].briefFirst || '').startsWith('Your name: ' + APPNAME[id] + '.')) throw new Error('app name not in brief: ' + id);
const lastWrap = id => M[id].wraps[M[id].wraps.length - 1];
const planOf = id => S[id].plan || [];
const stepNow = id => { const p = planOf(id); const i = p.findIndex(x => x.status === 'in_progress'); return i < 0 ? null : { n: i + 1, of: p.length, text: p[i].text }; };
const cap = id => M[id].cap ? M[id].cap.m * 1e6 : null;
const tok = id => S[id].tokensTotal;
const last24 = id => { let b = 0; for (const [t, v] of S[id].tokens) if (t <= d.replayEnd - 1440) b = v; return S[id].tokensTotal - b; };
const HAVD = '4823c588', STRM = 'e3838c4f';
const havdKids = ['ea63a51b', 'c44b17e7', '1bf6598b', '56f1e498', 'f63f1085', 'c0d9c864'];
const strmKids = ['0cc9281a', 'e3e10580', '6368d9f3', '105f73d5', 'ac010da2'];
const havdTree = tok(HAVD) + havdKids.reduce((a, id) => a + tok(id), 0);
const otherProjects = new Set(m.projects.map(p => p.folder.replace(/--claude-worktrees-.*$/, '')).filter(f => !/harness-engineering$/.test(f))).size;
const away = d.owner.away[d.owner.away.length - 1];          // the last stretch with no message from him
const awayFrom = Date.parse('2026-12-07T14:28:38.774Z'), awayTo = Date.parse('2026-12-07T21:52:57.105Z');   // his own messages, read in the two session files
if (Math.abs(awayFrom - (d.baseMs + away.left * 60000)) > 60000 || Math.abs(awayTo - (d.baseMs + away.back * 60000)) > 60000) throw new Error('away stretch does not match the reading');
const denies = m.hooks.filter(h => h.decision === 'deny');
const meter = JSON.parse(M[STRM].usage.text.slice(0, M[STRM].usage.text.indexOf('"extraUsage"')).replace(/,\s*$/, '') + '}}').plan.windows;
// which helper carries which label: the start call's result names the helper
const helperLabels = (() => { const out = {}; const dir = 'C:/Users/User/.claude/projects/C--Users-User-Documents-projects-harness-engineering/';
  const L = fs.readFileSync(dir + M.ea63a51b.file, 'utf8').split('\n'); const use = {};
  for (const l of L) { if (!l) continue; let r; try { r = JSON.parse(l); } catch { continue; } const c = r.message && Array.isArray(r.message.content) ? r.message.content : [];
    for (const b of c) { if (b.type === 'tool_use' && b.name === 'Agent') use[b.id] = b.input.description;
      if (b.type === 'tool_result' && use[b.tool_use_id]) { const t = JSON.stringify(b.content); const a = t.match(/agentId[^0-9a-f]{1,8}([0-9a-f]{6,})/); if (a) out[a[1].slice(0, 6)] = use[b.tool_use_id]; } } }
  return out; })();

// ---------- how a fact is known ----------
const FACTS = []; let SCREEN = '';
const reg = (how, says, record) => FACTS.push({ screen: SCREEN, says: String(says).replace(/<[^>]+>/g, ''), how, record });
const rec = (t, record) => { reg('recorded', t, record); return t; };
const wo = (t, rule) => { reg('worked out', t, rule); return `<span class="wo" title="Worked out: ${esc(rule)}">${t}</span>`; };
const nk = (t, why) => { reg('not known', t, why); return `<span class="nk"><i aria-hidden="true">?</i>${t}</span>`; };
const sw = (t, rule) => { reg('worked out', t, rule); return t; };
const says = (t, record) => { reg('the session says', t, record); return `<q>${esc(t)}</q>`; };

// ---------- marks ----------
const I = {
  work: '<svg class="mk" viewBox="0 0 16 16" aria-hidden="true"><circle cx="8" cy="8" r="6" fill="none" stroke="#cfe6d6" stroke-width="2.5"/><path d="M8 2a6 6 0 0 1 6 6" fill="none" stroke="#17783f" stroke-width="2.5" stroke-linecap="round"/></svg>',
  stop: '<svg class="mk" viewBox="0 0 16 16" aria-hidden="true"><rect x="1" y="1" width="14" height="14" rx="3.5" fill="#b42318"/><rect x="7" y="3.6" width="2" height="5.6" rx="1" fill="#fff"/><rect x="7" y="10.6" width="2" height="2" rx="1" fill="#fff"/></svg>',
  ask: '<svg class="mk" viewBox="0 0 16 16" aria-hidden="true"><path d="M2 3.5A2.5 2.5 0 0 1 4.5 1h7A2.5 2.5 0 0 1 14 3.5v5a2.5 2.5 0 0 1-2.5 2.5H8l-3.2 3v-3h-.3A2.5 2.5 0 0 1 2 8.5z" fill="#b45309"/><path d="M6.4 4.9a1.7 1.7 0 1 1 2.4 1.6c-.5.3-.8.6-.8 1.1" fill="none" stroke="#fff" stroke-width="1.3" stroke-linecap="round"/><circle cx="8" cy="9" r=".8" fill="#fff"/></svg>',
  fresh: '<svg class="mk" viewBox="0 0 16 16" aria-hidden="true"><circle cx="8" cy="8" r="4.5" fill="#1d4ed8"/></svg>',
  done: '<svg class="mk" viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5l3 3 6-7" fill="none" stroke="#6b675f" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>',
  chev: '<svg class="ch" viewBox="0 0 16 16" aria-hidden="true"><path d="M6 3.5l4.5 4.5L6 12.5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>',
  back: '<svg class="ch" viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3.5L5.5 8l4.5 4.5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>',
  you: '<svg viewBox="0 0 24 24" width="22" height="22" aria-hidden="true"><circle cx="12" cy="8.5" r="4" fill="#fff"/><path d="M4 21c0-4.4 3.6-7 8-7s8 2.6 8 7z" fill="#fff"/></svg>',
  find: '<svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><circle cx="7" cy="7" r="4.5" fill="none" stroke="currentColor" stroke-width="1.6"/><path d="M10.5 10.5L14 14" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/></svg>',
  box: '<svg class="mk" viewBox="0 0 16 16" aria-hidden="true"><rect x="1.5" y="1.5" width="13" height="13" rx="3" fill="#1d4ed8"/><path d="M4.5 8.3l2.3 2.3 4.6-5" fill="none" stroke="#fff" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>',
  minus: '<svg class="ch" viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8h9" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg>',
  plus: '<svg class="ch" viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8h9M8 3.5v9" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg>',
  ring: '<svg class="mk" viewBox="0 0 16 16" aria-hidden="true"><circle cx="8" cy="8" r="5.5" fill="none" stroke="#8d897f" stroke-width="1.6"/></svg>',
  half: '<svg class="mk" viewBox="0 0 16 16" aria-hidden="true"><circle cx="8" cy="8" r="5.5" fill="none" stroke="#8d897f" stroke-width="1.6"/><path d="M8 2.5a5.5 5.5 0 0 1 0 11z" fill="#8d897f"/></svg>',
};

// ---------- the page shell ----------
const CSS = `
:root{--bg:#f5f4f0;--surface:#fff;--ink:#1b1a17;--ink2:#4d4a44;--ink3:#69655d;--line:#d8d5cd;--soft:#ebe9e3;
 --blue:#1d4ed8;--work:#17783f;--stop:#b42318;--stopbg:#fdf0ee;--ask:#b45309;--askbg:#fff5e0;}
*{box-sizing:border-box}html{background:var(--bg)}
body{margin:0;font:16px/1.5 "Segoe UI",system-ui,sans-serif;color:var(--ink);background:var(--bg);-webkit-font-smoothing:antialiased}
h1,h2,h3,p{margin:0}button{font:inherit;color:inherit}
q{quotes:"“" "”";color:var(--ink2)}
.mk{width:16px;height:16px;flex:none}.ch{width:16px;height:16px;flex:none}
.wo{text-decoration:underline dotted #a39f95;text-decoration-thickness:1px;text-underline-offset:4px}
.nk{color:var(--ink2)}.nk i{display:inline-grid;place-items:center;width:18px;height:18px;margin-right:6px;border:1.5px dashed #8d897f;border-radius:50%;font:600 11px/1 "Segoe UI";color:var(--ink2);vertical-align:1px}
header{display:flex;align-items:center;gap:20px;height:60px;padding:0 32px;background:var(--surface);border-bottom:1px solid var(--line)}
.brand{font-weight:650;font-size:17px}
.scope{display:flex;align-items:center;gap:10px;font-size:14px;color:var(--ink2)}
.scope b{font-weight:600;color:var(--ink);padding:5px 10px;border:1px solid var(--line);border-radius:7px;background:var(--bg)}
nav{display:flex;gap:4px;margin-left:12px}
nav a{padding:8px 14px;border-radius:8px;font-size:15px;color:var(--ink2);text-decoration:none;display:flex;gap:8px;align-items:center}
nav a[aria-current]{background:var(--ink);color:#fff;font-weight:600}
nav a .n{font:600 12px/1 "Segoe UI";padding:3px 7px;border-radius:9px;background:var(--blue);color:#fff}
.grow{flex:1}
.find{display:flex;align-items:center;gap:8px;width:300px;height:38px;padding:0 12px;border:1px solid #b9b5ab;border-radius:8px;background:var(--surface);color:var(--ink3);font-size:15px}
.find kbd,.keys kbd{font:600 12px/1 "Segoe UI";padding:3px 6px;border:1px solid #b9b5ab;border-radius:5px;color:var(--ink2);background:var(--bg)}
.find span{flex:1}
.btn{display:inline-flex;align-items:center;gap:8px;height:38px;padding:0 16px;border-radius:8px;border:1px solid #b9b5ab;background:var(--surface);font-size:15px;font-weight:600;cursor:pointer}
.btn.pri{background:var(--ink);border-color:var(--ink);color:#fff}.btn.sm{height:32px;padding:0 12px;font-size:14px}
.live{display:flex;align-items:center;gap:8px;font-size:14px;color:var(--ink2);font-variant-numeric:tabular-nums}
.live::before{content:"";width:9px;height:9px;border-radius:50%;background:var(--work)}
main{padding:28px 48px 0}
.lab{font:600 15px/1.3 "Segoe UI";color:var(--ink2)}
h1{font:650 30px/1.2 "Segoe UI";letter-spacing:-.01em;margin-top:10px}
h1.amber{color:#8a3f05}
.sub{color:var(--ink2);margin-top:6px}
.item{display:flex;align-items:flex-start;gap:14px;margin-top:20px;padding:18px 20px;background:var(--stopbg);border:1.5px solid #e2a79f;border-radius:12px;max-width:1180px}
.item.q{background:var(--askbg);border-color:#e5b76a}
.item .mk{width:22px;height:22px;margin-top:3px}
.item h2{font:650 19px/1.3 "Segoe UI"}
.item p{color:var(--ink2);margin-top:4px}
.item .acts{display:flex;gap:10px;margin-top:14px;align-items:center}
.more{display:inline-flex;align-items:center;gap:6px;margin-top:16px;color:var(--blue);font-weight:600;text-decoration:none}
.map{position:relative;margin-top:14px}
.map svg.ln{position:absolute;inset:0;width:100%;height:100%;overflow:visible}
.ln path{fill:none;stroke:#a5a198;stroke-width:1.5}.ln path.dash{stroke-dasharray:5 5}
.node{position:absolute;background:var(--surface);border:1px solid var(--line);border-radius:10px;padding:12px 14px;overflow:hidden}
.node h3{font:600 16px/1.3 "Segoe UI";display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden}
.node .st{display:flex;align-items:center;gap:7px;margin-top:7px;font-size:15px;color:var(--ink2);white-space:nowrap}
.node .st b{font-weight:600;color:var(--ink)}
.node .step{margin-top:3px;font-size:14.5px;color:var(--ink3);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.node.halt{border:1.5px solid #dc9a91;background:var(--stopbg)}.node.halt .st b{color:var(--stop)}
.node.sel{outline:2px solid var(--blue);outline-offset:3px}
.node.work .st b{color:var(--work)}.node.fresh .st b{color:var(--blue)}
.node.old{background:transparent}.node.old h3{font-weight:500;color:var(--ink2)}
.fold{position:absolute;display:flex;align-items:center;justify-content:space-between;gap:8px;padding:0 14px;border:1px solid var(--line);border-radius:10px;font-size:15px;color:var(--ink2);background:transparent}
.fold b{color:var(--blue);font-weight:600}
.you{position:absolute;display:flex;align-items:center;gap:10px;font-weight:600}
.you i{display:grid;place-items:center;width:40px;height:40px;border-radius:50%;background:var(--ink)}
footer{display:flex;align-items:center;gap:28px;margin:22px 48px 0;padding:14px 0 18px;border-top:1px solid var(--line);font-size:14px;color:var(--ink3)}
footer .k{display:flex;align-items:center;gap:8px}footer .k svg{width:34px;height:8px}
.keys{display:flex;gap:16px;align-items:center}
.crumb{display:flex;align-items:center;gap:8px;font-size:15px;color:var(--ink2)}.crumb a{color:var(--blue);text-decoration:none;font-weight:600}
.bar{height:8px;border-radius:4px;background:#e4e1d9;overflow:hidden}.bar i{display:block;height:100%;background:#4b6fd6;border-radius:4px}.bar.hot i{background:#c2620a}
.tk{display:flex;justify-content:space-between;font-size:14px;color:var(--ink3);margin-top:5px;font-variant-numeric:tabular-nums}
.tk b{color:var(--ink);font-weight:600}
.panel{background:var(--surface);border:1px solid var(--line);border-radius:12px;padding:24px 26px}
.panel h2{font:650 21px/1.25 "Segoe UI"}
.sec{margin-top:22px}.sec h4{margin:0 0 8px;font:600 14.5px/1.3 "Segoe UI";color:var(--ink2)}
.how{margin-top:10px;padding:12px 14px;border-radius:8px;background:var(--bg);font-size:14.5px;color:var(--ink2)}
.how b{color:var(--ink)}
ul.plain{list-style:none;margin:0;padding:0}ul.plain li{display:flex;gap:9px;align-items:flex-start;padding:3px 0}ul.plain li .mk{margin-top:4px}
.row{display:grid;grid-template-columns:92px 190px 1fr 24px;gap:16px;align-items:start;padding:16px 4px;border-top:1px solid var(--line)}
.row .t{font-variant-numeric:tabular-nums;color:var(--ink2)}
.row .w{display:flex;gap:8px;align-items:center;font-weight:600}.row .w .mk{margin-top:1px}
.row h3{font:600 16px/1.35 "Segoe UI"}.row p{color:var(--ink2);margin-top:3px;max-width:1080px}
.row .ch{color:var(--ink3);margin-top:4px}
.grp{margin-top:28px}.grp>h2{font:650 19px/1.3 "Segoe UI";display:flex;gap:10px;align-items:center;margin-bottom:10px}
.grp>h2 small{font:400 15px/1.3 "Segoe UI";color:var(--ink2)}
.two{display:grid;grid-template-columns:1fr 480px;gap:36px;align-items:start;margin-top:22px}
table{border-collapse:collapse;width:100%;font-size:15px}th{text-align:left;font:600 13px/1.2 "Segoe UI";color:var(--ink3);padding:8px 12px 8px 0;border-bottom:1px solid var(--line)}
td{padding:9px 12px 9px 0;border-bottom:1px solid var(--soft);vertical-align:top}td.n{font-variant-numeric:tabular-nums;white-space:nowrap;color:var(--ink2)}
.hookw{font:14px/1.5 Consolas,monospace;color:var(--ink2);background:var(--bg);padding:12px 14px;border-radius:8px;margin:10px 0 14px}
.rr{display:grid;grid-template-columns:1fr 150px 190px 330px 24px;gap:18px;align-items:center;padding:16px 4px;border-top:1px solid var(--line)}
.rr h3{font:600 16px/1.35 "Segoe UI"}.rr small{display:block;font-size:14px;color:var(--ink3);font-weight:400}
.rr .c{color:var(--ink2);font-variant-numeric:tabular-nums}
.open{border:1px solid var(--line);border-radius:12px;background:var(--surface);padding:6px 20px 16px;margin-top:6px}
.open .rr{border-top:0}
.trow{display:grid;grid-template-columns:430px 1fr 150px;gap:20px;align-items:center;padding:9px 0}
.trow .nm{font-size:15px}.trow .v{font-size:14px;color:var(--ink2);text-align:right;font-variant-numeric:tabular-nums}.trow .v b{color:var(--ink)}
.trow.top .nm{font-weight:650;font-size:17px}.trow.top .bar{height:12px;border-radius:6px}
.drop{position:absolute;right:230px;top:6px;width:640px;background:var(--surface);border:1px solid #b9b5ab;border-radius:12px;box-shadow:0 12px 32px #1b1a1722;padding:8px}
.drop .r{display:grid;grid-template-columns:1fr auto;gap:4px 16px;padding:11px 12px;border-radius:8px}.drop .r.on{background:#eef2fd}
.drop .r h3{font:600 15.5px/1.3 "Segoe UI"}.drop .r small{font-size:13.5px;color:var(--ink3)}.drop .r .s{font-size:14px;color:var(--ink2);display:flex;gap:6px;align-items:center}
.drop mark{background:#fde9a8;color:inherit;border-radius:2px}
.drop .ft{margin-top:6px;padding:12px;border-top:1px solid var(--line);font-size:14px;color:var(--ink2)}
.ho{display:grid;grid-template-columns:22px 1fr;gap:12px;padding:12px 0;border-top:1px solid var(--soft)}.ho .mk{margin-top:4px}
.ho h3{font:600 16px/1.35 "Segoe UI"}.ho p{color:var(--ink2);margin-top:2px}
.dim{position:absolute;inset:0;background:#1b1a1766}
.dlg{position:absolute;left:50%;top:150px;transform:translateX(-50%);width:600px;background:var(--surface);border-radius:14px;padding:28px 30px;box-shadow:0 24px 60px #1b1a1740}
.dlg h2{font:650 22px/1.25 "Segoe UI"}.dlg p{color:var(--ink2);margin-top:10px}.dlg .acts{display:flex;justify-content:flex-end;gap:10px;margin-top:22px}
.btn.danger{background:var(--stop);border-color:var(--stop);color:#fff}
.field{display:flex;gap:10px;margin-top:12px}.field span{flex:1;height:38px;display:flex;align-items:center;padding:0 12px;border:1px solid #b9b5ab;border-radius:8px;background:var(--surface);color:var(--ink3);font-size:15px}
.list{margin-top:18px}.li{display:flex;align-items:center;gap:10px;padding:9px 0;font-size:15.5px}.li .in{display:inline-block}
.li small{color:var(--ink3);font-size:14px}.li.d1{padding-left:34px}.li.d2{padding-left:68px}.li b.s{font-weight:600}
h1,h2,h3{text-wrap:balance}::selection{background:#cfdcff}:focus-visible{outline:2px solid var(--blue);outline-offset:2px}
.verdict{display:flex;gap:16px;align-items:flex-start}.verdict>.mk{width:30px;height:30px;margin-top:4px}.verdict h1{margin-top:0}
.acts{display:flex;gap:10px;margin-top:18px;align-items:center}
.btn.quiet{border-color:transparent;background:transparent;color:var(--ink2)}
.also{margin-top:26px;color:var(--ink2)}.also a{display:inline-flex;gap:6px;align-items:center;margin-left:18px;color:var(--blue);font-weight:600;text-decoration:none}
.qbox{margin-top:18px;padding:22px 24px;background:var(--askbg);border:1.5px solid #e5b76a;border-radius:12px;max-width:1180px}
.qbox h2{font:650 24px/1.3 "Segoe UI"}.qbox p{color:#6a4a1c;margin-top:10px;max-width:980px}.qbox q{color:#6a4a1c}
.chips{display:flex;gap:10px;align-items:center;margin-top:18px;font-size:15px;color:#6a4a1c}
.chip{height:34px;padding:0 14px;border-radius:17px;border:1px solid #c9973f;background:#fffaf0;font-size:15px;font-weight:600;cursor:pointer}
.seg{display:flex;gap:3px;margin-top:9px}.seg i{flex:1;height:6px;border-radius:3px;background:#e2dfd7}.seg i.c{background:#45423c}.seg i.p{background:linear-gradient(90deg,#45423c 50%,#e2dfd7 50%)}
.maphead{display:flex;align-items:center;gap:14px;margin-top:36px}.cnt{color:var(--ink3);font-size:15px}
.btn kbd{font:600 12px/1 "Segoe UI";padding:3px 6px;border:1px solid #b9b5ab;border-radius:5px;color:var(--ink2);background:var(--bg)}
.btn.on{background:var(--ink);border-color:var(--ink);color:#fff}
.btn.sq{width:32px;padding:0;justify-content:center}
.layers{display:flex;align-items:center;gap:8px;font-size:15px;color:var(--ink2)}.layers b{color:var(--ink);font-weight:600;min-width:52px;text-align:center;font-variant-numeric:tabular-nums}.layers small{font-size:14px;color:var(--ink3);margin-left:6px}
.roll{margin-top:10px;padding-top:9px;border-top:1px solid var(--soft);font-size:14.5px;color:var(--ink2)}
.node.sm{padding:10px 11px}.node.sm h3{font-size:14px;-webkit-line-clamp:3}.node.sm .st{font-size:14px;margin-top:6px}.node.sm .step{font-size:13.5px}
.olist{max-width:1180px;margin-top:10px}.orow{display:grid;grid-template-columns:1fr 230px 300px 20px;gap:16px;align-items:center;padding:12px 4px;border-top:1px solid var(--line);color:var(--ink2);text-decoration:none;font-size:15.5px}.orow b{color:var(--ink);font-weight:600}

`;
const NAV = [['now', 'Now'], ['away', 'While you were away'], ['refused', 'Refused calls'], ['tokens', 'Tokens']];
const header = (cur, o = {}) => `<header>
 <div class="brand">Sessions</div>
 <div class="scope"><b>harness-engineering</b>${o.noScope ? '' : rec(otherProjects + ' other projects not read', 'session files of ' + otherProjects + ' other project folders were written in the 24 h before the reading; the tool reads one project (trial, shortfall 2). Their names are left off this picture.')}</div>
 <nav aria-label="Places">${NAV.map(([k, t]) => `<a href="#"${k === cur ? ' aria-current="page"' : ''}>${t}${k === 'away' && !o.noBadge ? '<span class="n">5</span>' : ''}</a>`).join('')}</nav>
 <div class="grow"></div>
 ${o.find || `<div class="find" role="search">${I.find}<span>Find a session</span><kbd>/</kbd></div>`}
 <button class="btn">Hand over</button>
 <div class="live">Live · read ${o.read || clock(READ) + ':' + String(new Date(READ).getUTCSeconds()).padStart(2, '0')}</div>
</header>`;
const footer = () => `<footer>
 <span class="k">plain: read in a record</span>
 <span class="k"><span class="wo">dotted</span> worked out by a named rule</span>
 <span class="k"><span class="nk"><i>?</i></span>not known</span>
 <span class="k"><q>quoted</q> a session’s own words</span>
 <span class="k">a state word opens its rule</span>
 <span class="grow"></span>
 <span class="keys"><span><kbd>?</kbd> keys</span></span>
</footer>`;
const page = (file, w, title, body) => { fs.writeFileSync(path.join(here, 'screens', file), `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>${esc(title)}</title><style>${CSS}body{width:${w}px}</style></head><body>${body}<script>document.body.dataset.h=Math.ceil(document.body.offsetHeight)</script></body></html>`); };
const bar = (v, c) => `<div class="bar${v / c >= 0.8 ? ' hot' : ''}" role="img" aria-label="${Mt(v)} of ${Mt(c)}"><i style="width:${Math.max(1.5, Math.min(100, 100 * v / c)).toFixed(1)}%"></i></div>`;
const elbow = (x1, y1, x2, y2, my) => `M${x1} ${y1}V${my - 8}${x1 === x2 ? '' : `Q${x1} ${my} ${x1 + (x2 > x1 ? 8 : -8)} ${my}H${x2 + (x2 > x1 ? -8 : 8)}Q${x2} ${my} ${x2} ${my + 8}`}V${y2}`;

// ---------- the state of each session, by named rules ----------
const R = {
  work: 'in a turn: its last record is under ' + d.statusTimes.inTurn.minutes + ' minutes old and the turn has not ended',
  halt: 'its last turn ended with no report record after it, a plan step was still in progress, and nothing it started is working',
  fresh: 'its report was written while no message came from you in this project',
  cont: 'a later session of the same starter says in its brief that it is “the reading successor” for the same material',
};
const scan = JSON.parse(fs.readFileSync(path.join(here, 'scan.json'), 'utf8')).sessions;
const segs = plan => { if (!plan.length) return ''; const c = plan.filter(x => x.status === 'completed').length;
  return `<div class="seg" role="img" aria-label="${c} of ${plan.length} steps marked done">${plan.map(x => `<i class="${x.status === 'completed' ? 'c' : x.status === 'in_progress' ? 'p' : ''}"></i>`).join('')}</div>`; };
const doneOf = id => planOf(id).filter(x => x.status === 'completed').length;
const stWork = id => { const s = stepNow(id); return { cls: 'work', mark: I.work, word: sw('working', R.work), rest: s ? rec(doneOf(id) + ' of ' + s.of + ' steps', 'its plan record: steps the session marked done') : rec('just started', 'no plan record yet'), step: s ? s.text : null, bar: segs(planOf(id)) }; };
const stFresh = id => ({ cls: 'fresh', mark: I.fresh, word: sw('new report', R.fresh), rest: rec(when(lastWrap(id).ts), 'its report record'), bar: segs(planOf(id)) });
const node = (id, x, y, w, h, st, extra = '') => `<div class="node ${st.cls}" style="left:${x}px;top:${y}px;width:${w}px;height:${h}px"><h3>${NAME[id]}</h3><div class="st">${st.mark}<b>${st.word}</b>${st.rest ? `<span>· ${st.rest}</span>` : ''}</div>${st.bar || ''}${st.step ? `<div class="step">${esc(st.step)}</div>` : ''}${extra}</div>`;


const H = M[HAVD], haltAt = H.lastTs, haltStep = stepNow(HAVD);
const haltSt = { cls: 'halt', mark: I.stop, word: sw('stopped, no report', R.halt), rest: rec(when(haltAt), 'the last record of its session file'), bar: segs(planOf(HAVD)) };

// ---------- 01 Now ----------
const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
const dayOf = t => { const x = new Date(ms(t) + TZ); return DAYS[x.getUTCDay()] + ' ' + x.getUTCDate() + ' ' + MONTHS[x.getUTCMonth()]; };
const mine = scan.filter(s => s.starter === 'you').sort((a, b) => Date.parse(b.lastAny) - Date.parse(a.lastAny));
const olderMine = mine.filter(s => Date.parse(s.lastAny) < READ - 24 * 3600e3);
if (mine.length - olderMine.length !== 2) throw new Error('the last day should hold two sessions he started');
const unknownStart = scan.filter(s => s.starter === 'not known').length;
const scanName = s => { const t = (s.title || 'No title').replace(/^[a-z-]+:\s*/, ''); return t.charAt(0).toUpperCase() + t.slice(1); };
function needsBlock() {
  return `<div class="verdict">${I.stop}<div>
 <h1>${NAME[HAVD]} ${sw('stopped without a report', R.halt)}.</h1>
 <p class="sub">${rec(ago(haltAt) + ' ago', 'the last record of its session file')}, at ${when(haltAt)}, on the step ${says(haltStep.text, 'its plan record')}. ${nk('Why it stopped is not recorded.', 'no error, limit or stop record follows its last call')}</p>
 <div class="acts"><button class="btn pri">Open in the app</button><button class="btn">See its sessions</button><button class="btn quiet">Mark as seen</button></div></div></div>
 <p class="also">${wo('No session is asking you a question.', 'no session’s last turn ended with a question to you, and no question card is open')}<a href="#">${rec('4 reports', 'four report records written between your two messages')} came in while you were away ${I.chev}</a></p>`;
}
function mapHead(depth, older) {
  return `<div class="maphead"><h2 class="lab">Sessions of the last 24 hours</h2>
 <span class="cnt">${rec('2 of ' + mine.length + ' you started', 'the first records of this project’s session files')}</span>
 <button class="btn sm${older ? ' on' : ''}" aria-pressed="${older}">Older <kbd>O</kbd></button><span class="grow"></span>
 <div class="layers" role="group" aria-label="Layers shown"><span>Layers</span><button class="btn sm sq" aria-label="Fewer layers">${I.minus}</button><b>${depth} of 3</b><button class="btn sm sq" aria-label="More layers">${I.plus}</button><small>or the mouse wheel</small></div></div>`;
}
function now(file, depth, older) {
  SCREEN = file.slice(0, 2) + (depth === 2 ? ' Now' : depth === 1 && !older ? ' Now, one layer' : depth === 3 ? ' Now, every layer' : ' Now with older sessions');
  const lost = (x, y, w) => `<div class="fold" style="left:${x}px;top:${y}px;width:${w}px;height:56px;border-style:dashed"><span>${rec('2 finished sessions from Wed 2 Dec', 'their session files')} · ${nk('who started the first is not known', 'its first record names two sessions as its starter; the reader cannot tell which')}</span>${I.chev}</div>`;
  const path1 = p => `<path d="${p}"/>`;
  let inner, h;
  if (depth === 1) {
    const top = 84, w = 400, sc = 560, hc = 1260, yc = 910;
    inner = `<svg class="ln">${[elbow(yc, 44, sc, top, 64), elbow(yc, 44, hc, top, 64)].map(path1).join('')}</svg>
  <div class="you" style="left:${yc - 70}px;top:2px"><span>You</span><i>${I.you}</i></div>
  ${node(STRM, sc - w / 2, top, w, 168, stWork(STRM), `<div class="roll">Under it: ${rec('2 working', 'two sessions it started are in a turn')} · ${wo('1 new report', R.fresh)} · ${rec('2 earlier reports', 'their report records')}</div>`)}
  ${node(HAVD, hc - w / 2, top, w, 138, haltSt, `<div class="roll">Under it: ${wo('3 new reports', R.fresh)} · ${wo('3 earlier, continued', R.cont)}</div>`)}
  ${lost(60, top + 192, 640)}`;
    h = top + 192 + 62;
  } else if (depth === 2) {
    const W = 212, HH = 136, top = 96, TH = 136, y2 = 320, sc = 392, hc = 1255, mid = 278;
    const sx = [60, 286, 512], hx = [790, 1016, 1242, 1468];
    const lines = [elbow(823, 44, sc, top, 70), elbow(823, 44, hc, top, 70),
      ...sx.map(x => elbow(sc, top + TH, x + W / 2, y2, mid)), ...hx.map((x, i) => elbow(hc, top + 112, x + (i === 3 ? 125 : W / 2), y2, mid))];
    inner = `<svg class="ln">${lines.map(path1).join('')}</svg>
  <div class="you" style="left:753px;top:2px"><span>You</span><i>${I.you}</i></div>
  ${node(STRM, sc - 140, top, 280, TH, stWork(STRM))}
  ${node(HAVD, hc - 140, top, 280, 112, haltSt)}
  ${node('105f73d5', sx[0], y2, W, HH, stWork('105f73d5'))}
  ${node('ac010da2', sx[1], y2, W, HH, stWork('ac010da2'))}
  <div class="fold" style="left:${sx[2]}px;top:${y2}px;width:${W}px;height:56px"><span>${rec('3 reports', 'report records of three sessions it started')} · <b>${wo('1 new', R.fresh)}</b></span>${I.chev}</div>
  ${node('56f1e498', hx[0], y2, W, HH, stFresh('56f1e498'))}
  ${node('f63f1085', hx[1], y2, W, HH, stFresh('f63f1085'))}
  ${node('c0d9c864', hx[2], y2, W, HH, stFresh('c0d9c864'))}
  <div class="fold" style="left:${hx[3]}px;top:${y2}px;width:250px;height:56px"><span>${wo('3 earlier, continued by these', R.cont)}</span>${I.chev}</div>
  ${lost(60, y2 + HH + 26, 640)}`;
    h = y2 + HH + 26 + 62;
  } else {
    const W = 146, st = 154, top = 96, y2 = 300, HH = 124, y3 = y2 + HH + 42, y4 = y3 + HH + 36, mid = 262;
    const sk = ['105f73d5', 'ac010da2', 'e3e10580', '6368d9f3', '0cc9281a'], hk = ['56f1e498', 'f63f1085', 'c0d9c864', 'ea63a51b', 'c44b17e7', '1bf6598b'];
    const sxs = sk.map((_, i) => 60 + i * st), hxs = hk.map((_, i) => 852 + i * st);
    const sc = (sxs[0] + sxs[4] + W) / 2, hc = (hxs[0] + hxs[5] + W) / 2, yc = Math.round((sc + hc) / 2);
    const small = s => ({ ...s, cls: s.cls + ' sm', rest: null, step: null });
    const seen = id => ({ cls: 'old', mark: I.done, word: rec('reported', 'its report record'), bar: segs(planOf(id)) });
    const cont = id => ({ cls: 'old', mark: I.done, word: wo('continued', R.cont), bar: segs(planOf(id)) });
    const fin = { cls: 'old', mark: I.done, word: rec('finished', 'the app’s record or its last report') };
    const sst = [stWork(sk[0]), stWork(sk[1]), stFresh(sk[2]), seen(sk[3]), seen(sk[4])], hst = [stFresh(hk[0]), stFresh(hk[1]), stFresh(hk[2]), cont(hk[3]), cont(hk[4]), cont(hk[5])];
    const lines = [elbow(yc, 44, sc, top, 70), elbow(yc, 44, hc, top, 70),
      ...sxs.map(x => elbow(sc, top + 136, x + W / 2, y2, mid)), ...hxs.map(x => elbow(hc, top + 112, x + W / 2, y2, mid)),
      `M${hxs[4] + W / 2} ${y2 + HH}V${y3}`, `M${60 + W / 2} ${y3 + HH}V${y4}`];
    inner = `<svg class="ln">${lines.map(path1).join('')}</svg>
  <div class="you" style="left:${yc - 70}px;top:2px"><span>You</span><i>${I.you}</i></div>
  ${node(STRM, sc - 140, top, 280, 136, stWork(STRM))}
  ${node(HAVD, hc - 140, top, 280, 112, haltSt)}
  ${sk.map((id, i) => node(id, sxs[i], y2, W, HH, small(sst[i]))).join('')}
  ${hk.map((id, i) => node(id, hxs[i], y2, W, HH, small(hst[i]))).join('')}
  ${node('d7381d54', hxs[4], y3, W, 96, small(fin))}
  ${node('0a4f6d29', 60, y3, W + 60, HH, small(fin), `<div class="step" style="white-space:normal">${nk('starter not known', 'its first record names two sessions as its starter; the reader cannot tell which')}</div>`)}
  ${node('47075aa1', 60, y4, W + 60, 96, small(fin))}`;
    h = y4 + 96 + 10;
  }
  const olderHtml = !older ? '' : `<div class="maphead" style="margin-top:34px"><h2 class="lab">Older, started by you</h2><span class="cnt">${rec(olderMine.length + ', newest record first', 'the first and last records of this project’s session files')}</span></div>
 <div class="olist">${olderMine.slice(0, 6).map(s => `<a class="orow" href="#"><b>${esc(scanName(s))}</b><span>${rec('last record ' + dayOf(s.lastAny), 'the last record in its files and in the sessions under it')}</span><span>${s.under ? rec(s.under + (s.under === 1 ? ' session' : ' sessions') + ' under it, ' + s.depth + (s.depth === 1 ? ' layer' : ' layers'), 'the start records of the sessions under it') : 'no session under it'}</span>${I.chev}</a>`).join('')}
 <a class="orow" href="#"><b>${olderMine.length - 6} more</b><span></span><span></span>${I.chev}</a></div>
 <p class="also" style="margin-top:16px">${nk(unknownStart + ' more sessions of this project: who started them is not known to this reading.', 'their first records name several starters, or none this reading can tell')}</p>`;
  const body = `${header('now')}<main>${needsBlock()}${mapHead(depth, older)}
 <div class="map" style="height:${h}px">${inner}</div>${olderHtml}</main>${footer()}`;
  page(file, 1870, 'Now', body);
}


// ---------- 02 One tree ----------
function tree() {
  SCREEN = '02 One coordinator and its sessions';
  const cw = 330, cx = [50, 485, 920], y1 = 176, y2 = 424, nh = 196;
  const pairs = [['ea63a51b', '56f1e498'], ['c44b17e7', 'f63f1085'], ['1bf6598b', 'c0d9c864']];
  const tkn = id => { const p = planOf(id); return `${segs(p)}<div class="tk"><span>${rec('<b>' + doneOf(id) + '</b> of ' + p.length + ' steps marked done', 'its plan record')}</span></div><div style="margin-top:8px">${bar(tok(id), cap(id))}<div class="tk"><span><b>${Mt(tok(id)).replace(' M', '')}</b> of ${Mt(cap(id))} tokens</span></div></div>`; };
  let lines = '', nodes = '';
  pairs.forEach(([a, b], i) => { const x = cx[i], mid = x + cw / 2, rail = x - 20;
    lines += `<path d="${elbow(650, 92, mid, y1, 140)}"/><path d="M${mid < 650 ? mid + 8 : mid - 8} 140H${rail + 8}Q${rail} 140 ${rail} 148V${y2 + nh / 2 - 8}Q${rail} ${y2 + nh / 2} ${rail + 8} ${y2 + nh / 2}H${x}"/><path class="dash" d="M${mid} ${y1 + nh}V${y2 - 3}"/><path d="M${mid - 5} ${y2 - 9}L${mid} ${y2 - 2}L${mid + 5} ${y2 - 9}"/>`;
    nodes += node(a, x, y1, cw, nh, { cls: 'old', mark: I.done, word: rec('reported', 'its report record'), rest: rec(when(lastWrap(a).ts), 'its report record') , step: a === 'c44b17e7' ? rec('1 side chat, archived', 'the app’s record of the side chat') : null }, tkn(a));
    nodes += `<div style="position:absolute;left:${mid + 12}px;top:${y1 + nh + 18}px;font-size:13.5px;color:var(--ink3)">${wo('continued by', R.cont)}</div>`;
    nodes += node(b, x, y2, cw, nh, { ...stFresh(b), bar: '' }, tkn(b)); });
  const p = planOf(HAVD);
  const body = `${header('now')}<main>
 <div class="crumb">${I.back}<a href="#">Now</a><span>/</span><span>${NAME[HAVD]}</span></div>
 <div style="display:grid;grid-template-columns:1290px 1fr;gap:34px;margin-top:20px;align-items:start">
 <div class="map" style="height:${y2 + nh + 10}px"><svg class="ln">${lines}</svg>
  ${node(HAVD, 500, 0, 300, 92, { ...haltSt, cls: 'halt sel' })}${nodes}</div>
 <aside class="panel" aria-label="The picked session">
  <h2>${NAME[HAVD]}</h2>
  <div class="st" style="display:flex;gap:8px;align-items:center;margin-top:10px;color:var(--stop);font-weight:600">${I.stop}${sw('stopped, no report', R.halt)}<span style="color:var(--ink2);font-weight:400">· ${rec(when(haltAt), 'last record')}, ${ago(haltAt)} ago</span></div>
  <div class="how"><b>How this is known.</b> Its last turn ended ${when(haltAt)} and no report follows it. One plan step was in progress and two were not begun. Nothing it started is working. ${nk('Why it stopped is not recorded.', 'no error, limit or stop record follows its last call')}</div>
  <div class="sec"><h4>Plan</h4><ul class="plain">${p.map(s => `<li>${s.status === 'in_progress' ? I.half : I.ring}<span>${esc(rec(s.text, 'its plan record'))}${s.status === 'in_progress' ? ' <span style="color:var(--ink3)">· in progress when it stopped</span>' : ''}</span></li>`).join('')}</ul></div>
  <div class="sec"><h4>Its last report · ${when(lastWrap(HAVD).ts)}</h4><p>${says(lastWrap(HAVD).recap, 'its report record')}</p></div>
  <div class="sec"><h4>Your last word to it · ${when('2026-12-07T14:28:38Z')}</h4><p>${rec('“start when limit resets”', 'your message in its session file')}</p></div>
  <div class="sec"><h4>Tokens, this session and the six it started</h4>${bar(havdTree, 110e6)}<div class="tk"><span><b>${Mt(havdTree).replace(' M', '')}</b> of 110 M</span><span>${Math.round(havdTree / 1.1e6)} % of the cap</span></div>
   <p style="font-size:14px;color:var(--ink2);margin-top:8px">Cap in the session’s words: ${says('under your 110 M cap', 'its report of ' + when(H.wraps[1].ts))}. ${nk('The side chat’s ' + Mt(tok('d7381d54')) + ' is left out: part of it is copied from the session it was split from.', 'the side chat’s file repeats the helpers of the session it was forked from; the copied part is not separated')}</p></div>
  <div class="sec" style="display:flex;gap:10px"><button class="btn pri">Open in the app</button></div>
 </aside></div></main>${footer()}`;
  page('02-tree.html', 1870, 'One coordinator and its sessions', body);
}

// ---------- 03 The question, as it stood Mon 19:22 ----------
function question() {
  SCREEN = '03 A waiting question (as it stood Mon 7 Dec 19:22)';
  const w = H.wraps.filter(x => x.ask).pop();
  const body = `${header('now', { read: '19:22:40', noBadge: true, noScope: true })}<main>
 <div class="verdict">${I.ask}<div style="flex:1">
 <h1>${NAME[HAVD]} ${rec('is asking you a question', 'its report record carries a question and no answer follows it')}.</h1>
 <p class="sub">Asked ${rec('19:19', 'its first report record with this question')}, waiting 3 min.</p>
 <div class="qbox">
  <h2>${esc(rec(w.ask, 'the question in its report record'))}</h2>
  <p>${says(w.recap, 'the report that carries the question')}</p>
  <div class="chips"><span>${rec('Answers it offers', 'the answers in its report record, in its order')}</span>${w.actions.map(a => `<button class="chip">${esc(a)}</button>`).join('')}</div>
  <div class="field"><span>Write your answer, or pick one above…</span><button class="btn pri">Send answer</button></div>
  <p style="font-size:14.5px">Goes to this session only. After you send it the tool shows saved, delivered and applied, each one only when it has happened. <a href="#" style="color:var(--blue);font-weight:600;text-decoration:none">Open in the app instead</a></p>
 </div></div></div></main>${footer()}`;
  page('03-question.html', 1870, 'A waiting question', body);
}

// ---------- 04 While you were away ----------
function awayScreen() {
  SCREEN = '04 While you were away';
  const mins = Math.round((awayTo - awayFrom) / 60000);
  const row = (t, mark, word, title, text) => `<div class="row"><div class="t">${when(t)}</div><div class="w">${mark}${word}</div><div><h3>${title}</h3><p>${text}</p></div>${I.chev}</div>`;
  const rep = id => row(lastWrap(id).ts, I.fresh, rec('reported', 'its report record'), NAME[id], says(lastWrap(id).recap, 'its report record'));
  const awayDenies = denies.filter(h => h.t > awayFrom && h.t < awayTo).length;
  const body = `${header('away')}<main>
 <div style="display:flex;justify-content:space-between;align-items:center"><h1 style="margin-top:0">While you were away</h1><button class="btn">Mark all as seen</button></div>
 <p class="sub">${rec(when(awayFrom) + ' to ' + when(awayTo), 'the times of your messages in this project’s session files')} · ${Math.floor(mins / 60)} h ${mins % 60} min with no message from you in this project. Newest first.</p>
 <section class="grp"><h2>${I.stop}${NAME[HAVD]}</h2>
  ${row(haltAt, I.stop, wo('stopped', R.halt), NAME[HAVD], 'It was on the step ' + says(haltStep.text, 'its plan record') + '. ' + nk('Why it stopped is not recorded.', 'no error, limit or stop record follows its last call'))}
  ${rep('56f1e498')}${rep('f63f1085')}${rep('c0d9c864')}
  ${row('2026-12-07T18:12:00Z', I.ring, rec('went on', 'their plan step “Wait for the five-hour window reset”, marked done'), 'The three reading sessions', 'They had waited for the five-hour limit to reset and began by themselves.')}
 </section>
 <section class="grp"><h2>${I.work}${NAME[STRM]} <small>· ${wo('working', R.work)} again since your message of ${when(awayTo)}</small></h2>
  ${rep('e3e10580')}
 </section>
 <section class="grp"><h2>Refused calls <small>· ${rec(awayDenies + ' while you were away', 'the hooks’ logs')}, ${wo('each passed on the next try', 'the same session’s next record in the same hook’s log is “allow”')}</small></h2></section>
 </main>${footer()}`;
  page('04-away.html', 1870, 'While you were away', body);
}

const foundWords = h => { const f = h.found || {}; const w = []; if ((f.paths || []).length) w.push('file paths'); if ((f.ids || []).length) w.push('record ids'); if ((f.units || []).length) w.push('unit names'); if ((f.money || []).length) w.push('money'); if ((f.nopaper || []).length) w.push('a paper it had not read'); if (!w.length && h.figures) w.push(h.figures + ' figures'); if (!w.length) throw new Error('owner-report record without a finding'); return w.join(' and '); };
// ---------- 05 One session: what it left ----------
function session() {
  SCREEN = '05 One session: what it left';
  const id = 'ea63a51b', s = S[id], mm = M[id], w = lastWrap(id);
  const files = Object.keys(mm.written).map(f => f.split('/').pop());
  const hs = s.helpers.map(h => ({ label: helperLabels[h.id] || null, min: Math.round(h.end - h.start), tokens: h.tokens, model: h.model }));
  const helperTok = s.helpers.reduce((a, h) => a + h.tokens, 0);
  const myDenies = denies.filter(h => h.session === id);
  const tier = myDenies.filter(h => h.hook === 'tier-hook'), own = myDenies.filter(h => h.hook === 'owner-report');
  const p = planOf(id);
  const body = `${header('now')}<main>
 <div class="crumb">${I.back}<a href="#">Now</a><span>/</span><a href="#">${NAME[HAVD]}</a><span>/</span><span>${NAME[id]}</span></div>
 <h1>${NAME[id]}</h1>
 <p class="sub" style="display:flex;gap:8px;align-items:center;flex-wrap:wrap">${I.done}<b style="color:var(--ink);font-weight:600">${rec('reported', 'its report record')}</b> ${when(w.ts)} · ${wo('continued by', R.cont)} <a href="#" style="color:var(--blue);font-weight:600;text-decoration:none">${NAME['56f1e498']}</a> · ${rec('started ' + when(d.baseMs + s.start * 60000) + ' by ' + NAME[HAVD], 'its own first record and the app’s record, which agree')} · ${rec('analyse, Fable', 'its title and its records')}</p>
 <div class="two"><div>
  <div class="sec" style="margin-top:0"><h4>What it says it did · its last report</h4><p style="font-size:17px;max-width:1100px">${says(w.recap, 'its report record')}</p>
   <a class="more" style="margin-top:8px;font-size:15px" href="#">${mm.wraps.length - 1} earlier reports ${I.chev}</a></div>
  <div class="sec"><h4>What it left</h4><table><tbody>
   <tr><td style="width:190px;font-weight:600">Files it wrote</td><td>${rec(files.length + ' files', 'the write and edit calls in its session file')}: ${files.map(f => `<span style="white-space:nowrap">${esc(f)}</span>`).join(', ')}<br><span style="font-size:14px">${nk('Files made by commands or downloads are not tracked.', 'only write and edit calls are read; downloads and shell output are not')}</span></td></tr>
   <tr><td style="font-weight:600">Commit</td><td>${rec('None found', 'no commit command in its session file')}. It says ${says('Nothing committed.', 'its report record')}</td></tr>
   <tr><td style="font-weight:600">Checks</td><td>${rec('No test or check run found in its record.', 'no test command in its session file')}</td></tr>
  </tbody></table></div>
  <div class="sec"><h4>Helpers · ${hs.length}, all finished</h4><table><thead><tr><th>What it was started for</th><th>Model</th><th>Ran</th><th>Tokens</th></tr></thead><tbody>
   ${hs.map(h => `<tr><td>${h.label ? esc(rec(h.label, 'the label of its start call')) : nk('label not matched', 'the start call’s result does not name this helper')}</td><td class="n">${h.model}</td><td class="n">${h.min} min</td><td class="n">${Mt(h.tokens)}</td></tr>`).join('')}
  </tbody></table></div>
  <div class="sec"><h4>Refused calls · ${myDenies.length}, none left stuck</h4><ul class="plain">
   <li>${I.done}<span>${rec(tier.length + ' helper starts refused at ' + when(tier[0].t), 'the tier hook’s log')}: the label did not begin with the kind of job. ${wo('All four passed 12 s later', 'the next record of this session in the same log is “allow”')} with the kind added.</span></li>
   <li>${I.done}<span>${rec('1 report refused at ' + when(own[0].t), 'the owner-report check’s log')}: ${rec('the check found ' + foundWords(own[0]) + ' in it', 'the “found” field of that log record')}. ${wo('It passed 9 s later.', 'the next record of this session in the same log is “allow”')}</span></li></ul></div>
 </div>
 <aside class="panel">
  <div class="sec" style="margin-top:0"><h4>Tokens</h4>${bar(tok(id), cap(id))}<div class="tk"><span><b>${Mt(tok(id)).replace(' M', '')}</b> of ${Mt(cap(id))}</span><span>${Math.round(100 * tok(id) / cap(id))} % of its cap</span></div>
   <p style="font-size:14px;color:var(--ink2);margin-top:8px">${rec('Itself ' + Mt(tok(id) - helperTok) + ', its helpers ' + Mt(helperTok) + '.', 'token counts in its session file and its helpers’ files')} ${rec('Cap from its brief.', 'the line “token limit 32 M” in its first message')}</p></div>
  <div class="sec"><h4>Plan as it left it</h4><ul class="plain">${p.map(x => `<li>${x.status === 'completed' ? I.done : x.status === 'in_progress' ? I.half : I.ring}<span>${esc(rec(x.text, 'its plan record'))}</span></li>`).join('')}</ul>
   <p style="font-size:14px;color:var(--ink2);margin-top:8px">${wo('Its report came after this plan; the plan was not closed.', 'the report record is later than the last plan record')}</p></div>
  <div class="sec"><button class="btn pri">Open in the app</button></div>
 </aside></div></main>${footer()}`;
  page('05-session.html', 1870, 'One session', body);
}

// ---------- 06 Refused calls ----------
function refused() {
  SCREEN = '06 Refused calls';
  const g = hook => denies.filter(h => h.hook === hook);
  const ses = a => new Set(a.map(h => h.session)).size;
  const span = a => when(a[0].t) + (clock(a[0].t) === clock(a[a.length - 1].t) ? '' : ' to ' + clock(a[a.length - 1].t));
  const dir = 'C:/Users/User/Documents/projects/harness-engineering/.claude/logs/';
  const nextOf = h => { const L = fs.readFileSync(dir + h.hook + '.jsonl', 'utf8').split('\n').filter(Boolean).map(l => { try { return JSON.parse(l); } catch { return null; } }).filter(r => r && r.session === h.session && r.t > h.t && r.t <= READ);
    const a = L.find(r => r.decision === 'allow'); return a ? { s: Math.round((a.t - h.t) / 1000), kind: a.kind } : null; };
  const stuck = denies.filter(h => !nextOf(h)).length;
  const T = g('tier-hook'), O = g('owner-report'), D = g('design-gate'), F = g('fanout-gate');
  const head = (title, hook, a, open) => `<div class="rr"><h3>${title}<small>${hook}</small></h3><div class="c">${rec(a.length + (a.length === 1 ? ' time' : ' times'), 'the hook’s log')}</div><div class="c">${ses(a)} ${ses(a) === 1 ? 'session' : 'sessions'}<br>${span(a)}</div><div class="c" style="display:flex;gap:8px;align-items:center">${I.done}${wo('all passed on a later try', 'for each refusal, a later “allow” record of the same session in the same log')}</div>${open ? '<svg class="ch" viewBox="0 0 16 16"><path d="M3.5 6l4.5 4.5L12.5 6" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>' : I.chev}</div>`;
  const body = `${header('refused')}<main>
 <h1 style="margin-top:0">Refused calls</h1>
 <p class="sub">${rec(denies.length + ' in the last 24 hours', 'the hooks’ logs')}. ${stuck === 0 ? wo('None is still stuck: each one passed on a later try.', 'for each refusal, a later “allow” record of the same session in the same log') : stuck + ' still stuck.'} Grouped by reason.</p>
 <div style="margin-top:22px;max-width:1500px">
 <div class="open">${head('A helper was started without the kind of job in its label', 'Tier hook · checks every helper start', T, true)}
  <div class="hookw">${esc(T[0].why)}</div>
  <table><thead><tr><th>When</th><th>Session</th><th>The labels it refused</th><th>What the session did next</th></tr></thead><tbody>
  ${[...new Set(T.map(h => h.session))].map(id => { const g2 = T.filter(h => h.session === id), nx = g2.map(nextOf); return `<tr><td class="n">${when(g2[0].t)}</td><td>${NAME[id]}</td><td>${g2.map(h => esc(h.label)).join('<br>')}</td><td>${wo('started ' + (g2.length === 1 ? 'it' : 'all ' + g2.length) + ' again as “' + nx[0].kind + ': …”; passed within ' + Math.max(...nx.map(x => x.s)) + ' s', 'its next “allow” records in the same log')}</td></tr>`; }).join('')}
  </tbody></table></div>
 ${head('A report to you carried file paths, internal names or too many figures', 'Owner report · checks what a session is about to tell you', O)}
 ${head('A design session was started without saying picture or build', 'Design gate · checks the start of design work', D)}
 ${head('A helper was started before the usage meter was read', 'Fan-out gate · checks the meter before helpers start', F)}
 </div></main>${footer()}`;
  page('06-refused.html', 1870, 'Refused calls', body);
}

// ---------- 07 Tokens ----------
function tokens() {
  SCREEN = '07 Tokens';
  const all24 = d.sessions.filter(s => s.id !== 'd7381d54').reduce((a, s) => a + last24(s.id), 0);
  const tr = id => { const c = cap(id); return `<div class="trow"><div class="nm">${NAME[id]}</div><div>${bar(tok(id), c)}</div><div class="v"><b>${Mt(tok(id)).replace(' M', '')}</b> of ${Mt(c)}</div></div>`; };
  const mrow = w => `<div class="trow"><div class="nm">${w.label.replace('5-hour limit', 'Five-hour window').replace('Weekly · all models', 'Week, all models').replace('Weekly · Fable', 'Week, Fable')}</div><div><div class="bar${w.percentUsed >= 80 ? ' hot' : ''}"><i style="width:${w.percentUsed}%"></i></div></div><div class="v"><b>${w.percentUsed} %</b> · resets ${when(Math.round(Date.parse(w.resetsAt) / 60000) * 60000)}</div></div>`;
  const fullest = Math.max(...strmKids.map(id => tok(id) / cap(id)));
  const body = `${header('tokens')}<main>
 <div class="verdict"><svg class="mk" viewBox="0 0 16 16" aria-hidden="true"><rect x="1" y="1" width="14" height="14" rx="3.5" fill="#c2620a"/><rect x="3.5" y="6.5" width="9" height="3" rx="1.5" fill="#fff"/></svg><div style="flex:1;max-width:1280px">
 <h1>${NAME[HAVD]} and its sessions have used ${rec(Math.round(havdTree / 1.1e6) + ' % of their cap', 'token counts in the session files against the cap the session states')}.</h1>
 <p class="sub">${rec(Mt(all24) + ' tokens in the last 24 hours in this project', 'token counts in the session files, helpers included; the side chat left out')}.</p>
 <section class="grp"><div class="trow top"><div class="nm">${NAME[HAVD]} <span style="font:400 15px 'Segoe UI';color:var(--ink2)">and the six it started</span></div><div>${bar(havdTree, 110e6)}</div><div class="v"><b>${Mt(havdTree).replace(' M', '')}</b> of 110 M</div></div>
  <p style="font-size:14.5px;color:var(--ink2);margin:-2px 0 10px">Cap in the session’s words: ${says('under your 110 M cap', 'its report of ' + when(H.wraps[1].ts))}. Each session below is drawn against the cap in its own brief.</p>
  ${havdKids.map(id => tr(id)).join('')}</section>
 <section class="grp"><div class="trow top"><div class="nm">${NAME[STRM]}</div><div></div><div class="v"><b>${Mt(last24(STRM))}</b> in 24 h</div></div>
  <p style="font-size:14.5px;margin:-2px 0 10px">${nk('No cap for this session is in its records.', 'no “token limit” line in its first message and no cap question answered for the current work')}</p>
  <div class="fold" style="position:static;height:52px;max-width:640px"><span>${rec('5 sessions it started', 'their own first records')} · ${rec('the fullest is at ' + Math.round(100 * fullest) + ' % of its cap', 'token counts against the caps in their briefs')}</span>${I.chev}</div></section>
 <section class="grp"><h2>Your plan’s meter <small>· ${rec('read by a session at ' + when(M[STRM].usage.ts), 'the result of its usage call')}</small></h2>
  ${meter.map(mrow).join('')}
  <p style="font-size:14.5px;margin-top:6px">${nk('The tool does not read the meter itself; whether it can is not known.', 'the order of repair lists it as not known; this reading is one a session took')}</p></section>
 </div></div></main>${footer()}`;
  page('07-tokens.html', 1870, 'Tokens', body);
}

// ---------- 08 Find ----------
function find() {
  SCREEN = '08 Find a session';
  const q = 'lost genetcs texts';
  const lev = (a, b) => { const d = Array.from({ length: a.length + 1 }, (_, i) => [i]); for (let j = 1; j <= b.length; j++) d[0][j] = j;
    for (let i = 1; i <= a.length; i++) for (let j = 1; j <= b.length; j++) d[i][j] = Math.min(d[i - 1][j] + 1, d[i][j - 1] + 1, d[i - 1][j - 1] + (a[i - 1] === b[j - 1] ? 0 : 1)); return d[a.length][b.length]; };
  const words = t => (t || '').toLowerCase().match(/[a-z0-9+]+/g) || [];
  const hit = (tk, w) => w === tk ? 1 : (tk.length >= 4 && w.startsWith(tk)) ? 0.8 : (tk.length >= 5 && Math.abs(w.length - tk.length) <= 2 && lev(tk, w) <= (tk.length >= 7 ? 2 : 1)) ? 0.6 : 0;
  const toks = words(q);
  const scored = scan.map(s => { const fields = [['title', 3, scanName(s)], [s.starter === 'you' ? 'your first message to it' : 'its brief', s.starter === 'you' ? 2 : 1.5, s.first], ['its last report', 1, s.recap]];
    let total = 0; const why = [];
    for (const tk of toks) { let best = null; for (const [f, wt, text] of fields) for (const w of new Set(words(text))) { const m = hit(tk, w) * wt; if (m > 0 && (!best || m > best.m)) best = { m, f, w, tk }; } if (best) { total += best.m; why.push(best); } }
    return { s, total, why }; }).filter(x => x.why.length >= 2).sort((a, b) => b.total - a.total || Date.parse(b.s.lastAny) - Date.parse(a.s.lastAny)).slice(0, 5);
  const stOf = s => S[s.id] && S[s.id].end == null && S[s.id].status.value === 'working' ? [I.work, 'working'] : (M[s.id] && M[s.id].wraps.length) ? [I.done, 'reported ' + when(lastWrap(s.id).ts)] : s.recapTs ? [I.done, 'reported ' + when(s.recapTs)] : [I.ring, 'last record ' + dayOf(s.last || s.start)];
  const titleOf = x => { let t = esc(scanName(x.s)); for (const y of x.why.filter(y => y.f === 'title')) t = t.replace(new RegExp('\\b(' + y.w + ')\\b', 'i'), '<mark>$1</mark>'); return t; };
  const whyOf = x => { const o = []; for (const y of x.why) { if (y.f === 'title') { if (y.w !== y.tk) o.push('“' + y.w + '” for “' + y.tk + '”'); } else o.push('“' + y.w + '” in ' + y.f + (y.w !== y.tk ? ' (for “' + y.tk + '”)' : '')); } return o.length ? o.join(' · ') : 'all three words in its title'; };
  const f = `<div class="find" role="search" style="outline:2px solid var(--blue);outline-offset:2px;color:var(--ink)">${I.find}<span>${q}</span><kbd>Esc</kbd></div>`;
  const body = `${header('now', { find: f })}<div style="position:relative;height:500px">
 <div class="drop" role="listbox" aria-label="Sessions found">
  ${scored.map((x, i) => `<div class="r${i === 0 ? ' on' : ''}" role="option"><h3>${titleOf(x)}</h3><span class="s">${stOf(x.s)[0]}${stOf(x.s)[1]}</span><small>${wo(whyOf(x), 'each word you typed is matched to the closest word in the title, the first message and the last report; a title counts most; close spellings count')}</small></div>`).join('')}
  <div class="ft">${rec('The 5 closest of ' + scan.length + ' sessions of harness-engineering', 'every session file of this project, read at the head and the tail')}. Searched: titles, first messages, last reports. Close spellings count.<br>${nk(otherProjects + ' other projects wrote session files in the last 24 hours and are not searched.', 'the tool reads one project (trial, shortfall 2)')}</div>
 </div></div>`;
  page('08-find.html', 1870, 'Find a session', body);
  console.log('find:', scored.map(x => scanName(x.s).slice(0, 40) + ' [' + x.total.toFixed(1) + '] ' + whyOf(x)).join(' | '));
}


// ---------- 09 Hand over ----------
function handover() {
  SCREEN = '09 Hand over';
  const it = (mark, title, text) => `<div class="ho">${I.box}<div><h3 style="display:flex;gap:8px;align-items:center">${mark}${title}</h3><p>${text}</p></div></div>`;
  const wk = id => { const s = stepNow(id); return it(I.work, NAME[id], s ? `Working, on step ${s.n} of ${s.of}: ${says(s.text, 'its plan record')}.` : rec('Working; it has not written a plan yet.', 'no plan record')); };
  const rp = id => it(I.fresh, NAME[id], `Reported ${when(lastWrap(id).ts)}: ${says(lastWrap(id).recap, 'its report record')}`);
  const body = `${header('now')}<main>
 <div style="display:flex;justify-content:space-between;align-items:flex-end;max-width:1280px"><div><h1 style="margin-top:0">Hand over</h1>
 <p class="sub">${rec('Put together from the records as read at ' + clock(READ), 'this reading')}. No model wrote any of it. Untick what you do not want to pass on.</p></div>
 <div style="display:flex;gap:10px"><button class="btn">Save as a file</button><button class="btn pri">Copy as text</button></div></div>
 <div style="max-width:1280px">
 <section class="grp"><h2>Needs a person</h2>
  ${it(I.stop, NAME[HAVD], `${wo('Stopped ' + when(haltAt) + ' without a report', R.halt)}, on the step ${says(haltStep.text, 'its plan record')}. ${nk('Why is not recorded.', 'no error, limit or stop record follows its last call')} Your last word to it, ${when('2026-12-07T14:28:38Z')}: ${rec('“start when limit resets”', 'your message in its session file')}.`)}</section>
 <section class="grp"><h2>Reported and not picked up <small>· their coordinator stopped after they came in</small></h2>${rp('56f1e498')}${rp('f63f1085')}${rp('c0d9c864')}</section>
 <section class="grp"><h2>Running</h2>${wk(STRM)}${wk('105f73d5')}${wk('ac010da2')}
  ${it('', 'Your last word to ' + NAME[STRM], when(awayTo) + ': ' + rec('“start the repair no rigorous adversarial reviews, only code tests i will see the tool myself”', 'your message in its session file'))}</section>
 <section class="grp"><h2>Tokens</h2>${it('', NAME[HAVD] + ' and the six it started', rec(Mt(havdTree) + ' of 110 M', 'token counts in the session files') + ', ' + Math.round(havdTree / 1.1e6) + ' % of the cap.')}
  ${it('', 'Your plan’s meter', rec('Five-hour window ' + meter[0].percentUsed + ' %, week ' + meter[1].percentUsed + ' %, Fable week ' + meter[2].percentUsed + ' %, as read by a session at ' + when(M[STRM].usage.ts) + '.', 'the result of its usage call'))}</section>
 </div></main>${footer()}`;
  page('09-handover.html', 1870, 'Hand over', body);
}

// ---------- 10 Now, narrow ----------
function narrow() {
  SCREEN = '10 Now at 1000 px';
  const li = (cls, mark, name, state, extra = '') => `<div class="li ${cls}">${mark}<span><b class="s">${name}</b> <small>· ${state}${extra}</small></span></div>`;
  const w = id => { const s = stepNow(id); return li('d2', I.work, NAME[id], 'working', s ? ', step ' + s.n + ' of ' + s.of : ', just started'); };
  const f = id => li('d2', I.fresh, NAME[id], 'new report ' + when(lastWrap(id).ts));
  const hdr = `<header style="padding:0 20px;gap:12px"><div class="brand">Sessions</div><div class="scope"><b>harness-engineering</b></div><nav style="margin-left:0">${NAV.map(([k, t]) => `<a href="#" style="padding:8px 10px"${k === 'now' ? ' aria-current="page"' : ''}>${t.replace('While you were away', 'Away').replace('Refused calls', 'Refused')}${k === 'away' ? '<span class="n">5</span>' : ''}</a>`).join('')}</nav><div class="grow"></div><div class="find" style="width:44px;padding:0;justify-content:center" aria-label="Find a session">${I.find}</div><div class="live">${clock(READ)}</div></header>`;
  const body = `${hdr}<main style="padding:24px 24px 0">${needsBlock().replace('max-width:1180px', '')}
 <div class="lab" style="margin-top:30px">Sessions of the last 24 hours</div>
 <div class="list">
  ${li('d1', I.work, NAME[STRM], 'working', ', step ' + stepNow(STRM).n + ' of ' + stepNow(STRM).of)}
  ${w('105f73d5')}${w('ac010da2')}
  <div class="li d2" style="color:var(--ink2)">${I.chev}<span>3 reports · <b style="color:var(--blue)">1 new</b></span></div>
  ${li('d1', I.stop, NAME[HAVD], '<span style="color:var(--stop);font-weight:600">stopped, no report</span>', ' ' + when(haltAt))}
  ${f('56f1e498')}${f('f63f1085')}${f('c0d9c864')}
  <div class="li d2" style="color:var(--ink2)">${I.chev}<span>3 earlier, continued by these</span></div>
  <div class="li d1" style="color:var(--ink2)">${I.chev}<span>2 finished sessions from Wed 2 Dec · <span class="nk"><i>?</i>who started the first is not known</span></span></div>
 </div></main><footer style="margin:18px 24px 0"><span class="k"><span class="wo">dotted</span> worked out</span><span class="k"><span class="nk"><i>?</i></span>not known</span><span class="grow"></span><span class="keys"><span><kbd>?</kbd> keys</span></span></footer>`;
  page('10-now-narrow.html', 1000, 'Now, narrow', body);
}

// ---------- 11 Stop ----------
function stop() {
  SCREEN = '11 Stopping a session';
  const id = 'ac010da2', s = stepNow(id);
  const body = `${header('now')}<div style="position:relative;height:520px"><div class="dim"></div>
 <div class="dlg" role="dialog" aria-modal="true" aria-labelledby="t"><h2 id="t">Stop this session’s turn?</h2>
  <p><b style="color:var(--ink)">${NAME[id]}</b> is ${wo('working', R.work)} on step ${s.n} of ${s.of}, ${says(s.text, 'its plan record')}.</p>
  <p>Stopping ends the turn it is in. What it has written stays, and nothing is undone. ${rec('It has no helper running.', 'no helper record without an end')} You can send it on again from the app.</p>
  <p style="font-size:14px">The tool then shows saved, delivered and stopped, each one only when it has happened.</p>
  <div class="acts"><button class="btn">Keep it running</button><button class="btn danger">Stop the turn</button></div></div></div>`;
  page('11-stop.html', 1870, 'Stopping a session', body);
}

now('01-now.html', 2, false); now('12-layers-1.html', 1, false); now('13-layers-3.html', 3, false); now('14-older.html', 1, true); tree(); question(); awayScreen(); session(); refused(); tokens(); find(); handover(); narrow(); stop();
fs.writeFileSync(path.join(here, 'facts.json'), JSON.stringify({ reading: new Date(READ).toISOString(), facts: FACTS }, null, 1));
const by = {}; for (const f of FACTS) by[f.how] = (by[f.how] || 0) + 1;
console.log('screens written: 14 · statements:', FACTS.length, JSON.stringify(by));
console.log('checks: havd tree', Mt(havdTree), '· other projects', otherProjects, '· denies', denies.length, '· away', when(awayFrom), when(awayTo), '· halt', when(haltAt), ago(haltAt), '· helper labels', JSON.stringify(helperLabels));
