// Planted-case tests of the design gate. Run: node .claude/hooks/design-gate.test.mjs
// Each case writes a made-up session (its transcript, its helpers' transcripts, a state file, a brief) in a temporary
// folder and feeds the hook one PreToolUse call. With KIT_HOOK_BIN_DIR set the same cases run a Rust port
// (hook-under-test.mjs); none exists for this hook yet.
import { runHook } from './hook-under-test.mjs';
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir, homedir } from 'node:os';
import { join, resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
const here = dirname(fileURLToPath(import.meta.url));
const HOOK = resolve(here, 'design-gate.mjs');
const base = mkdtempSync(join(tmpdir(), 'design-gate-'));
const SESS = 'abcd1234-0000-0000-0000-000000000000';
const T0 = Date.now() - 3 * 3600000;
const at = (min) => new Date(T0 + min * 60000).toISOString();
const SK = (name, file = 'SKILL.md') => join(homedir(), '.claude', 'skills', name, ...file.split('/'));
let n = 0, failed = 0, uid = 0;

// ---- transcript lines ----
const L = (o, min) => ({ parentUuid: null, isSidechain: false, uuid: 'u' + (++uid), sessionId: SESS, timestamp: at(min), ...o });
const prompt = (text, min = 0) => L({ type: 'user', message: { role: 'user', content: text } }, min);
const said = (text, min) => L({ type: 'assistant', message: { id: 'm' + (++uid), role: 'assistant', content: [{ type: 'text', text }] } }, min);
const call = (id, name, input, min, result = 'ok', err = false, tur) => [
  L({ type: 'assistant', message: { id: 'm' + id, role: 'assistant', content: [{ type: 'tool_use', id, name, input }] } }, min),
  L({ type: 'user', ...(tur ? { toolUseResult: tur } : {}), message: { role: 'user', content: [{ type: 'tool_result', tool_use_id: id, ...(err ? { is_error: true } : {}), content: result }] } }, min),
];
const skill = (id, name, min, err = false) => call(id, 'Skill', { skill: name }, min, err ? `<tool_use_error>Skill ${name} cannot be used with Skill tool due to disable-model-invocation. Ask the user to run /${name} themselves</tool_use_error>` : `Launching skill: ${name}`, err, err ? undefined : { success: true, commandName: name });
const readOf = (id, path, min, err = false, result = 'text') => call(id, 'Read', { file_path: path }, min, err ? '<tool_use_error>File does not exist.</tool_use_error>' : result, err);
const TAGS = '<command-message>impeccable</command-message>\n<command-name>/impeccable</command-name>';
// The owner's typed /impeccable as the app records it (session 81fb06d2): the human line, then the app's skill line.
const typed = (min, opt = {}) => {
  const pid = 'p' + (++uid);
  const h = L({ type: 'user', promptId: pid, origin: { kind: 'human' }, turnOrigin: 'human', message: { role: 'user', content: TAGS } }, min);
  const app = L({ type: 'user', promptId: pid, isMeta: true, turnCompanion: true, message: { role: 'user', content: [{ type: 'text', text: 'Base directory for this skill: C:\\Users\\User\\.claude\\skills\\impeccable\n\nThis skill gives you the tools...' }] } }, min);
  return opt.noApp ? [h] : [h, app];
};
const PICTURE_THREE = (w = 'main') => [...skill('s1', 'ux-designer', 2), ...readOf('r1', SK('ui-ux-pro-max', 'data/ux-guidelines.csv'), 3), ...readOf('r2', SK('web-design-guidelines'), 4)];

function setup(main = [], opt = {}) {
  const root = join(base, 'r' + (++n)), proj = join(root, 'projects'), sub = join(proj, SESS, 'subagents');
  mkdirSync(sub, { recursive: true });
  const w = (f, os) => writeFileSync(f, os.map((o) => JSON.stringify(o)).join('\n') + '\n');
  w(join(proj, SESS + '.jsonl'), [{ type: 'queue-operation', operation: 'enqueue', timestamp: at(0), sessionId: SESS }, ...main]);
  for (const h of opt.helpers || []) {
    writeFileSync(join(sub, `agent-${h.id}.meta.json`), JSON.stringify({ description: h.desc, toolUseId: 't' + h.id, spawnDepth: 1 }));
    w(join(sub, `agent-${h.id}.jsonl`), h.lines.map((o) => ({ ...o, isSidechain: true, agentId: h.id })));
  }
  mkdirSync(join(root, 'research-tree', 'build', 'briefs'), { recursive: true });
  if (opt.state) writeFileSync(join(root, 'research-tree', 'build', 'X-STATE.md'), `# state\nSession ${SESS.slice(0, 8)}, the design session.\n${opt.state}\n`);
  for (const [p, t] of Object.entries(opt.files || {})) { mkdirSync(dirname(join(root, p)), { recursive: true }); writeFileSync(join(root, p), t); }
  return { root, main: join(proj, SESS + '.jsonl'), sub };
}
function run(name, want, s, tool, input, opt = {}) {
  const raw = opt.raw ?? JSON.stringify({ session_id: SESS, transcript_path: opt.tp || s.main, hook_event_name: 'PreToolUse', tool_name: tool, tool_input: input, tool_use_id: 'cur', ...(opt.agent ? { agent_id: opt.agent } : {}) });
  const r = runHook(HOOK, [], { input: raw, env: { ...process.env, DESIGN_GATE_ROOT: s.root }, encoding: 'utf8' });
  const got = r.status === 2 ? 'deny' : r.status === 0 ? 'allow' : 'exit ' + r.status;
  let ok = got === want && (want !== 'deny' || (r.stderr.startsWith('design gate (fp1-0003') && r.stderr.trim().split('\n').length === 1));
  if (ok && opt.says) ok = r.stderr.includes(opt.says);
  if (ok && opt.not) ok = !r.stderr.includes(opt.not);
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}: ${got} | ${(r.stderr || r.stdout).trim().slice(0, 150)}`);
}
const ART = { file_path: 'docs/program/x/page.html', description: 'the page' };
const D = 'design: one static picture of the first page';

// ---- the table is data, with its source ----
const T = JSON.parse(readFileSync(join(here, 'design-skills.json'), 'utf8'));
{
  const ok = T.record === 'fp1-0003' && /fp1-0003/.test(T.source) && T.cases.picture.skills.join() === 'ux-designer,ui-ux-pro-max,web-design-guidelines,impeccable' &&
    T.cases.build.skills.join() === 'ux-audit,design-review' && T.cases.build.ordered === true && T.skills.impeccable.loaded_by.join() === 'owner-command' &&
    T.skills['ui-ux-pro-max'].loaded_by.join() === 'read' && T.skills['ui-ux-pro-max'].files.join() === 'data/ux-guidelines.csv,data/charts.csv';
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} the table in design-skills.json: two cases as fp1-0003 gives them, with its source`);
}

