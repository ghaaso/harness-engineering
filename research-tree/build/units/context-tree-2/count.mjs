// Counts a Claude Code transcript's tokens once per message id, and prints the last call's window and the peak.
// Usage: node research-tree/build/units/context-tree-2/count.mjs <transcript .jsonl>
// A session's transcript is under C:/Users/User/.claude/projects/<project folder>/<session id>.jsonl; the session id
// is in the path of the session's scratchpad folder.
import fs from 'node:fs';
const p = process.argv[2];
if (!p) { console.error('usage: node count.mjs <transcript .jsonl>'); process.exit(2); }
const ctx = (u) => (u.input_tokens || 0) + (u.cache_creation_input_tokens || 0) + (u.cache_read_input_tokens || 0);
const m = new Map(); let last = null, peak = 0;
for (const l of fs.readFileSync(p, 'utf8').split('\n')) {
  if (!l.includes('"usage"')) continue;
  try {
    const o = JSON.parse(l);
    const u = o.message && o.message.usage, id = o.message && o.message.id;
    if (!u || !id || o.isSidechain) continue;
    m.set(id, u); last = u; peak = Math.max(peak, ctx(u));
  } catch {}
}
let total = 0;
for (const u of m.values()) total += ctx(u) + (u.output_tokens || 0);
console.log(`message ids ${m.size}  total ${total}  last window ${last ? ctx(last) : 0}  peak ${peak}`);
