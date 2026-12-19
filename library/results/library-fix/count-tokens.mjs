// Count a session's tokens from its transcript, once per message id, subagents included.
// Tokens = input + cache creation + cache read + output (the repository's way of counting).
// Usage: node research-tree/build/library-fix/count-tokens.mjs <marker>
//   <marker>: a word that appears in the first 300 KB of the session's own transcript (its brief),
//   such as its session letter "lib-fix2-S3". Prints each matching transcript and its total in M.
import fs from 'fs';
import path from 'path';
import os from 'os';

const marker = process.argv[2];
if (!marker) { console.error('usage: node count-tokens.mjs <marker>'); process.exit(2); }
const base = path.join(os.homedir(), '.claude', 'projects', 'C--Users-User-Documents-projects-harness-engineering');

function count(files) {
  const seen = new Map();
  for (const f of files) {
    for (const line of fs.readFileSync(f, 'utf8').split('\n')) {
      if (!line) continue;
      let o; try { o = JSON.parse(line); } catch { continue; }
      const m = o.message;
      if (!m || !m.usage || !m.id) continue;
      const u = m.usage;
      const t = (u.input_tokens || 0) + (u.cache_creation_input_tokens || 0) + (u.cache_read_input_tokens || 0) + (u.output_tokens || 0);
      seen.set(m.id, Math.max(seen.get(m.id) || 0, t));
    }
  }
  let s = 0; for (const v of seen.values()) s += v;
  return { msgs: seen.size, total: s };
}

const since = Date.now() - 3 * 24 * 3600 * 1000;
for (const name of fs.readdirSync(base)) {
  if (!name.endsWith('.jsonl')) continue;
  const f = path.join(base, name);
  if (fs.statSync(f).mtimeMs < since) continue;
  const fd = fs.openSync(f, 'r'); const buf = Buffer.alloc(300000);
  const n = fs.readSync(fd, buf, 0, 300000, 0); fs.closeSync(fd);
  // The marker must be in the session's first user message (its brief), not anywhere it later read.
  let first = '';
  for (const line of buf.subarray(0, n).toString('utf8').split('\n')) {
    let o; try { o = JSON.parse(line); } catch { continue; }
    if (o.type === 'user' && o.message) { first = JSON.stringify(o.message); break; }
  }
  if (!first.includes(marker)) continue;
  const id = name.slice(0, -6);
  const files = [f];
  const sub = path.join(base, id, 'subagents');
  if (fs.existsSync(sub)) for (const s of fs.readdirSync(sub)) if (s.endsWith('.jsonl')) files.push(path.join(sub, s));
  const r = count(files);
  console.log(`${id}  ${files.length} files  ${r.msgs} messages  ${(r.total / 1e6).toFixed(2)} M`);
}