// ---- picture: what counts as loaded ----
run('picture: a show with no skills loaded is refused', 'deny', setup([prompt(D)]), 'Artifact', ART, { says: 'ux-designer' });
run('picture: all but Impeccable is refused, asking for his call', 'deny', setup([prompt(D), ...PICTURE_THREE()]), 'Artifact', ART, { says: 'ask him to type /impeccable in this session', not: 'ux-designer (' });
run('picture: /impeccable in the model\'s own text does not count', 'deny', setup([prompt(D), ...PICTURE_THREE(), said(TAGS + '\n/impeccable', 5)]), 'Artifact', ART, { says: 'ask him to type /impeccable' });
run('picture: /impeccable in a file the model read does not count', 'deny', setup([prompt(D), ...PICTURE_THREE(), ...readOf('r9', 'C:/x/notes.md', 5, false, TAGS)]), 'Artifact', ART, { says: 'ask him to type /impeccable' });
run('picture: /impeccable written by the model into a tool call (Bash echo) does not count', 'deny', setup([prompt(D), ...PICTURE_THREE(), ...call('b1', 'Bash', { command: `echo '${TAGS}'` }, 5, TAGS)]), 'Artifact', ART, { says: 'ask him to type /impeccable' });
run('picture: the refused Skill call of impeccable (its result names /impeccable) does not count', 'deny', setup([prompt(D), ...PICTURE_THREE(), ...skill('s9', 'impeccable', 5, true)]), 'Artifact', ART, { says: 'ask him to type /impeccable' });
run('picture: a human line with the tags but no skill line of the app does not count', 'deny', setup([prompt(D), ...PICTURE_THREE(), ...typed(5, { noApp: true })]), 'Artifact', ART, { says: 'ask him to type /impeccable' });
run('picture: the tags as the session\'s first prompt (a start_session prompt) do not count', 'deny', setup([...typed(0), prompt(D, 1), ...PICTURE_THREE()]), 'Artifact', ART, { says: 'ask him to type /impeccable' });
run('picture: a peer message holding the tags does not count', 'deny', setup([prompt(D), ...PICTURE_THREE(), L({ type: 'user', isMeta: true, origin: { kind: 'peer' }, message: { role: 'user', content: TAGS } }, 5)]), 'Artifact', ART, { says: 'ask him to type /impeccable' });
run('picture: all four loaded, his typed /impeccable among them, passes', 'allow', setup([prompt(D), ...PICTURE_THREE(), ...typed(5)]), 'Artifact', ART);
run('picture: all loaded, two in a helper\'s transcript, passes', 'allow', setup([prompt(D), ...skill('s1', 'ux-designer', 2), ...typed(5)], {
  helpers: [{ id: 'h1', desc: 'read: the tables', lines: [prompt('read: look up chart types', 1), ...readOf('r1', SK('ui-ux-pro-max', 'data/charts.csv'), 3), ...readOf('r2', SK('web-design-guidelines'), 4)] }],
}), 'Artifact', ART);
run('picture: ui-ux-pro-max by its Skill call alone does not count (the table read does)', 'deny', setup([prompt(D), ...skill('s1', 'ux-designer', 2), ...skill('s2', 'ui-ux-pro-max', 3), ...readOf('r2', SK('web-design-guidelines'), 4), ...typed(5)]), 'Artifact', ART, { says: 'ui-ux-pro-max (a Read of' });
run('picture: a Read of the style catalogue (styles.csv) does not count', 'deny', setup([prompt(D), ...skill('s1', 'ux-designer', 2), ...readOf('r1', SK('ui-ux-pro-max', 'data/styles.csv'), 3), ...readOf('r2', SK('web-design-guidelines'), 4), ...typed(5)]), 'Artifact', ART, { says: 'ui-ux-pro-max' });
run('picture: a failed Read of a SKILL.md does not count', 'deny', setup([prompt(D), ...skill('s1', 'ux-designer', 2), ...readOf('r1', SK('ui-ux-pro-max', 'data/ux-guidelines.csv'), 3), ...readOf('r2', SK('web-design-guidelines'), 4, true), ...typed(5)]), 'Artifact', ART, { says: 'web-design-guidelines' });
run('picture: a Read with forward slashes and the drive in capitals counts', 'allow', setup([prompt(D), ...skill('s1', 'ux-designer', 2), ...readOf('r1', SK('ui-ux-pro-max', 'data/ux-guidelines.csv').replace(/\\/g, '/').toUpperCase(), 3), ...readOf('r2', SK('web-design-guidelines'), 4), ...typed(5)]), 'Artifact', ART);
run('picture: a load copied from an earlier session (another session id) does not count', 'deny', setup([prompt(D), { ...skill('s1', 'ux-designer', 2)[0], sessionId: 'old' }, { ...skill('s1', 'ux-designer', 2)[1], sessionId: 'old' }, ...readOf('r1', SK('ui-ux-pro-max', 'data/ux-guidelines.csv'), 3), ...readOf('r2', SK('web-design-guidelines'), 4), ...typed(5)]), 'Artifact', ART, { says: 'ux-designer' });

