// library/tests/recall-test-5.mjs: recall test 5 (2026-12-04, audit L13). Ten questions on work since 2026-11-25.
//   node library/tests/recall-test-5.mjs [--json out.json]
// Each question is put as the words a new session would type into `bash library/lookup.sh`. It passes when a record that
// holds the answer (an id of `ids`) stands in the first ten lines of the output (the first line, the counts, included).
// This measures that the library finds the answer, not that the answer is true: the numbers of every record written from a
// document were checked at their place by docs/program/library-coverage-2026-12-04/check-numbers.mjs. The questions were
// chosen from the work (commit subjects and work documents), their words fixed before the first run.
import { execFileSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
export const QUESTIONS = [
  { q: "What is kit v2's architecture, and has any of it been built?", words: ['kit', 'v2', 'architecture'], ids: ['lc2-0407', 'lc2-0700'], answer: "A decision layer outside the model's turn; designed only, nothing built, run or tested." },
  { q: "How many tokens did the model build's smoke test use, against what limit?", words: ['smoke', 'test', 'tokens'], ids: ['lc4-0112'], answer: '22 M tokens against a limit of 8 M.' },
  { q: "Why did the owner see three sessions on the session tool's first page that he had not started, and what changed?", words: ['first', 'page', 'sessions', 'started'], ids: ['r58-0086'], answer: "The page showed only sessions active since local midnight, so a session whose starter fell outside it was drawn as a top box of its own; the page now covers more." },
  { q: "Did running the Rust move's level 2 checks on four lanes make them faster?", words: ['four', 'lanes'], ids: ['lc5-0304'], answer: 'The lanes work without disturbing one another, but a speed-up is not proven: 44 page ids failed, so the times cannot be compared.' },
  { q: 'Does context tree 2 claim any gain?', words: ['context', 'tree', 'gain'], ids: ['lc6-0402', 'lc3-0404'], answer: 'No gain figure is claimed: its numbers are arithmetic on assumed effects, not a forecast; the design is untested.' },
  { q: 'What did the owner say about gates that are too strict, and which two were loosened?', words: ['gates', 'too', 'strict'], ids: ['r58-0083'], answer: 'On 2026-12-02 he asked for them to be loosened where too strict: the fan-out gate (a meter reading counts for every later wave) and the window ceiling.' },
  { q: "Why does the kit's set-up wire only Rust programs and no JavaScript hook?", words: ['kit', 'Rust', 'JavaScript'], ids: ['r58-0019'], answer: 'The owner ruled the kit hooks are built in Rust with no JavaScript fallback ("no fallbacks needed"); a second machine needs the Rust toolchain.' },
  { q: "What share of the right files does the file-finding pipeline's untrained shortlist hold at 64 files?", words: ['shortlist', '64', 'files'], ids: ['r58-0301', 'lc2-0702'], answer: '62 to 88 % of the right files on the change question (88.3, 62.0 and 72.3 % on three repositories).' },
  { q: 'What is not known until the first 20 minutes on the rented cards?', words: ['rented', 'cards', 'unknown'], ids: ['lc2-0502'], answer: "The card's real speed on 16-bit math, whether memory and processors are per card, whether sharing and counters work, the link speed, the data's size and the batch where the card stops getting faster." },
  { q: 'Was the data hypothesis reached by a graph of thoughts?', words: ['data', 'hypothesis', 'graph', 'of', 'thoughts'], ids: ['lc4-0600', 'r58-0027'], answer: 'No: five whole designs were scored once and merged once by the judge; the owner ordered the method run in the open.' },
];

export function run() {
  const rows = QUESTIONS.map((t) => {
    const out = execFileSync('bash', ['library/lookup.sh', ...t.words], { cwd: root, encoding: 'utf8', maxBuffer: 1 << 26 });
    const lines = out.split(/\r?\n/).slice(0, 10);
    const at = lines.findIndex((l) => t.ids.some((id) => l.startsWith(id + ' |')));
    return { q: t.q, words: t.words.join(' '), ids: t.ids, found: at >= 0, line: at >= 0 ? at + 1 : null };
  });
  return rows;
}
if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const rows = run();
  rows.forEach((r, i) => console.log(`${r.found ? 'pass' : 'FAIL'}  Q${i + 1} (${r.found ? 'line ' + r.line : 'not in the first ten lines'}): ${r.q}  [lookup ${r.words}]`));
  console.log(`${rows.filter((r) => r.found).length} of ${rows.length} answered from the first ten lines.`);
  const j = process.argv.indexOf('--json');
  if (j > 0) writeFileSync(process.argv[j + 1], JSON.stringify(rows, null, 1));
}
