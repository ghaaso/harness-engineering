// A minimal reader of a git repository's loose objects (the image has no git).
import { readFileSync, existsSync } from 'node:fs';
import { inflateSync } from 'node:zlib';
import { join } from 'node:path';

export function openRepo(work) {
  const dir = join(work, '.git');
  const cache = new Map();
  function obj(sha) {
    if (cache.has(sha)) return cache.get(sha);
    const p = join(dir, 'objects', sha.slice(0, 2), sha.slice(2));
    if (!existsSync(p)) throw Object.assign(new Error(`object ${sha} is not a loose object`), { setup: true });
    const raw = inflateSync(readFileSync(p));
    const nul = raw.indexOf(0);
    const [type] = raw.subarray(0, nul).toString().split(' ');
    const r = { type, body: raw.subarray(nul + 1) };
    cache.set(sha, r);
    return r;
  }
  function commit(sha) {
    const { body } = obj(sha);
    const text = body.toString('utf8');
    const cut = text.indexOf('\n\n');
    const head = text.slice(0, cut).split('\n');
    const message = text.slice(cut + 2);
    return {
      message,
      parents: head.filter((l) => l.startsWith('parent ')).map((l) => l.slice(7)),
      subject: message.split('\n')[0],
      tree: head.find((l) => l.startsWith('tree ')).slice(5),
    };
  }
  function tree(sha, prefix = '', out = new Map()) {
    const { body } = obj(sha);
    let i = 0;
    while (i < body.length) {
      const sp = body.indexOf(32, i);
      const nul = body.indexOf(0, sp);
      const mode = body.subarray(i, sp).toString();
      const name = body.subarray(sp + 1, nul).toString('utf8');
      const id = body.subarray(nul + 1, nul + 21).toString('hex');
      i = nul + 21;
      if (mode === '40000') tree(id, `${prefix}${name}/`, out);
      else out.set(`${prefix}${name}`, mode === '160000' ? `gitlink:${id}` : id); // a nested repository (gitlink) has no object here
    }
    return out;
  }
  const blob = (sha) => (sha.startsWith('gitlink:') ? '' : obj(sha).body.toString('utf8'));
  // commits after base up to head, newest first, following first parents
  function range(base, head) {
    const out = [];
    let cur = head;
    while (cur !== base) {
      const c = commit(cur);
      out.push({ sha: cur, ...c });
      if (c.parents.length === 0) throw Object.assign(new Error('the step commits do not follow the previous step commit: the base is not an ancestor of the head (history was amended or rebased)'), { session: true });
      cur = c.parents[0];
    }
    return out;
  }
  // files that differ between two commits: [{path, status: A|M|D, before, after}]
  function diff(base, head) {
    const a = tree(commit(base).tree);
    const b = tree(commit(head).tree);
    const out = [];
    for (const [p, id] of b) {
      if (!a.has(p)) out.push({ path: p, status: 'A', before: null, after: blob(id) });
      else if (a.get(p) !== id) out.push({ path: p, status: 'M', before: blob(a.get(p)), after: blob(id) });
    }
    for (const [p, id] of a) if (!b.has(p)) out.push({ path: p, status: 'D', before: blob(id), after: null });
    return out.sort((x, y) => (x.path < y.path ? -1 : 1));
  }
  function files(sha) {
    const t = tree(commit(sha).tree);
    return new Map([...t].map(([p, id]) => [p, () => blob(id)]));
  }
  return { commit, diff, files, range };
}
