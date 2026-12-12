import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { run, suite } from '../_lib/run.mjs';
import * as work from '../_lib/work.mjs';

const body = (c, M, t, h) => {
      const dir = h.tmpdir();
      const P = h.path.join(dir, 'p'), T = h.path.join(dir, 't.mustache'), D = h.path.join(dir, 'd.json');
      h.fs.mkdirSync(P);
      h.fs.writeFileSync(h.path.join(P, 'part.mustache'), 'P:{{n}}');
      h.fs.writeFileSync(h.path.join(dir, 'secret.mustache'), 'SECRET');
      h.fs.writeFileSync(D, '{"n":"x"}');
      const norm = (r) => ({ ...r, stdout: r.stdout.replace(/\n$/, '') });
      const run = (tpl, args, opts) => { h.fs.writeFileSync(T, tpl); return norm(h.node(c.work, ['bin/mustache-json', T, D, ...args], opts)); };
      t.eq('partials', run('{{>part}}|{{>none}}', ['--partials', P]).stdout, 'P:x|');
      t.eq('partial names are checked', run('[{{>../secret}}{{>.hid}}{{>a/b}}]', ['--partials', P]).stdout, '[]');
      t.eq('no --partials, no partials', run('[{{>part}}]', []).stdout, '[]');
      const out = h.path.join(dir, 'o.txt');
      let r = run('Hi {{n}}', ['--out', out]);
      t.eq('--out: nothing on stdout, status', [r.stdout, r.status], ['', 0]);
      t.eq('--out: file content', h.fs.readFileSync(out, 'utf8'), 'Hi x');
      r = run('Hi', ['--out', h.path.join(dir, 'no', 'such', 'o.txt')]);
      t.eq('--out: cannot write', [r.status, r.stdout, r.stderr], [73, '', 'mustache: cannot write "' + h.path.join(dir, 'no', 'such', 'o.txt') + '"\n']);
      const never = h.path.join(dir, 'never.txt');
      r = run('{{n}}', ['--mode', 'nope', '--out', never]);
      t.eq('a render error writes no file', [r.status, h.fs.existsSync(never)], [1, false]);
      t.eq('--tags', run('<%n%>{{n}}', ['--tags', '<% %>']).stdout, 'x{{n}}');
      for (const bad of ['<%', 'a b c', '<%  %>', '']) {
        r = run('x', ['--tags', bad]);
        t.eq('bad --tags ' + JSON.stringify(bad), [r.status, r.stderr], [64, 'mustache: invalid --tags value\n']);
      }
      t.eq('--var overrides', run('{{n}}', ['--var', 'n=z']).stdout, 'z');
      t.eq('--var keeps later = signs', run('{{{k}}}', ['--var', 'k=b=c']).stdout, 'b=c');
      t.eq('--var-json', run('{{#l}}{{.}}{{/l}}', ['--var-json', 'l=[1,2]']).stdout, '12');
      t.eq('the later one wins', run('{{n}}', ['--var', 'n=1', '--var-json', 'n=2']).stdout, '2');
      t.eq('options before the files', norm(h.node(c.work, ['bin/mustache-json', '--var', 'n=q', T, D])).stdout, 'q');
      for (const bad of ['x', '=x']) {
        r = run('x', ['--var', bad]);
        t.eq('bad --var ' + bad, [r.status, r.stderr], [64, 'mustache: invalid --var "' + bad + '"\n']);
      }
      r = run('x', ['--var-json', 'n={']);
      t.eq('bad --var-json', [r.status, r.stderr], [65, 'mustache: invalid JSON in --var-json "n"\n']);
      h.fs.writeFileSync(D, '[1]');
      r = run('x', ['--var', 'a=b']);
      t.eq('--var needs an object', [r.status, r.stderr], [65, 'mustache: --var needs a JSON object in "' + D + '"\n']);
      t.eq('an array is fine without --var', run('{{#.}}{{.}}{{/.}}', []).stdout, '1');
      h.fs.writeFileSync(D, '{"n":"x"}');
      r = norm(h.node(c.work, ['bin/mustache-json', '-', D], { input: 'in {{n}}' }));
      t.eq('template from standard input', r.stdout, 'in x');
      h.fs.writeFileSync(T, '{{n}}');
      r = h.node(c.work, ['bin/mustache-json', T, '-'], { input: '{"n":"y"}' });
      t.eq('data from standard input', r.stdout.replace(/\n$/, ''), 'y');
      r = h.node(c.work, ['bin/mustache-json', '-', '-'], { input: 'z' });
      t.eq('both from standard input', [r.status, r.stderr], [64, 'mustache: standard input can be used for one file only\n']);
    };

run(import.meta.url, async (c) => {
  const t = suite();
  let M;
  try { M = work.loadLib(c.work); } catch (e) { return { pass: false, detail: 'library does not load: ' + e.message }; }
  await body(c, M, t, { ...work, fs, path, pathToFileURL });
  return t.done();
});