// ---- build: ux-audit, then design-review ----
const BUILD = { state: 'Design case: build' };
run('build: design-review loaded before ux-audit is refused', 'deny', setup([prompt('build: the first page in Rust'), ...skill('a1', 'design-review', 2), ...skill('a2', 'ux-audit', 4)], BUILD), 'SendUserFile', { files: ['shot.png'] }, { says: 'design-review was loaded before ux-audit' });
run('build: ux-audit, then design-review passes (no Impeccable asked)', 'allow', setup([prompt('build: the first page in Rust'), ...skill('a1', 'ux-audit', 2), ...readOf('a2', SK('design-review'), 4)], BUILD), 'SendUserFile', { files: ['shot.png'] });
run('build: design-review again after ux-audit passes', 'allow', setup([prompt('build: the first page in Rust'), ...skill('a1', 'design-review', 2), ...skill('a2', 'ux-audit', 4), ...skill('a3', 'design-review', 6)], BUILD), 'SendUserFile', { files: ['shot.png'] });
run('build: only ux-audit loaded is refused', 'deny', setup([prompt('build: the first page in Rust'), ...skill('a1', 'ux-audit', 2)], BUILD), 'Artifact', ART, { says: 'design-review' });
run('build: the case from a "Design case: build" line in the first prompt', 'allow', setup([prompt(D + '\nDesign case: build'), ...skill('a1', 'ux-audit', 2), ...skill('a2', 'design-review', 4)]), 'Artifact', ART);

