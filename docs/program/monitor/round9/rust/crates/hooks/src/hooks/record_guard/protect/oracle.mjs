// The oracle of the record guard's paths (unit l3-record-guard-paths). Builds the fixture of fixture.json in the
// temporary folder, runs the JavaScript record guard's own functions (canonical, locate, hit, checkFileTool: its
// lines up to the shell lexer, with only the reading of standard input replaced) on every case below against that
// fixture, and writes tests/cases.rs: one Rust test a case, whose expected value is what the JavaScript gave.
// Run from anywhere: node oracle.mjs <path of .claude/hooks/record-guard.mjs>
// Paths in cases and results are written with placeholders ({B} the fixture's folder, {BF} with forward slashes,
// {b} and {bf} with a lower-case drive letter, {BB} in Git Bash's form, {BND} and {BNDF} without the drive).
import { readFileSync, writeFileSync, mkdirSync, rmSync, appendFileSync, realpathSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const guard = process.argv[2];
if (!guard) throw new Error('usage: node oracle.mjs <record-guard.mjs>');
// the same length as the tests' rgp-<pid in 10 digits>, so that texts cut to a length cut alike
const base = join(realpathSync.native(tmpdir()), 'rgp-9999999999');
const GITC = ['-c', 'user.name=fixture', '-c', 'user.email=fixture@example.invalid', '-c', 'commit.gpgsign=false',
  '-c', 'core.autocrlf=false', '-c', 'init.defaultBranch=main'];

rmSync(base, { recursive: true, force: true });
mkdirSync(base, { recursive: true });
for (const [k, a, ...rest] of JSON.parse(readFileSync(join(here, 'fixture.json'), 'utf8'))) {
  const p = join(base, a);
  if (k === 'file') { mkdirSync(dirname(p), { recursive: true }); writeFileSync(p, rest[0]); }
  else if (k === 'append') appendFileSync(p, rest[0]);
  else if (k === 'git') execFileSync('git', [...GITC, '-C', p, ...rest], { stdio: 'ignore' });
  else throw new Error(`unknown step ${k}`);
}

const B = base, BF = B.replace(/\\/g, '/');
const lowDrive = (s) => s[0].toLowerCase() + s.slice(1);
const forms = { '{B}': B, '{BF}': BF, '{b}': lowDrive(B), '{bf}': lowDrive(BF), '{BB}': '/' + B[0].toLowerCase() + BF.slice(2),
  '{BND}': B.slice(3), '{BNDF}': BF.slice(3) };
const fill = (v) => typeof v === 'string' ? Object.entries(forms).reduce((s, [k, x]) => s.split(k).join(x), v)
  : Array.isArray(v) ? v.map(fill) : v && typeof v === 'object' ? Object.fromEntries(Object.entries(v).map(([k, x]) => [k, fill(x)])) : v;
const unfill = (v) => typeof v === 'string' ? ['{B}', '{BF}', '{b}', '{bf}', '{BND}', '{BNDF}'].reduce((s, k) => s.split(forms[k]).join(k), v)
  : Array.isArray(v) ? v.map(unfill) : v && typeof v === 'object' ? Object.fromEntries(Object.entries(v).map(([k, x]) => [k, unfill(x)])) : v;

const M = '{B}\\main';
const file = (name, p, more = {}) => ({ name, op: 'file', ti: { file_path: p }, ...more });
const hit = (name, v, mode, more = {}) => ({ name, op: 'hit', v, mode, verb: 'remove', ...more });
const cases = [
  file('file_refuses_a_file_under_recovered', `${M}\\recovered\\a.txt`),
  file('file_allows_a_new_file_under_recovered', `${M}\\recovered\\new.txt`),
  file('file_refuses_a_file_the_source_manifest_lists_in_other_case', `${M}\\src\\listed.md`),
  file('file_refuses_a_file_the_clinic_manifest_lists', '{BF}/main/case/c.md'),
  file('file_refuses_committed_evidence', `${M}\\docs\\program\\evidence\\e.md`),
  file('file_allows_uncommitted_evidence', `${M}\\docs\\program\\evidence\\new.md`),
  file('file_refuses_a_new_journal_file', `${M}\\library\\journal\\2026-11-30\\new.jsonl`),
  file('edit_refuses_the_journal_folder_itself', `${M}\\library\\journal`, { tool: 'Edit' }),
  file('file_allows_an_ordinary_file', `${M}\\notes\\a.md`),
  file('file_refuses_recovered_written_in_upper_case', `${M}\\RECOVERED\\A.TXT`),
  file('file_refuses_recovered_in_git_bash_form', '{BB}/main/recovered/a.txt'),
  file('file_refuses_recovered_in_cygdrive_form', '/cygdrive/c/{BNDF}/main/recovered/a.txt'),
  file('file_refuses_recovered_behind_a_verbatim_prefix', `\\\\?\\${M}\\recovered\\a.txt`),
  file('file_refuses_recovered_behind_a_forward_verbatim_prefix', '//?/{BF}/main/recovered/a.txt'),
  file('file_refuses_recovered_behind_an_nt_prefix', `\\??\\${M}\\recovered\\a.txt`),
  file('file_refuses_recovered_with_trailing_dots_and_spaces', `${M}\\recovered\\a.txt. .`),
  file('file_refuses_recovered_through_a_stream', `${M}\\recovered\\a.txt:zone`),
  file('file_refuses_recovered_through_an_admin_share', '\\\\localhost\\c$\\{BND}\\main\\recovered\\a.txt'),
  file('file_refuses_recovered_through_a_verbatim_unc_admin_share', '\\\\?\\UNC\\localhost\\c$\\{BND}\\main\\recovered\\a.txt'),
  file('file_refuses_another_share_of_this_pc', '\\\\localhost\\share\\x.txt'),
  file('file_refuses_a_share_named_by_a_loopback_address', '//127.0.0.1/share/x.txt'),
  file('file_refuses_a_share_named_by_localhost_with_trailing_dots', '\\\\LOCALHOST..\\share\\x.txt'),
  file('file_allows_the_null_device', '\\\\.\\nul'),
  file('file_allows_a_pipe', '\\\\.\\pipe\\foo'),
  file('file_refuses_an_unresolved_device_path', '\\\\?\\GLOBALROOT\\Device\\NoSuchDevice\\x.txt'),
  file('file_refuses_a_relative_path_from_another_folder', '..\\recovered\\a.txt', { cwd: `${M}\\docs` }),
  file('file_refuses_recovered_in_a_worktree', '{B}\\wt\\recovered\\a.txt'),
  file('file_refuses_committed_evidence_in_a_worktree', '{B}\\wt\\docs\\program\\evidence\\e.md'),
  file('file_refuses_recovered_in_a_folder_under_claude_worktrees', `${M}\\.claude\\worktrees\\foo\\recovered\\a.txt`),
  file('file_fails_closed_when_git_places_a_folder_in_another_checkout', `${M}\\.claude\\worktrees\\foo\\docs\\program\\evidence\\e.md`),
  file('file_refuses_the_journal_seal', `${M}\\.git\\journal-seal.json`),
  file('file_refuses_a_worktree_journal_seal', `${M}\\.git\\worktrees\\wt\\journal-tool.log`),
  { name: 'notebook_edit_refuses_a_journal_file', op: 'file', tool: 'NotebookEdit', ti: { notebook_path: `${M}\\library\\journal\\2026-11-30\\x.jsonl` } },
  file('file_allows_an_empty_path', ''),
  { name: 'file_allows_no_path', op: 'file', ti: {} },
  file('file_allows_a_path_holding_nul', 'a\u0000b'),
  file('file_allows_a_file_outside_every_checkout', '{B}\\outside.txt'),
  file('file_allows_the_evidence_folder_itself', `${M}\\docs\\program\\evidence`),
  file('file_allows_the_checkout_top', M),
  { name: 'file_takes_notebook_path_when_file_path_is_empty', op: 'file', ti: { file_path: '', notebook_path: `${M}\\recovered\\a.txt` } },
  { name: 'file_reads_a_number_as_a_path', op: 'file', ti: { file_path: 5 } },
  file('file_fails_closed_when_a_manifest_holds_no_list', '{B}\\bad\\notes\\a.md', { repo: 'bad', cwd: '{B}\\bad' }),
  file('file_fails_closed_when_the_manifests_are_missing', '{B}\\gone\\notes\\a.md', { repo: 'gone', cwd: '{B}\\gone' }),
  file('file_allows_a_new_file_when_the_manifests_are_missing', '{B}\\gone\\notes\\b.md', { repo: 'gone', cwd: '{B}\\gone' }),

  hit('hit_refuses_removing_the_recovered_folder', 'recovered', 'delete'),
  hit('hit_refuses_removing_the_checkout_top', M, 'delete'),
  hit('hit_allows_removing_a_whole_worktree', '{B}\\wt', 'delete'),
  hit('hit_refuses_overwriting_a_whole_worktree', '{B}\\wt', 'overwrite', { verb: 'write' }),
  hit('hit_allows_appending_to_a_folder', 'library', 'append', { verb: 'append to' }),
  hit('hit_refuses_removing_the_library_folder_for_its_journal', 'library', 'delete'),
  hit('hit_refuses_removing_docs_for_committed_evidence', 'docs', 'delete'),
  hit('hit_allows_removing_uncommitted_evidence', 'docs/program/evidence/new.md', 'delete'),
  hit('hit_refuses_overwriting_a_listed_file', 'src/Listed.md', 'overwrite', { verb: 'write' }),
  hit('hit_refuses_removing_a_folder_the_manifest_lists_files_in', 'src', 'delete'),
  hit('hit_refuses_files_a_glob_names_in_recovered', 'recovered/*.txt', 'delete', { glob: true }),
  hit('hit_refuses_a_glob_at_the_top', '*', 'delete', { glob: true }),
  hit('hit_allows_a_glob_in_an_ordinary_folder', 'notes/*.md', 'delete', { glob: true }),
  hit('hit_refuses_a_computed_path_when_the_command_names_the_journal', '\u0001HOME\u0001/x', 'overwrite', { dyn: true, namesJournal: true, verb: 'write' }),
  hit('hit_allows_a_computed_path_when_the_journal_is_not_named', '\u0001HOME\u0001/x', 'overwrite', { dyn: true }),
  hit('hit_allows_restoring_a_computed_path', '\u0001HOME\u0001/x', 'restore', { dyn: true, namesJournal: true }),
  hit('hit_refuses_a_computed_path_without_text', '', 'delete', { dyn: true, namesJournal: true }),
  hit('hit_allows_an_empty_word', '', 'delete'),
  hit('hit_allows_dev_null', '/dev/null', 'overwrite'),
  hit('hit_allows_nul_in_upper_case', 'NUL', 'overwrite'),
  hit('hit_refuses_appending_to_a_journal_file', 'library/journal/2026-11-30/x.jsonl', 'append', { verb: 'append to' }),
  hit('hit_refuses_touching_a_new_journal_file', 'library/journal/2026-11-30/z.jsonl', 'touch', { verb: 'touch' }),
  hit('hit_allows_touching_an_archived_file', 'recovered/a.txt', 'touch', { verb: 'touch' }),
  hit('hit_refuses_restoring_a_journal_file_with_new_lines', 'library/journal/2026-11-30/x.jsonl', 'restore', { verb: 'restore (git checkout --)' }),
  hit('hit_refuses_restoring_the_checkout_while_the_journal_has_new_lines', M, 'restore', { verb: 'reset (git reset --hard)' }),
  hit('hit_allows_restoring_an_archived_file', 'recovered/a.txt', 'restore', { verb: 'restore' }),
  hit('hit_allows_restoring_a_worktree_whose_new_journal_files_are_untracked', '{B}\\wt', 'restore', { verb: 'put away (git stash)' }),
  hit('hit_refuses_restoring_a_worktree_with_untracked_journal_files_counted', '{B}\\wt', 'restore', { verb: 'put away (git stash)', untracked: true }),
  hit('hit_refuses_writing_the_seal', `${M}\\.git\\journal-tool.log`, 'overwrite', { verb: 'write' }),
  hit('hit_allows_restoring_the_seal', `${M}\\.git\\journal-tool.log`, 'restore'),
  hit('hit_allows_a_new_file', 'notes/new.md', 'overwrite', { verb: 'write' }),
  hit('hit_refuses_overwriting_committed_evidence_in_a_worktree', '{B}\\wt\\docs\\program\\evidence\\e.md', 'overwrite', { verb: 'write' }),
  hit('hit_allows_a_file_outside_every_checkout', '{B}\\outside.txt', 'delete'),
  hit('hit_fails_closed_when_a_manifest_holds_no_list', 'notes/a.md', 'delete', { repo: 'bad', cwd: '{B}\\bad' }),

  { name: 'canonical_brings_git_bash_form_to_the_drive', op: 'canonical', p: '{BB}/main/notes/a.md' },
  { name: 'canonical_keeps_the_missing_tail_as_written', op: 'canonical', p: `${M}\\notes\\No-Such\\File.MD` },
  { name: 'canonical_takes_the_real_case_of_existing_parts', op: 'canonical', p: '{B}\\MAIN\\NOTES\\A.md' },
  { name: 'canonical_removes_dot_dot', op: 'canonical', p: `${M}\\notes\\..\\recovered\\a.txt` },
  { name: 'canonical_keeps_a_name_of_dots', op: 'canonical', p: `${M}\\...` },
  { name: 'canonical_drops_trailing_dots_of_a_missing_name', op: 'canonical', p: `${M}\\new..  ` },
  { name: 'canonical_gives_null_for_an_empty_path', op: 'canonical', p: '' },
  { name: 'canonical_reads_a_relative_path_from_cwd', op: 'canonical', p: 'notes/a.md' },
  { name: 'canonical_reads_wsl_form', op: 'canonical', p: '/mnt/c/{BNDF}/main/notes/a.md' },
  { name: 'canonical_maps_an_admin_share_of_another_host', op: 'canonical', p: '\\\\elsewhere\\C$\\{BND}\\main\\notes\\a.md' },

  { name: 'locate_finds_the_main_checkout', op: 'locate', p: `${M}\\notes\\a.md` },
  { name: 'locate_finds_a_worktree', op: 'locate', p: '{B}\\wt\\notes\\a.md' },
  { name: 'locate_reads_a_folder_under_claude_worktrees_as_a_worktree', op: 'locate', p: `${M}\\.claude\\worktrees\\foo\\x\\y.md` },
  { name: 'locate_gives_null_outside_every_checkout', op: 'locate', p: '{B}\\outside.txt' },
  { name: 'locate_gives_an_empty_path_for_the_top', op: 'locate', p: M },
  { name: 'locate_gives_null_for_another_repository', op: 'locate', p: '{B}\\bad\\notes\\a.md' },
];
for (const c of cases) { c.repo = c.repo || 'main'; c.cwd = c.cwd || M; c.tool = c.tool || 'Write'; }

// the record guard's functions, standard input replaced by a fixed PreToolUse event
let src = readFileSync(guard, 'utf8').replace(/\r\n/g, '\n');
src = src.slice(0, src.indexOf('\n// Lexer:'));
const swaps = [[/let j;\ntry \{ j = JSON\.parse\(readFileSync\(0, 'utf8'\)\); \}[^\n]*\n/, "let j = { hook_event_name: 'PreToolUse' };\n"],
  ['const tool = ', 'let tool = '], ['const ti = ', 'let ti = '], ['const cwd0 = ', 'let cwd0 = ']];
for (const [a, b] of swaps) { const t = src.replace(a, b); if (t === src) throw new Error(`not found in the guard: ${a}`); src = t; }
src += `
const __cases = JSON.parse(readFileSync(process.argv[2], 'utf8'));
const __out = [];
for (const c of __cases) {
  tool = c.tool; ti = c.ti || {}; cwd0 = c.cwd; namesJournal = !!c.namesJournal;
  try {
    let r = null;
    if (c.op === 'file') checkFileTool();
    else if (c.op === 'hit') hit({ v: c.v, dyn: !!c.dyn, glob: !!c.glob, q: false }, c.mode, c.cwd, c.verb, { untracked: !!c.untracked });
    else if (c.op === 'canonical') r = canonical(c.p, c.cwd);
    else if (c.op === 'locate') { const a = locate(c.p); r = a ? { top: a.top, rel: a.rel, kind: a.kind } : null; }
    __out.push({ ok: r });
  } catch (e) { __out.push(e instanceof Refusal ? { what: e.path, why: e.why } : { error: String(e && e.stack || e) }); }
}
process.stdout.write(JSON.stringify(__out));
`;

const results = new Map();
for (const repo of [...new Set(cases.map((c) => c.repo))]) {
  const hooks = join(base, repo, '.claude', 'hooks');
  mkdirSync(hooks, { recursive: true });
  writeFileSync(join(hooks, 'rg-oracle.mjs'), src);
  const mine = cases.filter((c) => c.repo === repo);
  writeFileSync(join(base, `cases-${repo}.json`), JSON.stringify(mine.map(fill)));
  const out = JSON.parse(execFileSync(process.execPath, [join(hooks, 'rg-oracle.mjs'), join(base, `cases-${repo}.json`)], { encoding: 'utf8' }));
  mine.forEach((c, i) => results.set(c, out[i]));
}

const raw = (s) => `r##"${s}"##`;
let rs = '//! Generated by `../oracle.mjs` from the JavaScript record guard; do not edit. Each expected value is what the\n' +
  '//! JavaScript function gave for the same case against the same fixture.\n\nuse super::check;\n';
for (const c of cases) {
  const r = results.get(c);
  if (r.error) throw new Error(`${c.name}: the guard failed: ${r.error}`);
  const { name, ...input } = c;
  rs += `\n#[test]\nfn ${name}() {\n    check(\n        ${raw(JSON.stringify(input))},\n        ${raw(JSON.stringify(unfill(r)))},\n    );\n}\n`;
}
writeFileSync(join(here, 'tests', 'cases.rs'), rs);
rmSync(base, { recursive: true, force: true });
process.stdout.write(`${cases.length} cases written to tests/cases.rs\n`);
