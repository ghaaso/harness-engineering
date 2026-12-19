// The plan reader's oracle, part 1: freezes the six transcripts of the approved second drawing (C:/planview-poc/v2/,
// owner: r58-0039) into fixture/, keeping every field extract2.mjs reads and cutting what it never reads (long tool
// results to the 220 characters it keeps, written file bodies to their line count, helper prompts). Run once:
//   node make-fixture.mjs <the .claude/projects folder of this repository>
// Then run-oracle.mjs writes expected.json from the fixture with the drawing's own extractor.
import fs from 'node:fs';
import path from 'node:path';

const SRC = process.argv[2];
const OUT = path.join(path.dirname(new URL(import.meta.url).pathname).replace(/^\/([A-Za-z]:)/, '$1'), 'fixture');
const IDS = ['2161cf88', 'a3167e3c', 'c448ee79', 'cf4dea8a', '5fad4d6f', 'e2d4eef2', 'd6598278'];
// a JavaScript slice that does not end on half of a surrogate pair (so the fixture is valid UTF-8 JSON)
const cut = (s, n) => { let x = String(s).slice(0, n); if (/[\ud800-\udbff]$/.test(x)) x = x.slice(0, -1); return x };
let fallbacks = 0;

function input(name, i) {
  if (!i || typeof i !== 'object') return i;
  const o = {};
  for (const k of ['description', 'subagent_type', 'model', 'items', 'advance', 'done', 'start', 'scope', 'file_path', 'notebook_path', 'title', 'to', 'session_id', 'sessionId', 'target', 'path'])
    if (k in i) o[k] = i[k];
  if ('content' in i) o.content = typeof i.content === 'string' ? '\n'.repeat(i.content.split('\n').length - 1) : i.content;
  if ('command' in i) o.command = cut(i.command, 70);
  if (Array.isArray(i.questions)) o.questions = i.questions.slice(0, 1).map(q => ({ question: cut(q?.question || '', 100) }));
  if (Array.isArray(i.files)) o.files = i.files.slice(0, 1);
  if (/send_message$|SendMessage$/.test(name) && !(i.session_id || i.sessionId || i.to || i.target)) fallbacks++;
  return o;
}
function result(r) {
  if (!r) return r;
  if (typeof r === 'string') return r.slice(0, 1);
  if (Array.isArray(r)) return [];
  if (typeof r !== 'object') return r;
  const o = {};
  if ('type' in r) o.type = r.type;
  if ('agentId' in r) o.agentId = r.agentId;
  if (Array.isArray(r.structuredPatch)) o.structuredPatch = r.structuredPatch.map(h => ({ lines: (h?.lines || []).map(l => String(l).slice(0, 1)) }));
  return o;
}
function line(o, helper) {
  const k = {};
  for (const f of ['type', 'timestamp', 'customTitle', 'isMeta']) if (f in o) k[f] = o[f];
  if ('toolUseResult' in o) k.toolUseResult = result(o.toolUseResult);
  const m = o.message;
  if (!m || (o.type !== 'assistant' && o.type !== 'user')) return k;
  if (o.type === 'assistant') {
    k.message = { id: m.id, model: m.model };
    if (m.usage) { k.message.usage = {}; for (const f of ['input_tokens', 'cache_creation_input_tokens', 'cache_read_input_tokens', 'output_tokens']) if (f in m.usage) k.message.usage[f] = m.usage[f] }
    k.message.content = (m.content || []).filter(c => c.type === 'tool_use').map(c => ({ type: c.type, id: c.id, name: c.name, input: input(c.name, c.input) }));
    return k;
  }
  const cont = m.content;
  if (typeof cont === 'string') { k.message = { content: helper ? '' : cont }; return k }
  k.message = { content: (cont || []).flatMap(c => {
    if (c.type === 'tool_result') { const t = typeof c.content === 'string' ? c.content : (c.content || []).map(x => x.text || '').join(' '); return [{ type: c.type, tool_use_id: c.tool_use_id, is_error: c.is_error, content: cut(t, 220) }] }
    if (c.type === 'text' && !helper) return [{ type: 'text', text: c.text }];
    return [];
  }) };
  return k;
}
const reduce = (src, dst, helper) => {
  const out = fs.readFileSync(src, 'utf8').split('\n').filter(Boolean).map(l => { try { return JSON.stringify(line(JSON.parse(l), helper)) } catch { return null } }).filter(Boolean);
  fs.writeFileSync(dst, out.join('\n') + '\n');
};

fs.rmSync(OUT, { recursive: true, force: true }); fs.mkdirSync(OUT, { recursive: true });
const all = fs.readdirSync(SRC);
for (const id of IDS) {
  const f = all.find(x => x.startsWith(id) && x.endsWith('.jsonl')); const base = f.replace('.jsonl', '');
  reduce(path.join(SRC, f), path.join(OUT, f), false);
  const sd = path.join(SRC, base, 'subagents'); if (!fs.existsSync(sd)) continue;
  const od = path.join(OUT, base, 'subagents'); fs.mkdirSync(od, { recursive: true });
  for (const x of fs.readdirSync(sd)) {
    if (x.endsWith('.meta.json')) { let m; try { m = JSON.parse(fs.readFileSync(path.join(sd, x), 'utf8')) } catch { continue } fs.writeFileSync(path.join(od, x), JSON.stringify({ toolUseId: m.toolUseId, finished: m.finished })) }
    else if (x.endsWith('.jsonl')) reduce(path.join(sd, x), path.join(od, x), true);
  }
}
console.log('fixture written; send calls with no addressee field:', fallbacks);