// ---- which sessions are design tasks ----
run('a non-design session\'s Artifact passes', 'allow', setup([prompt('analyse: the graph results of the five runs')]), 'Artifact', ART);
run('a state file line "Design case: picture" makes a design task', 'deny', setup([prompt('build: the page script')], { state: 'Design case: picture' }), 'Artifact', ART, { says: 'case picture' });
run('a first prompt naming a skill of the table makes a design task', 'deny', setup([prompt('build: redraw the page with ux-designer')]), 'Artifact', ART);
run('a first prompt naming fp1-0003 makes a design task', 'deny', setup([prompt('build: the page, by fp1-0003')]), 'Artifact', ART);
run('words of UI work in the first prompt make a design task', 'deny', setup([prompt('build: redo the UI of the monitor so it reads at a glance')]), 'Artifact', ART);
run('the kind after the app\'s Background part counts', 'deny', setup([prompt('<system-reminder>\nLinked sessions now: top = x.\n</system-reminder>\n\nBackground (from the session that started this one):\nThe owner asked for a picture.\n\nTask:\ndesign: draw it')]), 'Artifact', ART);
run('a session reminder naming design-review does not make a design task', 'allow', setup([prompt('<system-reminder>\nLinked sessions now: design-review-run = x.\n</system-reminder>\n\nanalyse: the token counts')]), 'Artifact', ART);
const hs = setup([prompt('analyse: the counts')], { helpers: [{ id: 'h2', desc: 'design: draw the page', lines: [prompt('Draw the first page.', 1)] }] });
run('a helper whose kind is design is held by its own show', 'deny', hs, 'mcp__visualize__show_widget', { title: 'x', widget_code: '<svg/>' }, { agent: 'h2', tp: join(hs.sub, 'agent-h2.jsonl') });
const hs2 = setup([prompt(D)], { helpers: [{ id: 'h3', desc: 'locate: the shots', lines: [prompt('Find the screenshots.', 1)] }] });
run('a helper of a design session is held too', 'deny', hs2, 'SendUserFile', { files: ['a.svg'] }, { agent: 'h3', tp: join(hs2.sub, 'agent-h3.jsonl') });

// ---- what is a show ----
const S0 = () => setup([prompt(D)]);
run('show: SendUserFile of a .png is refused', 'deny', S0(), 'SendUserFile', { files: ['docs/x/first-page.png'], display: 'render' });
run('show: SendUserFile of a .pdf is refused', 'deny', S0(), 'SendUserFile', { files: ['docs/x/page.pdf'] });
run('show: SendUserFile of a .md is no show and passes', 'allow', S0(), 'SendUserFile', { files: ['docs/x/notes.md'] });
run('show: navigate to a file:// page is refused', 'deny', S0(), 'mcp__Claude_Browser__navigate', { url: 'file:///C:/x/page.html' });
run('show: navigate to localhost is refused', 'deny', S0(), 'mcp__Claude_Browser__navigate', { url: 'http://localhost:5173/' });
run('show: navigate to a web site passes', 'allow', S0(), 'mcp__Claude_Browser__navigate', { url: 'https://example.com/' });
run('show: browser_batch with a local navigate is refused', 'deny', S0(), 'mcp__Claude_Browser__browser_batch', { actions: [{ name: 'navigate', input: { url: 'file:///C:/x/page.html' } }, { name: 'computer', input: { action: 'screenshot' } }] });
run('show: browser_batch of screenshots only passes', 'allow', S0(), 'mcp__Claude_Browser__browser_batch', { actions: [{ name: 'computer', input: { action: 'screenshot' } }] });
run('show: preview_start is refused', 'deny', S0(), 'mcp__Claude_Browser__preview_start', { name: 'rust-session-tool' });
run('show: show_widget is refused', 'deny', S0(), 'mcp__visualize__show_widget', { title: 'x', widget_code: '<svg/>' });
run('show: show_pane of the preview is refused', 'deny', S0(), 'mcp__ccd_view__show_pane', { pane: 'preview' });
run('show: an Artifact action other than publish passes', 'allow', S0(), 'Artifact', { action: 'list' });
run('show: other tools pass', 'allow', S0(), 'Read', { file_path: 'x.md' });

