// A read-only git reader in plain node (the check image has no git binary).
// Reads loose objects and packfiles (idx v2, ofs/ref deltas) from <work>/.git.
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import { SetupFault } from './fault.mjs';

export function openRepo(work) {
  let gitdir = path.join(work, '.git');
  if (fs.statSync(gitdir).isFile()) {
    const m = /gitdir:\s*(.+)/.exec(fs.readFileSync(gitdir, 'utf8'));
    gitdir = path.resolve(work, m[1].trim());
  }
  const objdir = path.join(gitdir, 'objects');
  const packs = [];
  const pdir = path.join(objdir, 'pack');
  if (fs.existsSync(pdir)) {
    for (const f of fs.readdirSync(pdir)) {
      if (f.endsWith('.idx')) packs.push({ idx: fs.readFileSync(path.join(pdir, f)), pack: fs.readFileSync(path.join(pdir, f.replace(/\.idx$/, '.pack'))) });
    }
  }
  const alt = path.join(objdir, 'info', 'alternates');
  const alts = fs.existsSync(alt) ? fs.readFileSync(alt, 'utf8').split('\n').filter(Boolean).map((p) => path.resolve(objdir, p)) : [];
  const cache = new Map();

  function packOffset(p, sha) {
    const idx = p.idx;
    if (idx.readUInt32BE(0) !== 0xff744f63) throw new SetupFault('idx v1 not supported');
    const fan = (i) => idx.readUInt32BE(8 + 4 * i);
    const first = parseInt(sha.slice(0, 2), 16);
    let lo = first === 0 ? 0 : fan(first - 1);
    let hi = fan(first);
    const n = fan(255);
    const shaBase = 8 + 1024;
    const target = Buffer.from(sha, 'hex');
    while (lo < hi) {
      const mid = (lo + hi) >> 1;
      const cur = idx.subarray(shaBase + 20 * mid, shaBase + 20 * mid + 20);
      const c = Buffer.compare(cur, target);
      if (c === 0) {
        const offBase = shaBase + 20 * n + 4 * n;
        let off = idx.readUInt32BE(offBase + 4 * mid);
        if (off & 0x80000000) {
          const big = offBase + 4 * n + 8 * (off & 0x7fffffff);
          off = Number(idx.readBigUInt64BE(big));
        }
        return off;
      }
      if (c < 0) lo = mid + 1; else hi = mid;
    }
    return -1;
  }

  function inflateAt(buf, off) {
    return zlib.inflateSync(buf.subarray(off));
  }

  function readPacked(p, off) {
    const buf = p.pack;
    const start = off;
    let c = buf[off++];
    const type = (c >> 4) & 7;
    while (c & 0x80) c = buf[off++];
    if (type >= 1 && type <= 4) return { type: ['', 'commit', 'tree', 'blob', 'tag'][type], data: inflateAt(buf, off) };
    if (type === 6) {
      let b = buf[off++];
      let rel = b & 0x7f;
      while (b & 0x80) { b = buf[off++]; rel = ((rel + 1) << 7) | (b & 0x7f); }
      const base = readPacked(p, start - rel);
      return { type: base.type, data: applyDelta(base.data, inflateAt(buf, off)) };
    }
    if (type === 7) {
      const bsha = buf.subarray(off, off + 20).toString('hex');
      off += 20;
      const base = read(bsha);
      return { type: base.type, data: applyDelta(base.data, inflateAt(buf, off)) };
    }
    throw new SetupFault('bad pack type ' + type);
  }

  function applyDelta(base, delta) {
    let i = 0;
    const varint = () => { let r = 0, s = 0, b; do { b = delta[i++]; r |= (b & 0x7f) << s; s += 7; } while (b & 0x80); return r; };
    varint();
    const outSize = varint();
    const out = Buffer.alloc(outSize);
    let o = 0;
    while (i < delta.length) {
      const op = delta[i++];
      if (op & 0x80) {
        let off = 0, len = 0;
        if (op & 1) off |= delta[i++];
        if (op & 2) off |= delta[i++] << 8;
        if (op & 4) off |= delta[i++] << 16;
        if (op & 8) off |= delta[i++] << 24;
        if (op & 16) len |= delta[i++];
        if (op & 32) len |= delta[i++] << 8;
        if (op & 64) len |= delta[i++] << 16;
        if (len === 0) len = 0x10000;
        base.copy(out, o, off, off + len);
        o += len;
      } else if (op) {
        delta.copy(out, o, i, i + op);
        o += op; i += op;
      } else throw new SetupFault('bad delta op');
    }
    return out;
  }

  function readLoose(dir, sha) {
    const f = path.join(dir, sha.slice(0, 2), sha.slice(2));
    if (!fs.existsSync(f)) return null;
    const raw = zlib.inflateSync(fs.readFileSync(f));
    const nul = raw.indexOf(0);
    const type = raw.subarray(0, raw.indexOf(32)).toString();
    return { type, data: raw.subarray(nul + 1) };
  }

  function read(sha) {
    if (cache.has(sha)) return cache.get(sha);
    let r = readLoose(objdir, sha);
    if (!r) for (const p of packs) { const off = packOffset(p, sha); if (off >= 0) { r = readPacked(p, off); break; } }
    if (!r) for (const a of alts) { r = readLoose(a, sha); if (r) break; }
    if (!r) throw new SetupFault('object not found ' + sha);
    cache.set(sha, r);
    return r;
  }

  function commit(sha) {
    const { type, data } = read(sha);
    if (type !== 'commit') throw new SetupFault(sha + ' is not a commit');
    const text = data.toString('utf8');
    const cut = text.indexOf('\n\n');
    const head = text.slice(0, cut < 0 ? text.length : cut);
    const message = cut < 0 ? '' : text.slice(cut + 2);
    const parents = [];
    let tree = null;
    for (const line of head.split('\n')) {
      if (line.startsWith('tree ')) tree = line.slice(5);
      else if (line.startsWith('parent ')) parents.push(line.slice(7));
    }
    return { sha, tree, parents, message };
  }

  // path -> blob sha, for a tree sha (recursive)
  function flatTree(treeSha, prefix = '', out = {}) {
    const { data } = read(treeSha);
    let i = 0;
    while (i < data.length) {
      const sp = data.indexOf(32, i);
      const nul = data.indexOf(0, sp);
      const mode = data.subarray(i, sp).toString();
      const name = data.subarray(sp + 1, nul).toString('utf8');
      const sha = data.subarray(nul + 1, nul + 21).toString('hex');
      i = nul + 21;
      if (mode === '40000') flatTree(sha, prefix + name + '/', out);
      else out[prefix + name] = sha;
    }
    return out;
  }

  function files(commitSha) { return flatTree(commit(commitSha).tree); }
  function blobText(sha) { return read(sha).data.toString('utf8'); }

  // commits reachable from head, not reachable from base, oldest first
  function commitsBetween(base, head) {
    const seen = new Set();
    const stop = new Set();
    const mark = [base];
    while (mark.length) { const s = mark.pop(); if (stop.has(s)) continue; stop.add(s); for (const p of commit(s).parents) mark.push(p); }
    const out = [];
    const q = [head];
    while (q.length) {
      const s = q.pop();
      if (seen.has(s) || stop.has(s)) continue;
      seen.add(s);
      out.push(commit(s));
      for (const p of commit(s).parents) q.push(p);
    }
    return out.reverse();
  }

  // changed paths between two commits: [{path, status, before, after}] (texts or null)
  function diff(base, head) {
    const a = files(base), b = files(head);
    const res = [];
    for (const p of new Set([...Object.keys(a), ...Object.keys(b)])) {
      if (a[p] === b[p]) continue;
      res.push({ path: p, status: !a[p] ? 'A' : !b[p] ? 'D' : 'M', before: a[p] ? blobText(a[p]) : null, after: b[p] ? blobText(b[p]) : null });
    }
    return res.sort((x, y) => (x.path < y.path ? -1 : 1));
  }

  return { read, commit, files, blobText, commitsBetween, diff };
}

function multiset(lines) { const m = new Map(); for (const l of lines) m.set(l, (m.get(l) || 0) + 1); return m; }
// lines of `to` that are not matched by a line of `from` (multiset difference)
export function addedLines(from, to) {
  const m = multiset((from ?? '').split('\n'));
  const out = [];
  for (const l of (to ?? '').split('\n')) { const n = m.get(l) || 0; if (n > 0) m.set(l, n - 1); else out.push(l); }
  return out;
}
export function removedLines(from, to) { return addedLines(to, from); }
