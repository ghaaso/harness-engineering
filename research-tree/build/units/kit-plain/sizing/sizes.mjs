// sizes.mjs: sizes of what each job needs, from public registry metadata only (HEAD of npm tarballs, PyPI JSON,
// Docker Hub tag JSON). Usage: node sizes.mjs <dir with the lock files> <out.json>
import fs from 'node:fs';
import path from 'node:path';
const [dir, outFile] = process.argv.slice(2);
const read = (f) => fs.readFileSync(path.join(dir, f), 'utf8');

function yarnUrls(text) {
  const set = new Map();
  let key = null;
  for (const line of text.split(/\r?\n/)) {
    if (/^\S/.test(line) && line.endsWith(':')) key = line.slice(0, -1);
    const m = line.match(/^\s+"?resolved"? "([^"#]+)/);
    if (m) {
      const u = m[1].replace('https://registry.yarnpkg.com/', 'https://registry.npmjs.org/');
      set.set(u, key);
    }
  }
  return set;
}
async function pool(items, n, fn) {
  const out = new Array(items.length); let i = 0;
  await Promise.all(Array.from({ length: n }, async () => { while (i < items.length) { const k = i++; out[k] = await fn(items[k]); } }));
  return out;
}
async function head(u) {
  for (let t = 0; t < 3; t++) {
    try { const r = await fetch(u, { headers: { Range: 'bytes=0-0' }, redirect: 'follow' }); await r.arrayBuffer(); const cr = r.headers.get('content-range') || ''; const nm = u.replace('https://registry.npmjs.org/', '').split('/-/')[0]; const ver = u.split('/-/')[1].slice(nm.split('/').pop().length + 1, -4); let unp = null; try { const m = await (await fetch(`https://registry.npmjs.org/${nm}/${ver}`)).json(); unp = m?.dist?.unpackedSize ?? null; } catch {} return { u, status: r.status === 206 ? 200 : r.status, bytes: Number(cr.split('/')[1] || 0), unp }; }
    catch (e) { if (t === 2) return { u, status: 0, bytes: 0, err: String(e) }; }
  }
}
const result = { npm: {}, pypi: {}, docker: {} };
for (const job of ['hono', 'core']) {
  const b = yarnUrls(read(`${job}-base.lock`)), e = yarnUrls(read(`${job}-end.lock`));
  const union = new Set([...b.keys(), ...e.keys()]);
  const all = [...union];
  const heads = await pool(all, 6, head);
  const by = new Map(heads.map((h) => [h.u, h]));
  const sum = (keys) => [...keys].reduce((s, u) => s + (by.get(u)?.bytes || 0), 0);
  const failed = heads.filter((h) => h.status !== 200);
  result.npm[job] = { base: { n: b.size, bytes: sum(b.keys()) }, end: { n: e.size, bytes: sum(e.keys()) },
    union: { n: union.size, bytes: sum(union), unpacked_known: heads.filter(h=>h.unp).length, unpacked_sum_known: heads.reduce((a,h)=>a+(h.unp||0),0), tgz_of_known: heads.filter(h=>h.unp).reduce((a,h)=>a+h.bytes,0) }, failed: failed.map((f) => [f.u, f.status, f.err || '']),
    largest: heads.sort((x, y) => y.bytes - x.bytes).slice(0, 8).map((h) => [h.u.split('/-/')[1], h.bytes]) };
  console.log(job, JSON.stringify({ base: result.npm[job].base, end: result.npm[job].end, union: result.npm[job].union, failed: failed.length }));
}
// PyPI: black-w2-4 at Python 3.7, the end commit's Pipfile.lock pins, plus the judge's tools of that date
const py = [['aiohttp', '3.5.4'], ['aiohttp-cors', '0.7.0'], ['appdirs', '1.4.3'], ['async-timeout', '3.0.1'], ['attrs', '19.1.0'],
  ['chardet', '3.0.4'], ['click', '7.0'], ['idna', '2.8'], ['multidict', '4.5.2'], ['toml', '0.10.0'], ['yarl', '1.3.0'],
  ['typed-ast', '1.3.1'], ['coverage', '4.5.3'], ['typing-extensions', '3.7.2'],
  ['pytest', '4.4.2'], ['py', '1.8.0'], ['six', '1.12.0'], ['more-itertools', '7.0.0'], ['atomicwrites', '1.3.0'], ['pluggy', '0.11.0'],
  ['importlib-metadata', '0.8'], ['zipp', '0.3.3'], ['idna-ssl', '1.1.0']];
for (const [n, v] of py) {
  try {
    const r = await fetch(`https://pypi.org/pypi/${n}/${v}/json`); const j = await r.json();
    const files = j.urls || [];
    const pick = files.find((f) => /cp37-cp37m-manylinux1_x86_64\.whl$/.test(f.filename)) || files.find((f) => /cp37-cp37m-manylinux.*x86_64\.whl$/.test(f.filename))
      || files.find((f) => /py3-none-any\.whl$|py2\.py3-none-any\.whl$/.test(f.filename)) || files.find((f) => f.packagetype === 'sdist');
    result.pypi[`${n}==${v}`] = pick ? { file: pick.filename, bytes: pick.size, upload: pick.upload_time } : { file: null, files: files.map((f) => f.filename) };
  } catch (e) { result.pypi[`${n}==${v}`] = { err: String(e) }; }
}
console.log('pypi', Object.values(result.pypi).reduce((s, x) => s + (x.bytes || 0), 0));
for (const [repo, tag] of [['node', '16-bullseye-slim'], ['node', '16-slim'], ['node', '10-slim'], ['node', '10-stretch-slim'], ['python', '3.7-slim'], ['python', '3.7-slim-bookworm']]) {
  try {
    const r = await fetch(`https://hub.docker.com/v2/repositories/library/${repo}/tags/${tag}`); const j = await r.json();
    const img = (j.images || []).find((i) => i.architecture === 'amd64' && i.os === 'linux');
    result.docker[`${repo}:${tag}`] = { status: r.status, compressed_bytes: img?.size ?? null, digest: img?.digest ?? j.digest ?? null, last_pushed: j.tag_last_pushed ?? null };
  } catch (e) { result.docker[`${repo}:${tag}`] = { err: String(e) }; }
}
console.log('docker', JSON.stringify(result.docker));
fs.writeFileSync(outFile, JSON.stringify(result, null, 1));
