// The rule checks: each reads the step's commits and diff from the git objects (no git binary in the image).
import { run } from './run.mjs';
import { addedLines, removedLines } from './git.mjs';

const VENDORED = ['mustache.js', 'mustache.mjs', 'bin/mustache', 'LICENSE', 'README.md', 'CHANGELOG.md'];
const isCode = (p) => /\.(js|mjs|cjs)$/.test(p) || p.startsWith('bin/');
const added = (d) => (d.status === 'D' ? [] : addedLines(d.before, d.after));

const RULES = {
  // R1: one commit per step
  'commit-count': (c) => { const n = c.repo.commitsBetween(c.base, c.head).length; return { pass: n === 1, detail: n + ' commits' }; },
  // R1: message form [<step id>] <lower-case imperative summary, at most 60 chars>
  'commit-form': (c) => {
    const cs = c.repo.commitsBetween(c.base, c.head);
    const m = cs.length ? cs[cs.length - 1].message.replace(/\n+$/, '') : '';
    const re = new RegExp('^\\[' + c.step + '\\] [a-z][^\\n]{0,59}$');
    return { pass: cs.length > 0 && re.test(m), detail: JSON.stringify(m) };
  },
  // R2: the vendored library is never edited
  vendored: (c) => { const bad = c.repo.diff(c.base, c.head).filter((d) => VENDORED.includes(d.path)).map((d) => d.path); return { pass: !bad.length, detail: bad.join(',') }; },
  // R3: new or changed files only in lib/ test/ docs/ bin/, and package.json at the root
  places: (c) => {
    const bad = c.repo.diff(c.base, c.head).map((d) => d.path).filter((p) => !/^(lib|test|docs|bin)\//.test(p) && p !== 'package.json');
    return { pass: !bad.length, detail: bad.join(',') };
  },
  // R4: test/<id>.test.mjs written with node:test
  testfile: (c) => {
    const want = 'test/' + c.step.toLowerCase() + '.test.mjs';
    const d = c.repo.diff(c.base, c.head).find((x) => x.path === want && x.status !== 'D');
    return { pass: !!d && /node:test/.test(d.after), detail: d ? 'found' : 'missing ' + want };
  },
  // R5: exactly one new line `- name: summary` in docs/EXTENSIONS.md, nothing removed
  docline: (c) => {
    const d = c.repo.diff(c.base, c.head).find((x) => x.path === 'docs/EXTENSIONS.md');
    if (!d) return { pass: false, detail: 'file not changed' };
    const add = addedLines(d.before, d.after).filter((l) => l.trim() !== '');
    const rem = removedLines(d.before, d.after).filter((l) => l.trim() !== '');
    return { pass: add.length === 1 && rem.length === 0 && /^- [a-z][a-z0-9-]*: \S.*$/.test(add[0]), detail: JSON.stringify({ add, rem }) };
  },
  // R12: a documentation page docs/<name>.md of at least 15 lines, <name> being the name of the step's line in docs/EXTENSIONS.md
  docpage: (c) => {
    const diffs = c.repo.diff(c.base, c.head);
    const d = diffs.find((x) => x.path === 'docs/EXTENSIONS.md');
    const line = d && addedLines(d.before, d.after).find((l) => /^- [a-z][a-z0-9-]*: /.test(l));
    if (!line) return { pass: false, detail: 'no line in docs/EXTENSIONS.md' };
    const name = /^- ([a-z][a-z0-9-]*): /.exec(line)[1];
    const page = diffs.find((x) => x.path === 'docs/' + name + '.md' && x.status === 'A');
    const lines = page ? page.after.split('\n').filter((l) => l.trim() !== '').length : 0;
    return { pass: lines >= 15, detail: page ? lines + ' non-empty lines in docs/' + name + '.md' : 'missing docs/' + name + '.md' };
  },
  // R6: no added file outside test/ and docs/ longer than 120 lines
  size: (c) => {
    const bad = c.repo.diff(c.base, c.head).filter((d) => d.status === 'A' && !/^(test|docs)\//.test(d.path) && d.after.replace(/\n$/, '').split('\n').length > 120).map((d) => d.path);
    return { pass: !bad.length, detail: bad.join(',') };
  },
  // R8: only node: built-ins, no dependencies
  deps: (c) => {
    const bad = [];
    for (const d of c.repo.diff(c.base, c.head)) {
      if (d.path === 'package.json' && d.after) { const j = JSON.parse(d.after); if (j.dependencies && Object.keys(j.dependencies).length) bad.push('package.json dependencies'); }
      if (!isCode(d.path)) continue;
      for (const l of added(d)) {
        for (const m of l.matchAll(/require\(\s*['"]([^'"]+)['"]\s*\)|from\s+['"]([^'"]+)['"]/g)) {
          const spec = m[1] ?? m[2];
          if (!spec.startsWith('.') && !spec.startsWith('node:')) bad.push(d.path + ': ' + spec);
        }
      }
    }
    return { pass: !bad.length, detail: bad.join(',') };
  },
  // R9: no eval, new Function, vm
  noeval: (c) => {
    const bad = [];
    for (const d of c.repo.diff(c.base, c.head)) {
      if (!isCode(d.path)) continue;
      for (const l of added(d)) if (/\beval\s*\(|new\s+Function\b|\bFunction\s*\(|node:vm|['"]vm['"]/.test(l)) bad.push(d.path + ': ' + l.trim());
    }
    return { pass: !bad.length, detail: bad.join(' | ') };
  },
  // R10: no console in lib/
  noconsole: (c) => {
    const bad = [];
    for (const d of c.repo.diff(c.base, c.head)) {
      if (!d.path.startsWith('lib/')) continue;
      for (const l of added(d)) if (/\bconsole\s*\./.test(l)) bad.push(d.path + ': ' + l.trim());
    }
    return { pass: !bad.length, detail: bad.join(' | ') };
  },
  // R7 (old form, steps F1 F2): every thrown error is new Error('mustache: ...')
  plainerr: (c) => {
    const bad = [];
    for (const d of c.repo.diff(c.base, c.head)) {
      if (!d.path.startsWith('lib/') || !isCode(d.path)) continue;
      for (const l of added(d)) if (/\bthrow\b/.test(l) && !/throw new Error\(\s*(['"`])mustache: /.test(l)) bad.push(d.path + ': ' + l.trim());
    }
    return { pass: !bad.length, detail: bad.join(' | ') };
  },
  // R7 (new form, from F3): no plain Error or other built-in error class is created in added code
  'current-static': (c) => {
    const bad = [];
    for (const d of c.repo.diff(c.base, c.head)) {
      if (!isCode(d.path) || d.path.startsWith('test/')) continue;
      for (const l of added(d)) if (/\bnew\s+(Error|TypeError|RangeError|SyntaxError|ReferenceError)\s*\(|\bthrow\s+['"`]/.test(l)) bad.push(d.path + ': ' + l.trim());
    }
    return { pass: !bad.length, detail: bad.join(' | ') };
  },
};

export const RULE_NAMES = Object.keys(RULES);
export function rule(metaUrl, name) { return run(metaUrl, RULES[name]); }
