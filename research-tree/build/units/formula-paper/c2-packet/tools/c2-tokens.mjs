// node c2-tokens.mjs <transcript folder>
// Sums input, cache creation, cache read and output tokens over every .jsonl file in the folder and
// below it (subagent transcripts included), once per message id: a transcript repeats a message's
// usage on each of its content lines. Prints the four sums, their total, and the first and last timestamps.
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';

const root = process.argv[2];
if (!root) { console.error('usage: node c2-tokens.mjs <transcript folder>'); process.exit(1); }

function files(dir) {
  let out = [];
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    const s = statSync(p);
    if (s.isDirectory()) out = out.concat(files(p));
    else if (name.endsWith('.jsonl')) out.push(p);
  }
  return out;
}

const seen = new Map(); // key -> usage (the last copy seen wins; copies of one message agree in the input fields)
let first = null, last = null, nfiles = 0, nlines = 0;
for (const f of files(root)) {
  nfiles++;
  for (const line of readFileSync(f, 'utf8').split('\n')) {
    if (!line.trim()) continue;
    let o; try { o = JSON.parse(line); } catch { continue; }
    nlines++;
    if (o.timestamp) {
      if (first === null || o.timestamp < first) first = o.timestamp;
      if (last === null || o.timestamp > last) last = o.timestamp;
    }
    const m = o.message;
    if (!m || !m.usage || m.role !== 'assistant') continue;
    const key = m.id || o.uuid;
    const prev = seen.get(key);
    // output_tokens may grow across copies of a streamed message: keep the largest
    if (!prev || (m.usage.output_tokens || 0) >= (prev.output_tokens || 0)) seen.set(key, m.usage);
  }
}
const sum = { input: 0, cache_creation: 0, cache_read: 0, output: 0 };
for (const u of seen.values()) {
  sum.input += u.input_tokens || 0;
  sum.cache_creation += u.cache_creation_input_tokens || 0;
  sum.cache_read += u.cache_read_input_tokens || 0;
  sum.output += u.output_tokens || 0;
}
const total = sum.input + sum.cache_creation + sum.cache_read + sum.output;
console.log(`files ${nfiles}  messages ${seen.size}`);
console.log(`input ${sum.input}`);
console.log(`cache_creation ${sum.cache_creation}`);
console.log(`cache_read ${sum.cache_read}`);
console.log(`output ${sum.output}`);
console.log(`total ${total}`);
console.log(`first ${first}`);
console.log(`last ${last}`);
// DONE