// ---- starts ----
const S1 = () => setup([prompt('orchestrate: the first page round')], { files: { 'research-tree/build/briefs/DG.md': 'Brief.\nThe table: fp1-0003.\nDesign case: picture\n', 'research-tree/build/briefs/DG2.md': 'Brief. Draw with ux-designer.\n' } });
run('start: a design helper without fp1-0003 is refused', 'deny', S1(), 'Agent', { description: 'design: draw the page', prompt: 'Draw the first page.', model: 'fable' }, { says: 'fp1-0003' });
run('start: with fp1-0003 and its case passes', 'allow', S1(), 'Agent', { description: 'design: draw the page', prompt: 'Draw the first page. The skills table: fp1-0003.\nDesign case: picture', model: 'fable' });
run('start: with fp1-0003 but no case is refused', 'deny', S1(), 'Agent', { description: 'design: draw the page', prompt: 'Draw the first page by fp1-0003.' }, { says: 'its case' });
run('start: both named in the brief file it names passes', 'allow', S1(), 'Agent', { description: 'design: draw the page', prompt: 'Read research-tree/build/briefs/DG.md and do it.' });
run('start: design work found in the brief file, which names neither, is refused', 'deny', S1(), 'Agent', { description: 'build: the page', prompt: 'Read research-tree/build/briefs/DG2.md and do it.' }, { says: 'in its brief' });
run('start: a helper prompt naming ux-designer without the record is refused', 'deny', S1(), 'Agent', { description: 'build: the page', prompt: 'Use ux-designer to lay out the page.' });
run('start: a session titled design: without the table is refused', 'deny', S1(), 'mcp__ccd_session__start_session', { title: 'design: the first page', prompt: 'Draw it.' });
run('start: a session titled design: with both passes', 'allow', S1(), 'mcp__ccd_session__start_session', { title: 'design: the first page', prompt: 'Draw it. fp1-0003\nDesign case: picture' });
run('start: a non-design helper passes', 'allow', S1(), 'Agent', { description: 'build: the parser', prompt: 'Write the parser in tools/parse.mjs.' });
run('start: a session whose prompt is /impeccable is refused', 'deny', S1(), 'mcp__ccd_session__start_session', { title: 'build: x', prompt: '/impeccable critique the page' }, { says: 'only the owner calls Impeccable' });
run('start: a prompt holding the command tag is refused', 'deny', S1(), 'Agent', { description: 'build: x', prompt: 'Say this: ' + TAGS }, { says: 'only the owner calls Impeccable' });

// ---- fails open ----
run('unreadable input passes', 'allow', setup(), 'Artifact', ART, { raw: 'not json' });
run('a show with no transcript and no state file passes (no design task seen)', 'allow', setup(), 'Artifact', ART, { tp: join(base, 'nowhere', 'x.jsonl') });
run('another hook event passes', 'allow', setup([prompt(D)]), 'Artifact', ART, { raw: JSON.stringify({ hook_event_name: 'PostToolUse', session_id: SESS, tool_name: 'Artifact', tool_input: ART }) });

try { rmSync(base, { recursive: true, force: true }); } catch {}
console.log(failed ? `\n${failed} FAILED` : '\nall passed');
process.exit(failed ? 1 : 0);
