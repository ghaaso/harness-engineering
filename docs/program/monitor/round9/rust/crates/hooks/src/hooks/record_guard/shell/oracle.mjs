// The oracle of the record guard's shell reading (unit l3-record-guard-shell; FAILURE-MODES.md FM-01: expected values
// come from the JavaScript, never from the Rust). It takes lines 356 to 800 of .claude/hooks/record-guard.mjs as they
// are (word, hitPath, lex, expand, base, operands, optionsOf, psParams, judgeShell, command, inPlace, dest, findCmd,
// shortHas, isPath), gives them a fake world (the same one tests.rs builds in Rust: files, folders, environment, and
// hit, gitCmd, psCommand, checkCode that record what they are given), runs every case below and writes oracle.json
// next to this file. Run: node oracle.mjs (it finds the hook by walking up to the checkout's .claude/hooks).
import { readFileSync, writeFileSync, existsSync, mkdtempSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { tmpdir } from 'node:os';

const here = dirname(fileURLToPath(import.meta.url));
let top = here;
while (!existsSync(join(top, '.claude', 'hooks', 'record-guard.mjs'))) {
  const up = dirname(top);
  if (up === top) throw new Error('record-guard.mjs not found above ' + here);
  top = up;
}
const lines = readFileSync(join(top, '.claude', 'hooks', 'record-guard.mjs'), 'utf8').split('\n');
if (!lines[355].startsWith('const word = ') || !lines[799].startsWith('}') || !lines[800].startsWith('function gitCmd')) {
  throw new Error('record-guard.mjs lines 356 to 800 are not the shell family any more');
}
// The hook's own code; process.env and homedir() are read from the fake world's ENV and HOMEDIR.
const family = lines.slice(355, 800).join('\n').replace(/process\.env/g, 'ENV').replace(/homedir\(\)/g, 'HOMEDIR');

const world = `
import { basename, dirname, join } from 'node:path';
export const events = [];
const ENV = { HOME: 'C:\\\\Users\\\\u', FOO: 'envfoo', DIRV: 'C:\\\\repo\\\\d' };
const HOMEDIR = 'C:\\\\Users\\\\home';
const FILES = {
  'C:\\\\repo\\\\s.sh': 'rm C:\\\\repo\\\\DENY-in-script\\ntouch C:\\\\repo\\\\t2',
  'C:\\\\repo\\\\ok.sh': 'rm C:\\\\repo\\\\from-script',
  'C:\\\\repo\\\\c.js': 'script code',
  'C:\\\\repo\\\\tools\\\\journal.mjs': 'the journal tool',
  'C:\\\\repo\\\\p.ps1': 'Remove-Item C:\\\\repo\\\\ps-target',
  'C:\\\\repo\\\\f1.txt': '', 'C:\\\\repo\\\\f2.log': '', 'C:\\\\repo\\\\src\\\\a.txt': '',
};
const DIRS = new Set(['C:\\\\repo', 'C:\\\\repo\\\\d', 'C:\\\\repo\\\\src', 'C:\\\\repo\\\\d\\\\']);
const LISTING = {
  'C:\\\\repo\\\\.': ['a.txt', 'B.TXT', 'c.log', 'd', 'x.y.txt', 'aa', 'a{2}', '[x]', 'ab.txt'],
  'C:\\\\repo\\\\src\\\\': ['a.txt', 'b.md', 'Ä.txt', 'ä.txt', '\u{1F600}.txt'],
};
class Refusal { constructor(path, why) { this.path = path; this.why = why; } }
let namesJournal = false;
export function setNames(x) { namesJournal = x; }
const quiet = (fn) => { const n = namesJournal; namesJournal = false; try { return fn(); } finally { namesJournal = n; } };
const dynRefusal = (what) => new Refusal(String(what).slice(0, 120), \`record guard (library/README.md rule 1, r57-0056): this command names the journal and writes to \${String(what).replace(/\\u0001([^\\u0001]*)\\u0001/g, '$$$1').slice(0, 120)}, \` +
  'a path the guard cannot read, so whether it writes under library/journal/ cannot be told. Records are added only through node tools/journal.mjs; ' +
  'write anything else to a literal path.');
function canonical(p, cwd) {
  const s = String(p == null ? '' : p);
  if (!s || s.includes('\\0')) return null;
  if (s.includes('DEVICE')) throw new Refusal(s, 'device ' + s);
  const t = s.replace(/\\//g, '\\\\');
  return /^[a-zA-Z]:/.test(t) || t.startsWith('\\\\') ? t : cwd + '\\\\' + t;
}
function locate(abs) {
  const m = /^C:\\\\repo\\\\(.*)$/i.exec(abs);
  return m ? { top: 'C:\\\\repo', rel: m[1].replace(/\\\\/g, '/'), kind: 'main' } : null;
}
function readScript(abs) { return abs && FILES[abs] ? FILES[abs] : null; }
function statSync(p) {
  if (DIRS.has(p)) return { isDirectory: () => true };
  if (p in FILES) return { isDirectory: () => false };
  throw new Error('ENOENT ' + p);
}
function readdirSync(p) { if (LISTING[p]) return LISTING[p].slice(); throw new Error('ENOENT ' + p); }
function hit(w, mode, cwd, verb) {
  events.push(['hit', w.v, !!w.dyn, !!w.glob, !!w.q, mode, cwd, verb, namesJournal]);
  if (w.v.includes('DENY')) throw new Refusal(w.v, 'deny ' + verb);
}
function gitCmd(args, cwd) {
  events.push(['git', args.map((a) => a.v).join('|'), cwd]);
  if (args.some((a) => a.v.includes('DENY'))) throw new Refusal('git', 'deny git');
}
function checkCode(code, cwd, lang) {
  events.push(['code', code, cwd, namesJournal]);
  if (code.includes('DENY')) throw new Refusal('code', 'deny code');
}
// psCommand: the delete branch as the hook has it (lines 891 to 898), the rest recorded
function psCommand(name, args, ctx, cwd, prev) {
  const verb = name;
  if (PS_DELETE.has(name)) {
    const p = psParams(args, PATHS, ['filter', 'include', 'exclude', 'credential', 'stream']);
    if (p.has('whatif')) return cwd;
    let ts = [...p.pick(PATHS), ...p.pos];
    if (!ts.length) ts = prev.flatMap((c) => c.words.slice(1).map((y) => expand(y, ctx.vars, cwd))).filter((x) => !x.v.startsWith('-'));
    for (const t of ts) hit(t, 'delete', cwd, verb);
    return cwd;
  }
  events.push(['ps', name, args.map((a) => a.v).join('|'), cwd]);
  if (args.some((a) => a.v.includes('DENY'))) throw new Refusal('ps', 'deny ps');
  return cwd;
}
${family}
export { lex, judgeShell, shortHas, Refusal };
`;
const tmp = mkdtempSync(join(tmpdir(), 'rg-shell-oracle-'));
const file = join(tmp, 'world.mjs');
writeFileSync(file, world);
const M = await import(pathToFileURL(file).href);

const W = (x) => ({ v: x.v, dyn: !!x.dyn, glob: !!x.glob, q: !!x.q });
const lexCases = [
  ['sh', 'echo hi > out.txt'], ['sh', 'a >> b 2>&1'], ['sh', 'a 2> err &> both &>> both2'], ['sh', 'x >| y; z >&2; w >&f'],
  ['sh', "cat <<EOF > o\nline1\n  $X\nEOF\nnext"], ['sh', "cat <<-'E' && b\n\t\tx\n\tE\nrest"], ['sh', 'cat <<EOF\r\nwin\r\nEOF\r\n'],
  ['sh', 'a "b $HOME c" \'d $e\' f\\ g'], ['sh', 'echo $(rm x) `rm y` $((1+2)) ${HOME} ${a-b} $1 $@ $'],
  ['sh', 'diff <(sort a) >(tee b)'], ['sh', 'a || b && c | d |& e ; f & g'], ['sh', '{ a; } ( b ) {x}'],
  ['sh', '# comment\nls *.txt ? [ab] {a,b} ~ ~/x a~'], ['sh', 'echo "a\\"b\\\\c\\$d\\`e\\x" "unterminated'],
  ['sh', "echo 'unterminated"], ['sh', 'a \\\nb'], ['sh', 'x=1 y=$(z) cmd'], ['sh', '2>/dev/null rm f'], ['sh', '* > a'],
  ['sh', 'cat <<< "here" < in <& 3'], ['sh', 'echo $(echo "(" ) )'], ['sh', 'echo $(a \'(\' "\\")" b)'], ['sh', 'echo `a \\` b`'],
  ['sh', 'echo "$(pwd)" $(Get-Location ) $( gl )'], ['sh', ''], ['sh', '   ;;  '], ['sh', 'a "" b'], ['sh', 'é ü\u{1F600} "\u{1F600}"'],
  ['ps', 'Remove-Item -Path $env:USERPROFILE\\x; $a = "b"'], ['ps', "Set-Content 'it''s' \"q\"\"q\" `$x a`\nb"],
  ['ps', '& { rm x }, @(1,2) @{a=1}'], ['ps', 'echo ${env:HOME} $global:G $script:1 $_ $? $$ $'], ['ps', "a `\r\nb `\nc"],
  ['ps', 'gci | ri; a | b'], ['ps', 'a # c\nb'], ['ps', 'a > b 2>> c *> d'], ['ps', "echo $env:"],
  ['cmd', 'del %TEMP%\\x & echo %a b% ^& c'], ['cmd', 'copy "a b" c > d'], ['cmd', 'echo # not a comment'], ['cmd', "echo 'q' $x"],
  ['sh', 'a ${unclosed'], ['sh', 'a $(unclosed'], ['sh', 'echo `unclosed'], ['sh', 'a \\'],
];
const lexOut = lexCases.map(([mode, src]) => ({
  mode, src,
  cmds: M.lex(src, mode).map((c) => ({ words: c.words.map(W), redirs: c.redirs.map((r) => ({ op: r.op, target: W(r.target) })), body: c.body, subs: c.subs, sep: c.sep })),
}));

const judgeCases = [
  // redirections and the plain commands of sh
  ['sh', 'echo hi > C:/repo/a.txt'], ['sh', 'echo hi >> b.txt'], ['sh', 'echo > DENY.txt; rm second'], ['sh', 'rm -rf a b -- -c'],
  ['sh', 'shred -n 3 -u f'], ['sh', 'unlink x; rmdir y; srm z'], ['sh', 'truncate -s 0 f g'], ['sh', 'tee -a log1 log2'], ['sh', 'tee --append l'],
  ['sh', 'tee out'], ['sh', 'cp a b'], ['sh', 'cp a b C:/repo/d'], ['sh', 'cp -t C:/repo/d a b'], ['sh', 'cp --target-directory=d a'],
  ['sh', 'mv a b'], ['sh', 'mv a d/'], ['sh', 'mv x y C:/repo/d'], ['sh', 'ln -s a b'], ['sh', 'install -m 644 a b'], ['sh', 'rsync -e ssh a b'],
  ['sh', 'cp *.txt C:/repo/d'], ['sh', 'cp src/*.txt d'], ['sh', 'cp ?.txt d'], ['sh', 'cp [ab]*.txt d'], ['sh', 'cp a{2} d'], ['sh', 'cp *{2} d'],
  ['sh', 'cp a[ d'], ['sh', 'cp [b-a] d'], ['sh', 'cp src/*/x d'], ['sh', 'cp src/ä.txt src/*.TXT d'], ['sh', 'cp {a,b}.txt d'], ['sh', 'cp src/??.txt d'],
  ['sh', 'cp src/?????.txt d'], ['sh', 'cp a $V d'], ['sh', 'cp a $V'], ['sh', 'rename a b c'], ['sh', 'touch -d now t1 t2'], ['sh', 'touch library/journal/x'],
  ['sh', 'sed -i s/a/b/ f1 f2'], ['sh', 'sed -e s/a/b/ -i f'], ['sh', 'sed --in-place=.bak -f s.sed f'], ['sh', 'sed s/a/b/ f'], ['sh', 'sed --expression=x -i f'],
  ['sh', 'dd if=a of=b bs=1'], ['sh', 'find . -name x -delete'], ['sh', 'find -L a b -exec rm {} ;'], ['sh', 'find a -exec sed -i s/x/y/ {} +'],
  ['sh', 'find a -exec ls {} ;'], ['sh', 'find -exec perl -pi -e x {}'], ['sh', 'find ( -name x ) -delete'], ['sh', 'find x -ok mv {} y ;'],
  ['sh', 'git rm -f x'], ['sh', 'git -C sub checkout -- f'],
  // variables, cd and wrappers
  ['sh', 'X=C:/repo/v; rm $X'], ['sh', 'X=$(date) rm $X'], ['sh', 'rm $UNKNOWN'], ['sh', 'rm $FOO/x ${HOME}/y $PWD/z'], ['sh', 'export A=1 B; rm $A$B'],
  ['sh', 'declare -x C=2; rm $C'], ['sh', 'cd sub && rm x'], ['sh', 'cd /c/repo; rm y'], ['sh', 'cd; rm z'], ['sh', 'cd -; rm z'], ['sh', 'cd $NOPE; rm q'],
  ['sh', 'pushd d && rm w'], ['sh', 'sudo -u x rm a'], ['sh', 'env -i A=1 rm b'], ['sh', 'timeout -s 9 10 rm c'], ['sh', 'nohup nice -n 5 rm d'],
  ['sh', 'if true; then rm e; fi'], ['sh', 'while x; do rm f; done'], ['sh', '! rm g'], ['sh', 'time command builtin exec rm h'], ['sh', 'ls ~ ; rm ~/x'],
  ['sh', 'rm $(echo x > inner.txt)'], ['sh', 'echo `rm C:/repo/DENY-sub`'], ['sh', 'a $(b $(c $(d $(e $(rm deep)))))'], ['sh', 'diff <(rm p) b'],
  ['sh', 'rm /dev/null nul'], ['sh', 'cd "" ; rm r'], ['sh', 'cd C:/DEVICE; rm r'], ['sh', 'rm C:/DEVICE/x'],
  // nested shells and code
  ['sh', 'bash -c "rm inner"'], ['sh', 'sh -xc \'echo > o\''], ['sh', 'bash <<EOF\nrm from-heredoc\nEOF'], ['sh', 'cat <<EOF | bash\nrm piped\nEOF'],
  ['sh', 'bash s.sh'], ['sh', 'bash ok.sh'], ['sh', 'bash $S'], ['sh', 'bash -c'], ['sh', 'eval rm "a b"'], ['sh', 'cmd /c del x & rd /s /q y'],
  ['sh', 'cmd //C "copy a C:\\repo\\d"'], ['sh', 'cmd /c "move a b c"'], ['sh', 'cmd /c ren C:\\repo\\a b.txt'], ['sh', 'cmd /c ren "" b'],
  ['sh', 'cmd /c xcopy /E a b'], ['sh', 'cmd /k erase %FOO%'], ['sh', 'powershell -NoProfile -Command Remove-Item x'],
  ['sh', 'pwsh -ExecutionPolicy Bypass -File p.ps1'], ['sh', 'powershell -c "rm y; Set-Content z q"'], ['sh', 'powershell Get-Item a'],
  ['sh', 'powershell -enc ' + Buffer.from('Remove-Item enc-target', 'utf16le').toString('base64')],
  ['sh', 'powershell -e ' + Buffer.from('Remove-Item DENY-enc', 'utf16le').toString('base64')], ['sh', 'powershell -ec !!'],
  ['sh', 'node -e "fs.rmSync(1)"'], ['sh', 'node --eval=code1 -p code2'], ['sh', 'python3 -c "import os"'], ['sh', 'node c.js'], ['sh', 'node tools/journal.mjs --append'],
  ['sh', 'node -r x c.js'], ['sh', 'node $S'], ['sh', 'echo journal; node $S'], ['sh', 'perl -i -pe s/a/b/ f'], ['sh', 'perl -pi.bak -e x f g'],
  ['sh', 'node research-tree/tools/lane.mjs --dir x -- rm lane-target'], ['sh', 'node lane.mjs'], ['sh', 'node <<EOF\nconsole.log(1)\nEOF'],
  ['sh', 'echo code | node'], ['sh', 'node -'], ['sh', 'ruby x.rb'], ['sh', 'node c.js DENY'], ['sh', 'python -m x.py'], ['sh', 'node -e DENY-code'],
  ['sh', 'ls | xargs rm'], ['sh', 'echo a b -c | xargs -n 1 rm -f'], ['sh', 'echo f | xargs sed -i x'], ['sh', 'echo f | xargs git rm'],
  ['sh', 'echo f | xargs -I {} perl -i -e x {}'], ['sh', 'echo f | xargs'], ['sh', 'echo f | xargs tee'], ['sh', 'echo f | xargs echo'],
  ['sh', 'echo journal $Q > $Q'],
  // PowerShell
  ['ps', 'Remove-Item -Path a -Recurse'], ['ps', 'ri b, c -Force'], ['ps', 'Get-ChildItem x | Remove-Item'], ['ps', 'gci y -Filter *.t | rm -Force'],
  ['ps', 'Remove-Item a -WhatIf'], ['ps', 'Set-Content a b'], ['ps', 'git checkout -- f'], ['ps', '$p = "C:\\repo\\v"; Remove-Item $p'],
  ['ps', '$q = $(x); rm $q'], ['ps', '$r="s"; rm $r'], ['ps', 'Set-Location sub; rm x'], ['ps', 'cd -Path C:\\repo\\d; rm y'], ['ps', 'sl; rm z'],
  ['ps', 'Remove-Item $env:FOO\\x'], ['ps', 'rm $null'], ['ps', 'powershell -Command "ri inner"'], ['ps', 'cmd /c del q'], ['ps', 'echo $(rm sub)'],
  ['ps', 'a > out.txt'], ['ps', 'rm -Path:p1 -LiteralPath lp1'], ['ps', 'rm -Pa p2'], ['ps', 'cd -l sub2; rm x'],
  // cmd and edges
  ['sh', 'cmd /c "cd sub & del x"'], ['sh', 'cmd /c ren C:/repo/d/a ..\..\b'], ['sh', 'rm $constructor $toString $__proto__'],
  ['sh', 'powershell -enc ' + Buffer.from('ri junk-target', 'utf16le').toString('base64').replace(/^(...)/, '$1!*') + '=QUJD'],
  ['sh', 'echo A=B > x$'], ['sh', 'cp a ~ ; cd ; cp b .'], ['sh', 'cp a[]b src/'], ['sh', 'cp a[--z].txt d'], ['sh', 'cp [.]* d'],
  ['sh', 'touch $J'], ['sh', 'echo journal; touch $J'], ['sh', 'echo journal > x; bash $(f)'], ['ps', 'ri -WhatIf; gci a | ri -WhatIf'],
];
const shortOut = [['-f', 'f', 'x'], ['-qf', 'f', 'x'], ['-xf', 'f', 'x'], ['-f1', '1', ''], ['--f', 'f', ''], ['-', 'f', ''], ['-a-f', 'f', ''], ['f', 'f', '']].map(([o, ch, valued]) => ({ o, ch, valued, has: M.shortHas(o, ch, valued) }));
const judgeOut = judgeCases.map(([mode, src]) => {
  M.events.length = 0;
  const names = /journal/i.test(src);
  M.setNames(names);
  let refusal = null, fault = false;
  try { M.judgeShell(src, mode, 'C:\\repo', 0); } catch (e) {
    if (e instanceof M.Refusal) refusal = { what: e.path, why: e.why };
    else fault = true;
  }
  return { mode, src, namesJournal: names, events: M.events.map((x) => x.map(String)), refusal, fault };
});
writeFileSync(join(here, 'oracle.json'), JSON.stringify({ lex: lexOut, judge: judgeOut, short: shortOut }, null, 1) + '\n');
console.log(`oracle.json: ${lexOut.length} lexer cases, ${judgeOut.length} judging cases, ${judgeOut.filter((x) => x.refusal).length} refused, ${judgeOut.filter((x) => x.fault).length} faults`);
