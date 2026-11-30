// Builds the owner's page of the file-finding pipeline: node build-page.mjs  ->  pipeline.html beside this file.
// The record behind the page is ../PIPELINE-DETAIL-2026-12-01.md. Nothing here is measured; the page says what is.
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';
const here = dirname(fileURLToPath(import.meta.url));

const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
const SANS = 6.15, MONO = 6.75; // estimated px per character at 12 px sans and 11.2 px mono
function wrap(text, px, per) {
  const max = Math.floor(px / per), out = []; let line = '';
  for (const w of String(text).split(' ')) {
    if (!line) line = w; else if ((line + ' ' + w).length <= max) line += ' ' + w; else { out.push(line); line = w; }
  }
  if (line) out.push(line);
  return out;
}
const warn = [];
// A box: title (bold), tool (mono, the named model or library), lines (wrapped).
function box(o) {
  const pad = 11, iw = o.w - 2 * pad; let y = o.y + 20; let s = '';
  s += `<rect class="b ${o.cls}${o.dash ? ' dash' : ''}" x="${o.x}" y="${o.y}" width="${o.w}" height="${o.h}" rx="7"/>`;
  s += `<text class="bt ${o.cls}" x="${o.x + pad}" y="${y}">${esc(o.title)}</text>`;
  for (const t of wrap(o.tool || '', iw, MONO)) { y += 15; s += `<text class="bm ${o.cls}" x="${o.x + pad}" y="${y}">${esc(t)}</text>`; }
  y += 4;
  for (const ln of o.lines || []) for (const t of wrap(ln, iw, SANS)) { y += 15; s += `<text class="bl" x="${o.x + pad}" y="${y}">${esc(t)}</text>`; }
  if (y > o.y + o.h - 7) warn.push(`${o.title}: text ends at ${y}, box at ${o.y + o.h}`);
  return s;
}
// An arrow along points; label sits at (lx, ly) if given.
function arrow(pts, label, lx, ly, cls = '') {
  const d = pts.map((p, i) => (i ? 'L' : 'M') + p[0] + ' ' + p[1]).join(' ');
  let s = `<path class="ar ${cls}" d="${d}" marker-end="url(#ah${cls.includes('fb') ? 'f' : ''})"/>`;
  if (label) s += `<text class="al" x="${lx}" y="${ly}">${esc(label)}</text>`;
  return s;
}
const lane = (y, h, title, sub) => `<rect class="lane" x="8" y="${y}" width="1784" height="${h}" rx="12"/>` +
  `<text class="lt" x="24" y="${y + 26}">${esc(title)}</text><text class="ls" x="${24 + title.length * 8.6 + 14}" y="${y + 26}">${esc(sub)}</text>`;

let g = '';
// ---------------------------------------------------------------- lane A: the index
g += lane(8, 330, 'A  Index', 'built once per repository on the PC, refreshed on every commit and for unsaved edits; no question is needed for any of it');
const A1 = 60, AH = 118;
g += box({ x: 24, y: A1, w: 170, h: AH, cls: 'plain', title: 'Git repository', tool: 'working tree + history', lines: ['any language; never seen in training'] });
g += box({ x: 228, y: A1, w: 250, h: AH, cls: 'det', title: 'History reader', tool: 'git log --numstat -M', lines: ['one row per commit and file: time, lines added and removed, size of the commit; a file keeps its id through renames'] });
g += box({ x: 512, y: A1, w: 270, h: AH, cls: 'det', title: 'Parser', tool: 'tree-sitter + tags queries', lines: ['definitions, references and import lines per file; tolerates broken syntax; needs no build of the project'] });
g += box({ x: 816, y: A1, w: 280, h: AH, cls: 'det', title: 'Span cutter', tool: '1 span = 1 definition', lines: ['function, method or class header; one skeleton span per file (path, imports, signatures); 60-line windows for files with no definitions'] });
g += box({ x: 1130, y: A1, w: 300, h: AH, cls: 'tr', title: 'Encoder (bi-encoder)', tool: 'CodeRankEmbed · 137 M · MIT · 8,192 ctx', lines: ['fine-tuned by us; a span or a commit message becomes 768 numbers; 84 spans a second on the 12 GB card (measured for this architecture)'] });
g += box({ x: 1464, y: A1, w: 312, h: AH, cls: 'det', dash: 1, title: 'Refresh', tool: 'post-commit hook + dirty check', lines: ['on a commit only changed files are parsed again and only changed spans encoded again; before each question, unsaved edits are indexed first'] });
g += arrow([[194, 119], [224, 119]]);
g += arrow([[110, A1], [110, 48], [647, 48], [647, A1 - 3]]);
g += arrow([[782, 119], [812, 119]], '', 0, 0);
g += arrow([[1096, 119], [1126, 119]], '', 0, 0);
const A2 = 218, SH = 104;
const stores = [
  ['Change facts', 'SQLite · never pre-aggregated', 'commit × file rows; every count is computed per question, as of that moment'],
  ['Link edges', 'SQLite · typed, directed', 'imports, calls, inherits, test-of; resolved by name, so approximate'],
  ['Span table', 'SQLite', 'span id, file, symbol, line range, token count, content hash'],
  ['Word index', 'SQLite FTS5 · BM25', 'fields: path words, symbol name, body; identifiers split into words'],
  ['Span vectors', 'float16 matrix · exact dot product', 'one row per span; 100,000 spans take 154 MB; no approximate index'],
  ['Past changes', 'float16 matrix', 'one vector per commit message, kept with the files that commit touched'],
];
stores.forEach((s, i) => { g += box({ x: 24 + i * 292, y: A2, w: 280, h: SH, cls: 'st', title: s[0], tool: s[1], lines: [s[2]] }); });
g += arrow([[280, A1 + AH], [280, A2 - 3]], 'rows', 288, 202);
g += arrow([[550, A1 + AH], [550, A2 - 3]], 'edges', 558, 202);
g += arrow([[850, A1 + AH], [850, A2 - 3]], 'spans', 858, 202);
g += arrow([[1000, A1 + AH], [1000, A2 - 3]], 'text', 1008, 202);
g += arrow([[1300, A1 + AH], [1300, A2 - 3]], '768-d', 1308, 202);
g += arrow([[1410, A1 + AH], [1410, 196], [1600, 196], [1600, A2 - 3]], 'message vectors', 1440, 192);

// ---------------------------------------------------------------- lane B: one question
const BY = 350;
g += lane(BY, 600, 'B  One question', 'runs on the PC with the 12 GB card, about 2.5 s (reader speed measured, the rest estimated); the coding agent\'s own model spends no tokens on any step in this lane');
// the agent column
g += `<rect class="b ag frame" x="24" y="${BY + 40}" width="292" height="546" rx="10"/>`;
g += `<text class="bt ag" x="38" y="${BY + 62}">Coding agent</text><text class="bm ag" x="38" y="${BY + 78}">a Claude Code session in the repository</text>`;
const G = [
  [BY + 92, 62, '1 · A prompt arrives', ['a hook sends the prompt text']],
  [BY + 178, 78, '2 · Works', ['its context holds the delivered spans; a pointer costs one exact read']],
  [BY + 280, 62, '3 · Edits a file', ['a hook sends the diff so far']],
  [BY + 366, 78, '4 · A test fails, or the set looks wrong', ['a hook sends the error text; or the agent calls locate() itself']],
  [BY + 468, 94, '5 · Finishes', ['partners it left unchanged are named once; then delivered vs changed is logged']],
];
G.forEach((n) => { g += box({ x: 40, y: n[0], w: 250, h: n[1], cls: 'agn', title: n[2], lines: n[3] }); });
for (let i = 0; i < 4; i++) g += arrow([[120, G[i][0] + G[i][1]], [120, G[i + 1][0] - 3]]);
// the loop inside the agent: step 4 back to step 2
g += `<path class="ar loop" d="M 290 ${G[3][0] + 14} C 314 ${G[3][0] - 20}, 314 ${G[1][0] + 96}, 293 ${G[1][0] + 66}" marker-end="url(#ahl)"/>`;
g += `<text class="al lp" x="252" y="${G[2][0] - 7}">loop</text>`;
// taps into the pipeline
const busX = 326, inY = BY + 123;
g += `<path class="ar" d="M 290 ${inY} L 348 ${inY}" marker-end="url(#ah)"/>`;
g += `<path class="ar" d="M 290 ${G[2][0] + 40} L ${busX} ${G[2][0] + 40} L ${busX} ${inY + 26}"/>`;
g += `<path class="ar" d="M 290 ${G[3][0] + 56} L ${busX} ${G[3][0] + 56} L ${busX} ${G[2][0] + 40}"/>`;
g += `<path class="ar" d="M ${busX} ${inY + 26} L 348 ${inY + 26}" marker-end="url(#ah)"/>`;
// row 1
const R1 = BY + 52;
g += box({ x: 352, y: R1, w: 232, h: 216, cls: 'det', title: 'Question parser', tool: 'regex + name-table lookup', lines: ['kind: issue, error or change', 'named: every path, symbol and stack-trace frame of the text that exists in this repository; frames of outside libraries are dropped', 'out: {kind, text, named[], time}'] });
const CH = [
  ['E · Exact names', 'det', 'span table lookup', 'the named files, and the spans that define a named symbol'],
  ['L · Words', 'det', 'FTS5 BM25, top 200 spans', 'the question\'s words against path, symbol and body; a file scores as its best span'],
  ['S · Meaning', 'tr', 'CodeRankEmbed cosine, top 200', 'question vector × span vectors; a file scores as its best span, never as the mean'],
  ['H · Joint changes', 'det', 'SQL over change facts', 'from the named and top files: sum of 1 / commit size, decayed by age'],
  ['G · Links', 'det', 'one hop over link edges', 'what the named and top files import, call, extend or test, and the reverse'],
  ['P · Similar past changes', 'tr', 'cosine over commit messages', 'the 20 nearest earlier commits vote for the files they touched'],
];
CH.forEach((c, i) => { g += box({ x: 616 + (i % 3) * 232, y: R1 + Math.floor(i / 3) * 112, w: 220, h: 104, cls: c[1], title: c[0], tool: c[2], lines: [c[3]] }); });
g += arrow([[584, R1 + 108], [612, R1 + 108]]);
g += `<path class="brace" d="M 606 ${R1} L 600 ${R1} L 600 ${R1 + 216} L 606 ${R1 + 216}"/><path class="brace" d="M 1302 ${R1} L 1308 ${R1} L 1308 ${R1 + 216} L 1302 ${R1 + 216}"/>`;
g += box({ x: 1338, y: R1, w: 240, h: 216, cls: 'trl', title: 'Merge', tool: 'LightGBM · lambdarank', lines: ['a small trained ranker; per channel it sees the file\'s rank, its share of the repository\'s best score and its z-score, never raw counts', 'out: every candidate file in one order'] });
g += arrow([[1308, R1 + 108], [1334, R1 + 108]]);
g += box({ x: 1606, y: R1, w: 170, h: 216, cls: 'det', title: 'Shortlist', tool: 'cut by token budget', lines: ['files in merge order until the reader\'s 2 s are full: about 200 files, 300 spans, 215,000 tokens', 'not a fixed 50'] });
g += arrow([[1578, R1 + 108], [1602, R1 + 108]]);
// row 2, right to left
const R2 = BY + 322, RH = 196;
g += arrow([[1691, R1 + 216], [1691, R2 - 3]], 'spans + facts', 1700, R2 - 22);
g += box({ x: 1466, y: R2, w: 310, h: RH, cls: 'tr', title: 'Reader, pass 1', tool: 'gte-reranker-modernbert-base · 150 M · Apache-2.0 · fine-tuned', lines: ['a cross-encoder: reads one span beside the question. Input: [kind] question | path, symbol, lines | facts | code', 'out: one logit per span', '108,000 tokens a second on this card (measured, untuned): 300 spans in 2 s'] });
g += box({ x: 1168, y: R2, w: 270, h: RH, cls: 'det', title: 'Anchors and closure', tool: 'set step, no model', lines: ['anchors = the spans already above the cut', 'pull in their change partners and linked files, text match or not', 'rewrite each candidate\'s facts relative to the anchors: exact counts, link kind, direction'] });
g += box({ x: 920, y: R2, w: 220, h: RH, cls: 'tr', title: 'Reader, pass 2', tool: 'same model', lines: ['reads only the new spans and the spans whose facts changed', 'at most 48,000 tokens, under 0.5 s', 'two passes, always'] });
g += box({ x: 600, y: R2, w: 292, h: RH, cls: 'det', title: 'Needed or not', tool: 'calibration + cost rule', lines: ['p = sigmoid((z − b) / T), fitted on repositories no model trained on', 'send the body if p ≥ t / (t + C)', 't = tokens of the span; C = tokens the agent spends finding it alone', 'a per-repository offset follows the outcomes'] });
g += box({ x: 352, y: R2, w: 220, h: RH, cls: 'det', title: 'Pack', tool: 'pinpoint to line ranges', lines: ['join adjacent ranges; each span goes as body, as pointer (signature + lines) or not at all', 'out: path, lines, level, p, reason'] });
g += arrow([[1466, R2 + 98], [1442, R2 + 98]], 'z', 1450, R2 + 90);
g += arrow([[1168, R2 + 98], [1144, R2 + 98]], '', 0, 0);
g += arrow([[920, R2 + 98], [896, R2 + 98]], 'z', 904, R2 + 90);
g += arrow([[600, R2 + 98], [576, R2 + 98]], 'set', 580, R2 + 90);
g += `<path class="ar ret" d="M 352 ${R2 + 60} L 340 ${R2 + 60} L 340 ${G[1][0] + 22} L 294 ${G[1][0] + 22}" marker-end="url(#ahr)"/>`;
g += `<text class="al rt" x="340" y="${R2 - 8}">context pack: only what passed the cut</text>`;
// outcome log and feedback
g += box({ x: 352, y: BY + 528, w: 300, h: 62, cls: 'st', title: 'Outcome log', tool: 'per repository: delivered vs really changed' });
g += arrow([[290, BY + 560], [348, BY + 560]]);
g += `<path class="ar fb" d="M 652 ${BY + 560} L 746 ${BY + 560} L 746 ${R2 + RH + 3}" marker-end="url(#ahf)"/>`;
g += `<text class="al" x="760" y="${BY + 556}">moves this repository's threshold after every finished task; no training</text>`;

// ---------------------------------------------------------------- lane C: training
const CY = 962;
g += lane(CY, 342, 'C  Training', 'once, on 3 rented RTX PRO 6000 cards (96 GB each), about 8 hours; nothing is trained per repository; nothing here runs at question time');
const T = [
  ['Repository draw', 'plain', 'whole repositories per group', ['train · merge-fit · calibration · test', 'test questions are dated after every base model\'s cut-off']],
  ['Example tables', 'det', 'three question kinds', ['issue → spans the fix changed', 'one file\'s diff → rest of that commit', 'error text → spans the fix changed', 'cases with no text overlap are kept']],
  ['Hard negatives', 'det', 'same repository, same moment', ['top of BM25 and of the base encoder, and change partners', 'guard: never a file that changed with a right file soon after']],
  ['Retriever', 'tr', 'CodeRankEmbed · InfoNCE', ['in-batch negatives plus 7 hard ones, gradient caching', '2 passes over 150,000 examples']],
  ['Shortlists + merge', 'trl', 'LightGBM, cross-fitted', ['encode again with the tuned encoder, run all six channels, fit the merge on repositories the encoder did not train on']],
  ['Reader', 'tr', 'gte-reranker-modernbert-base · binary cross-entropy', ['on its own shortlists, facts line included; anchors drawn from the truth, some wrong on purpose', 'about 200,000 questions × 16 spans (estimate)']],
  ['Calibrate, then test', 'det', 'temperature scaling + conformal risk control', ['calibration repositories: T, b and the threshold', 'test repositories: exact sets, misses, wasted tokens, agent tokens with and without']],
];
const TW = 238, TG = 14.3;
T.forEach((t, i) => { g += box({ x: 24 + i * (TW + TG), y: CY + 42, w: TW, h: 146, cls: t[1], title: t[0], tool: t[2], lines: t[3] }); if (i) g += arrow([[24 + i * (TW + TG) - TG, CY + 115], [24 + i * (TW + TG) - 2, CY + 115]]); });
// the hour bar
const HB = CY + 232, HX = 24, HW = 1752 / 8;
const seg = [[0, 0.3, 'plain', 'measure'], [0.3, 2.1, 'tr', 'retriever · 3 cards · 1.8 h'], [2.1, 3.6, 'trl', 'encode again, shortlists, merge · 1.5 h'], [3.6, 7.1, 'tr', 'reader · 3 cards · 3.5 h'], [7.1, 7.6, 'det', 'calibrate'], [7.6, 8, 'plain', 'slack']];
g += `<text class="al" x="${HX}" y="${HB - 10}">The 8 rented hours (estimates: each rented card taken as 2.5 × the 12 GB card's measured rate until read from the machine)</text>`;
seg.forEach((s) => { const x = HX + s[0] * HW, w = (s[1] - s[0]) * HW; g += `<rect class="b ${s[2]}" x="${x}" y="${HB}" width="${w - 3}" height="34" rx="5"/>`; if (w > 60) g += `<text class="bl" x="${x + 9}" y="${HB + 22}">${esc(s[3])}</text>`; });
for (let h = 0; h <= 8; h++) g += `<text class="al" x="${HX + h * HW - (h === 8 ? 22 : 0)}" y="${HB + 52}">${h} h</text>`;
g += `<text class="al" x="${HX}" y="${HB + 76}">No large teacher model in these hours: an 8 B reranker scoring even 45,000 of the reader's questions once would take about 22 of the 24 card-hours. Before the rental, on the PC: cloning, parsing, indexing and mining negatives.</text>`;

const svg = `<svg viewBox="0 0 1800 1314" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="The file-finding pipeline: index, one question, training, and the coding agent's loop">
<defs>
<marker id="ah" viewBox="0 0 10 10" refX="8.5" refY="5" markerWidth="7" markerHeight="7" orient="auto"><path class="ahp" d="M1 1L9 5L1 9z"/></marker>
<marker id="ahr" viewBox="0 0 10 10" refX="8.5" refY="5" markerWidth="8" markerHeight="8" orient="auto"><path class="ahp r" d="M1 1L9 5L1 9z"/></marker>
<marker id="ahl" viewBox="0 0 10 10" refX="8.5" refY="5" markerWidth="8" markerHeight="8" orient="auto"><path class="ahp r" d="M1 1L9 5L1 9z"/></marker>
<marker id="ahf" viewBox="0 0 10 10" refX="8.5" refY="5" markerWidth="7" markerHeight="7" orient="auto"><path class="ahp f" d="M1 1L9 5L1 9z"/></marker>
</defs>
${g}
</svg>`;

// ---------------------------------------------------------------- the page around the drawing
const steps = [
  ['Index build', 'tree-sitter, SQLite with FTS5, CodeRankEmbed', 'the repository\'s files and its git history', 'span table, word index, span vectors, change facts, link edges, past-change vectors', 'once: about 13 min for 68,000 spans (from a measured 84 spans/s)', '0', 'works on a repository never seen: nothing in the index is learned from it'],
  ['Refresh', 'git hook, git status', 'the changed files only', 'new rows and vectors for changed spans', 'under 1 s per commit (estimate)', '0', 'the index is never behind the code the agent is editing'],
  ['Question parser', 'regular expressions, name table', 'the prompt, the error output or the diff', '{kind, text, named[], time}', 'under 10 ms (estimate)', '0', 'one entry for all three kinds of question'],
  ['E · exact names', 'SQLite lookup', 'named[], span table', 'spans with a flag and a trace depth', 'under 5 ms (estimate)', '0', 'the half of questions that name the place: never left to a vector'],
  ['L · words', 'SQLite FTS5 (BM25)', 'question words, word index', 'top 200 spans with scores', '10 to 50 ms (estimate)', '0', 'identifiers and error strings in a vocabulary no model trained on'],
  ['S · meaning', 'CodeRankEmbed, exact dot product', 'question vector, span vectors', 'top 200 spans with cosines', 'about 20 ms (estimate)', '0', 'the question and the code use different words'],
  ['H · joint changes', 'SQL over change facts', 'named and top files', 'weight per partner file, plus its own change rate', '10 to 30 ms (estimate)', '0', 'files that must change together though nothing in their text says so'],
  ['G · links', 'SQL over link edges', 'named and top files', 'neighbours with link kind and direction', 'under 5 ms (estimate)', '0', 'the cause sits one call or import away from the symptom'],
  ['P · similar past changes', 'CodeRankEmbed, exact dot product', 'question vector, past-change vectors', 'votes per file from the 20 nearest commits', 'under 5 ms (estimate)', '0', 'history for a question that names no file: what did similar work touch before'],
  ['Merge', 'LightGBM, lambdarank objective', 'per channel: rank, share of best, z-score', 'one order over every candidate file', 'under 10 ms (estimate)', '0', 'scores that keep their meaning in a repository of any size or age'],
  ['Reader, pass 1', 'gte-reranker-modernbert-base, fp16', 'question + span + facts, about 700 tokens each', 'one logit per span', '2 s for 215,000 tokens (measured rate)', '0', 'whether this code answers this question: read together, not compared as two summaries'],
  ['Anchors and closure', 'set operations, SQL', 'spans above the cut; change facts; link edges', 'new candidates; facts rewritten relative to the anchors', 'under 50 ms (estimate)', '0', 'a file is needed because another needed file is: candidates see each other here'],
  ['Reader, pass 2', 'the same model', 'new and changed inputs only', 'logits for them', 'under 0.5 s (measured rate)', '0', 'the files that do not look related to the question at all'],
  ['Needed or not', 'temperature scaling, cost rule, conformal threshold', 'logits, span sizes, the outcome log', 'body, pointer or nothing per span', 'under 1 ms', '0', 'the exact set: nothing sent unless its expected saving beats its size'],
  ['Pack', 'string assembly', 'the kept spans', 'text of at most 10,000 characters through a hook', 'under 5 ms', 'only the pack itself', 'the agent reads the needed lines, not whole files'],
  ['Outcome log', 'transcript reader, git', 'what was delivered; what the agent then read and changed', 'one row per task; the threshold offset', 'after the task', '0', 'the cut tracks this repository without any training'],
];
const stepRows = steps.map((s) => `<tr><th scope="row">${esc(s[0])}</th>${s.slice(1).map((c) => `<td>${esc(c)}</td>`).join('')}</tr>`).join('\n');

const models = [
  ['Retriever (channels S and P)', 'nomic-ai/CodeRankEmbed', '136.7 M', 'MIT', '8,192 tokens', '0.27 GB', '768 numbers, CLS pooling; needs its query prefix and the remote-code flag', 'Alibaba-NLP/gte-modernbert-base (149 M, Apache-2.0, 8,192): taken if, after the same fine-tuning, it puts more of the right files in the shortlist on held-out repositories. Qwen3-Embedding-0.6B (596 M, Apache-2.0, 32 K) only if both small ones leave the shortlist short.'],
  ['Reader (cross-encoder)', 'Alibaba-NLP/gte-reranker-modernbert-base', '150 M', 'Apache-2.0', '8,192 tokens', '0.30 GB', 'an encoder with a classification head; measured at 108,000 tokens a second on the 12 GB card, 3.1 times the 0.6 B model, so it reads about 300 spans in 2 s where the other reads about 100', 'Qwen/Qwen3-Reranker-0.6B (596 M, Apache-2.0, 32 K; measured at 34,600 tokens a second): taken back if, after the same fine-tuning, its exact-set rate at equal seconds is higher. Only speed is measured so far, not reading quality.'],
  ['Teacher', 'none in the first run', '', '', '', '', 'the labels are the fix itself; a large teacher does not fit the 24 card-hours', 'if a later run has the hours: Qwen/Qwen3-Reranker-8B (8.19 B, Apache-2.0) or nomic-ai/CodeRankLLM (7.61 B, MIT, listwise). Decided by reading the reader\'s errors: a teacher earns its hours only if they are files that were relevant but unlabelled.'],
  ['Merge', 'LightGBM, lambdarank', 'a few MB', 'MIT', '', 'processor only', 'boosted trees over about 30 relative features', 'none close; a linear model is the check that the trees add anything.'],
  ['Parser', 'tree-sitter with its language pack', '', 'MIT', '', 'processor only', 'one grammar per language, same code for all', 'a precise indexer per language (SCIP): exact links, but it needs each project to build, so not for unseen repositories.'],
  ['Word index', 'SQLite FTS5', '', 'public domain', '', 'processor only', 'BM25 built in; lives in the same file as the span table, updated in one transaction', 'Tantivy: taken if a 400-word question takes over 50 ms on the largest repository.'],
  ['Vector search', 'exact dot product in PyTorch', '', 'BSD-style', '', '154 MB per 100,000 spans', 'no approximate index: a repository is small', 'FAISS flat index: the same result; taken only past a few million spans.'],
  ['Serving', 'one Python process: PyTorch + Transformers, fp16', '', 'BSD-style, Apache-2.0', '', 'about 2 GB of the 12 GB (both candidate readers together peaked at 2.2 GB, measured)', 'both models stay loaded; runs in a container on the PC, bound to localhost', 'ONNX Runtime: taken if the measured time per question is over the budget.'],
  ['Agent interface', 'Claude Code hooks + one MCP tool', '', '', '', '', 'hooks cost the agent no call; the tool is for its own re-query', ''],
];
const modelRows = models.map((m) => `<tr><th scope="row">${esc(m[0])}</th><td class="mono">${esc(m[1])}</td>${m.slice(2).map((c) => `<td>${esc(c)}</td>`).join('')}</tr>`).join('\n');

const html = `<title>File-Finding Pipeline</title>
<meta name="claude:viewport-fit-sides" content="cover">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=IBM+Plex+Mono:wght@400;500&family=IBM+Plex+Sans:wght@400;500;600&display=swap">
<style>
/* layout: one wide technical sheet; the drawing first, the tables that back it below */
:root{--bg:#F6F7F9;--panel:#FFFFFF;--fg:#18202B;--mut:#566173;--line:#C6CDD8;--lane:#EEF1F5;
--tr:#3643B8;--trbg:#E8EAFA;--trl:#6A5AA8;--trlbg:#EFEAF8;--det:#0B6B5E;--detbg:#E1F2EE;--st:#8A5A00;--stbg:#FAEFD4;--ag:#A61E55;--agbg:#FBE6EE;--pl:#566173;--plbg:#ECEFF3;
--sans:"IBM Plex Sans",system-ui,"Segoe UI",Arial,sans-serif;--mono:"IBM Plex Mono",ui-monospace,Consolas,monospace}
@media (prefers-color-scheme:dark){:root:not([data-theme="light"]){--bg:#12161C;--panel:#1A2029;--fg:#E6EAF0;--mut:#9BA6B5;--line:#394453;--lane:#171C24;
--tr:#A5AEFF;--trbg:#23284F;--trl:#C3B4F2;--trlbg:#2A2542;--det:#6FD3C2;--detbg:#143A35;--st:#E9BE62;--stbg:#3A2E12;--ag:#F58FB6;--agbg:#40182A;--pl:#9BA6B5;--plbg:#222932;color-scheme:dark}}
:root[data-theme="dark"]{--bg:#12161C;--panel:#1A2029;--fg:#E6EAF0;--mut:#9BA6B5;--line:#394453;--lane:#171C24;
--tr:#A5AEFF;--trbg:#23284F;--trl:#C3B4F2;--trlbg:#2A2542;--det:#6FD3C2;--detbg:#143A35;--st:#E9BE62;--stbg:#3A2E12;--ag:#F58FB6;--agbg:#40182A;--pl:#9BA6B5;--plbg:#222932;color-scheme:dark}
body{background:var(--bg);color:var(--fg);font-family:var(--sans);font-size:15px;line-height:1.5}
.wrap{max-width:1840px;margin:0 auto;padding-block:28px 56px;padding-left:max(16px,env(safe-area-inset-left,0px));padding-right:max(16px,env(safe-area-inset-right,0px));display:flex;flex-direction:column;gap:30px}
h1{font-size:30px;font-weight:600;margin:0;letter-spacing:-.01em;text-wrap:balance}
h2{font-size:20px;font-weight:600;margin:0 0 10px;text-wrap:balance}
h3{font-size:15px;font-weight:600;margin:0 0 4px}
p{margin:0 0 8px;max-width:78ch}
.lead{display:grid;grid-template-columns:minmax(0,1.3fr) minmax(0,1fr);gap:28px;align-items:start}
.lead ol{margin:6px 0 0;padding-left:20px;max-width:86ch}.lead li{margin-bottom:4px}
.status{border:1px solid var(--line);border-left:4px solid var(--st);background:var(--panel);border-radius:6px;padding:12px 14px}
.status p{margin:0 0 4px}
.legend{display:flex;flex-wrap:wrap;gap:8px 18px;font-size:13px;color:var(--mut);margin-top:10px}
.legend span{display:inline-flex;align-items:center;gap:6px}
.sw{width:14px;height:14px;border-radius:3px;border:1.5px solid;display:inline-block}
.sw.tr{background:var(--trbg);border-color:var(--tr)}.sw.trl{background:var(--trlbg);border-color:var(--trl)}.sw.det{background:var(--detbg);border-color:var(--det)}.sw.st{background:var(--stbg);border-color:var(--st)}.sw.ag{background:var(--agbg);border-color:var(--ag)}
.scroll{overflow-x:auto;border:1px solid var(--line);border-radius:10px;background:var(--panel)}
.scroll svg{display:block;width:100%;min-width:1500px;height:auto}
svg text{font-family:var(--sans);fill:var(--fg)}
.lane{fill:var(--lane);stroke:var(--line);stroke-width:1}
.lt{font-size:16px;font-weight:600}.ls{font-size:12.5px;fill:var(--mut)}
.b{stroke-width:1.3}.b.dash{stroke-dasharray:5 4}
.b.tr{fill:var(--trbg);stroke:var(--tr)}.b.trl{fill:var(--trlbg);stroke:var(--trl)}.b.det{fill:var(--detbg);stroke:var(--det)}.b.st{fill:var(--stbg);stroke:var(--st)}.b.plain{fill:var(--plbg);stroke:var(--pl)}
.b.ag{fill:var(--agbg);stroke:var(--ag)}.b.ag.frame{fill:none;stroke-width:2}.b.agn{fill:var(--agbg);stroke:var(--ag)}
.bt{font-size:13.5px;font-weight:600}.bm{font-family:var(--mono);font-size:11.2px}.bl{font-size:12px}
.bm.tr{fill:var(--tr)}.bm.trl{fill:var(--trl)}.bm.det{fill:var(--det)}.bm.st{fill:var(--st)}.bm.plain{fill:var(--pl)}.bm.ag,.bt.ag{fill:var(--ag)}
.ar{fill:none;stroke:var(--mut);stroke-width:1.5}.ahp{fill:var(--mut)}
.ar.ret,.ar.loop{stroke:var(--ag);stroke-width:2.2}.ahp.r{fill:var(--ag)}
.ar.fb{stroke:var(--st);stroke-dasharray:6 4}.ahp.f{fill:var(--st)}
.brace{fill:none;stroke:var(--mut);stroke-width:1.2}
.al{font-family:var(--mono);font-size:11px;fill:var(--mut)}.al.rt,.al.lp{fill:var(--ag);font-weight:500}
.grid2{display:grid;grid-template-columns:repeat(auto-fit,minmax(340px,1fr));gap:16px}
.grid2.wide{grid-template-columns:repeat(auto-fit,minmax(min(620px,100%),1fr))}
.card{background:var(--panel);border:1px solid var(--line);border-radius:8px;padding:14px 16px;min-width:0}
.card p{max-width:none}.card ul{margin:4px 0 0;padding-left:18px}.card li{margin-bottom:3px}
.f{font-family:var(--mono);font-size:13px;background:var(--lane);border-radius:5px;padding:8px 10px;margin:6px 0;overflow-x:auto;white-space:pre}
table{border-collapse:collapse;width:100%;font-size:13px;font-variant-numeric:tabular-nums}
th,td{text-align:left;vertical-align:top;padding:7px 10px;border-bottom:1px solid var(--line)}
thead th{font-size:11.5px;text-transform:uppercase;letter-spacing:.05em;color:var(--mut);font-weight:600;white-space:nowrap}
tbody th{font-weight:600;white-space:nowrap}
.mono{font-family:var(--mono);font-size:12px}
.tw table{min-width:1280px}
pre.pack{font-family:var(--mono);font-size:12.5px;line-height:1.45;background:var(--lane);border-radius:6px;padding:12px 14px;overflow-x:auto;margin:6px 0 0}
.three{display:grid;grid-template-columns:repeat(auto-fit,minmax(300px,1fr));gap:16px}
.tag{font-family:var(--mono);font-size:11px;letter-spacing:.04em;text-transform:uppercase;color:var(--mut)}
@media (max-width:900px){.lead{grid-template-columns:1fr}}
</style>
<div class="wrap">
<header class="lead">
<div>
<h1>File-finding pipeline: what runs, with which model, in what order</h1>
<ol>
<li><b>Before any question</b>, the repository is cut into spans (one per function or class) and indexed six ways. No model has to have seen the repository.</li>
<li><b>Per question</b>, six cheap channels propose files, a small trained ranker orders them, and a 150 M reader reads each proposed span beside the question, twice: the second time knowing which spans it already judged needed.</li>
<li><b>The cut is by cost, not by count</b>: a span is sent only if the tokens it is expected to save the agent exceed its own size. The agent gets line ranges, not a top 10.</li>
<li><b>The agent never searches first</b>: hooks send its prompt, its diff and its errors to the pipeline and put the answer in its context. When the set was wrong, it asks again with what it has learned.</li>
</ol>
<div class="legend"><span><i class="sw tr"></i>trained neural model</span><span><i class="sw trl"></i>small trained ranker</span><span><i class="sw det"></i>fixed code, nothing learned</span><span><i class="sw st"></i>store on disk</span><span><i class="sw ag"></i>the coding agent's side</span></div>
</div>
<aside class="status">
<p><b>Status: a design. Nothing is built, trained or measured.</b></p>
<p>Model names, sizes, licences and context lengths were read from each model's own card on 30 November 2026. Speeds marked "measured" come from our own earlier runs of the same architectures on the 12 GB card; everything marked "estimate" is arithmetic on those.</p>
<p>Four counts on data we already hold were run on 30 November (processor only, tuning data only); their results are under the drawing. The two candidate readers were timed on the card on 1 December; the faster one is now the reader.</p>
</aside>
</header>

<section>
<h2>The whole system</h2>
<div class="scroll">${svg}</div>
</section>

<section>
<h2>What the counts and the speed measurement found</h2>
<div class="grid2 wide">
<div class="card"><h3>1. The shortlist is the weakest stage</h3>
<p>Share of the right files inside an untrained shortlist of 64 files (FixFlow / clinic / zulip): <b>88 / 62 / 72 %</b> on the change question; <b>81 / 68 / 83 %</b> on the issue question, and <b>91 / 79 / 85 %</b> once the past-changes channel is added. At 200 files it is 87 to 99 %. Five of six cells are under the 85 % line the written design set.</p>
<p>What it changes: the first stage is built and measured before the reader is trained, and the reader's real speed decides how far down the list it can read. Links as a channel added no right files on two repositories; they stay as a fact the reader sees.</p></div>
<div class="card"><h3>2. Similar past changes earns its place</h3>
<p>Adding it puts <b>10, 11 and 2 more points</b> of the right files into the top 64. The rule fixed beforehand was 2 points or more on two repositories, so the channel stays.</p>
<p>Limit: the old test questions are themselves commit messages, so matching them to past commit messages is easier than matching a real issue will be.</p></div>
<div class="card"><h3>3. Finding a file alone costs the agent about 1,900 tokens</h3>
<p>From 169 real tasks in 88 sessions on the two product repositories: when the prompt does not name the file, the agent spends a median of <b>1,900 tokens of search output and 4 model turns per needed file</b>. A quarter of tasks need no search; a quarter spend 6,300 or more; the mean is 10,200.</p>
<p>This is C in the cut below. The median is used; using the mean would send about five times more freely.</p></div>
<div class="card"><h3>4. The second reader pass is not settled</h3>
<p>A file tied to an already-right file is right 1.6 to 2 times as often as a file tied to any top-10 file. That falls between the two lines fixed beforehand, so the count neither keeps nor drops the pass.</p>
<p>What separates is the strength of the tie: with five or more joint changes a tied file is right 23 and 26 % of the time on two repositories (against 1.2 % for any file) and 1.5 % on the large one (against 0.09 %). So the closure step pulls partners in order of tie strength. Whether the reader then picks the right one is untested.</p></div>
<div class="card"><h3>5. The small reader is three times as fast, so it is now the reader</h3>
<p>Both candidate readers were timed on the 12 GB card, untuned, on 700-token inputs: the 150 M one reads <b>108,000 tokens a second</b>, the 0.6 B one <b>34,600</b>. The ratio is 3.1; the rule fixed beforehand made the small one first choice at 2.5 or more.</p>
<p>In 2 s it reads about 300 spans, so the shortlist grows from about 64 files to about 200, where the first count found 87 to 99 % of the right files. Both models together used 2.2 GB of the card. Only speed was measured: whether the small reader judges as well as the larger one is decided after training, at equal seconds.</p></div>
</div>
</section>

<section>
<h2>Needed or not: how the set is decided</h2>
<div class="grid2 wide">
<div class="card"><h3>1. What the reader sees per span</h3>
<pre class="pack">question: [ERROR] TypeError: unsupported operand ...
          (200 tokens at most)
span:     billing/tax.py | apply_tax() | lines 40-71
facts: named in question: no | trace: not in it
 changed with billing/invoice.py 7 of its last 12 changes,
 last 3 weeks ago | imported by billing/invoice.py
 3 of the 20 most similar past changes touched this file
code: def apply_tax(amount, region): ...   (430 tokens at most)</pre>
<p>The counts in the facts line are computed exactly by SQL. No model is asked to count.</p></div>
<div class="card"><h3>2. How candidates see each other</h3>
<p>Pass 1 judges each span against the question alone. The spans it puts above the cut become anchors. The set step then asks the stores: which files changed with an anchor, which import or call it, which test it. Those files join the candidates even with no word in common with the question, and every candidate's facts line is rewritten relative to the anchors. Pass 2 reads only what is new or changed.</p>
<p>So "this file is needed because that one is" is carried by exact facts, not by a second network. Two passes, always: the cost is known in advance.</p></div>
<div class="card"><h3>3. From logit to probability</h3>
<div class="f">z = the reader's logit for this span
p = sigmoid((z − b_kind − λ_repo) / T_kind)</div>
<p>T and b are fitted per question kind on calibration repositories that no model trained on. λ is set by conformal risk control: the smallest shift for which the share of needed spans missed, averaged over the calibration questions with one worst case added, stays under the target. The guarantee is on the miss side only, and on average over questions.</p>
<p>A new repository is not like the calibration ones, so its own finished tasks join the calibration set with a higher weight, and λ is chosen again after each. No model is retrained.</p></div>
<div class="card"><h3>4. The cut: two costs, both in tokens</h3>
<div class="f">send the body     if  p ≥ t / (t + C)
send a pointer    if  p ≥ s / (C − r)     (and the body rule fails)
send nothing      otherwise</div>
<p>t = tokens of the span's body. s = tokens of a pointer (path, symbol, lines, signature: about 30). r = cost of one exact read (about 100). C = tokens the agent spends finding a needed span by itself.</p>
<p><b>Cost of sending too much</b> is t, known exactly at decision time. <b>Cost of a miss</b> is C, measured from agent transcripts: the search and read calls between the start of a task and the first touch of a file that was not delivered, With the measured C = 1,900 (the median of 169 tasks; the share of tasks where the file is never found is not in it yet): a 60-token helper goes at p ≥ 0.03, a 700-token function at p ≥ 0.27, a 3,000-token class at p ≥ 0.61.</p></div>
</div>
</section>

<section>
<h2>The agent's side</h2>
<div class="grid2">
<div class="card"><h3>The loop</h3>
<table><tbody>
<tr><th scope="row">When it calls</th><td>It does not, at first. A prompt hook fires before the model's first turn and sends the prompt text to the local server (limit 30 s; the pipeline needs about 3).</td></tr>
<tr><th scope="row">What is sent</th><td>The prompt text; later the working-tree diff after each edit, and the output of a failing command. Always with the list of spans already delivered.</td></tr>
<tr><th scope="row">What comes back</th><td>A context pack of at most 10,000 characters (the hook limit): bodies in order of value until the limit, the rest as pointers. After the first pack only the difference is sent, and it is often empty.</td></tr>
<tr><th scope="row">What it loads</th><td>The bodies are already in context. A pointer costs one read of the exact line range. It opens nothing else unless it chooses to search.</td></tr>
<tr><th scope="row">If the set was wrong</th><td>It calls the tool locate(text, have, not_needed, found): spans it judged useless are excluded for the session, files it found itself become anchors, and the closure runs from them. Its own search tools stay available; every use after a delivery is logged as a miss.</td></tr>
<tr><th scope="row">Before it stops</th><td>A stop hook names, once, any strong change partner of an edited file that was left untouched ("tax.py changed with invoice.py 7 of 12 times"). Then delivered vs changed goes to the outcome log.</td></tr>
</tbody></table></div>
<div class="card"><h3>What the agent receives (example)</h3>
<pre class="pack">needed code for: ERROR · index at a1b2c3 + 2 unsaved files

billing/invoice.py:120-188   Invoice.total()      BODY     p .97
  why: frame 2 of the stack trace
  120  def total(self):
  ...
billing/tax.py:40-71         apply_tax()          BODY     p .91
  why: changed with invoice.py 7 of 12 times; imported by it
  40   def apply_tax(amount, region):
  ...
billing/tests/test_invoice.py:210-240  test_total_rounding
                                                  POINTER  p .42
  why: test of Invoice.total()

not sent, next most likely: billing/currency.py  p .08</pre>
<p>Text, not JSON: fewer tokens. Each line carries its reason, so the agent can judge a doubtful span without opening it.</p></div>
</div>
</section>

<section>
<h2>Every component: what it reads, writes and costs</h2>
<div class="scroll tw"><table>
<thead><tr><th>Component</th><th>Runs on</th><th>Reads</th><th>Writes</th><th>Time on the PC</th><th>Agent tokens</th><th>The problem it answers</th></tr></thead>
<tbody>
${stepRows}
</tbody></table></div>
</section>

<section>
<h2>Named choices</h2>
<div class="scroll tw"><table>
<thead><tr><th>Role</th><th>Choice</th><th>Size</th><th>Licence</th><th>Context</th><th>Memory at use</th><th>Why this one</th><th>Runner-up, and the measurement that decides</th></tr></thead>
<tbody>
${modelRows}
</tbody></table></div>
<p style="margin-top:10px;color:var(--mut)">Ruled out by licence (non-commercial): SweRankEmbed and SweRankLLM, the jina code embedder and the jina listwise reranker. SweRankEmbed-Small is CodeRankEmbed fine-tuned, so starting from CodeRankEmbed and training on our own pairs loses the published weights, not the architecture.</p>
</section>

<section>
<h2>Training, in order</h2>
<div class="grid2">
<div class="card"><h3>Examples and labels</h3><ul>
<li><b>Issue:</b> the issue text as first posted → the spans the linked fix changed, on the code as it was before the fix.</li>
<li><b>Change:</b> the diff of one file of a commit → the spans the rest of that commit changed. Free labels from history; one starting file per commit, so large commits do not dominate.</li>
<li><b>Error:</b> issues and failing-test output that hold a stack trace → the spans the fix changed. How many exist is the first count.</li>
<li><b>Label rules:</b> lock files, generated files and formatting-only edits are removed from the answers. No question is removed because its answer has no words in common with it: those are the cases the pipeline is for.</li></ul></div>
<div class="card"><h3>Losses and negatives</h3><ul>
<li><b>Retriever:</b> InfoNCE over in-batch negatives plus 7 hard negatives per question, from the same repository at the same moment; other right spans masked out.</li>
<li><b>Guard:</b> a span of a file that changed together with a right file soon after is never used as a negative.</li>
<li><b>Reader:</b> binary cross-entropy on the yes/no logit, per span. A set decision needs an absolute probability per span; a softmax over a list gives only an order.</li>
<li><b>Reader's inputs:</b> its own stage's shortlists, so it learns that stage's mistakes. Half the examples carry anchor facts, anchors drawn from the true answer with one wrong anchor in ten. The facts line is dropped in 15 % so it cannot lean on it blindly.</li></ul></div>
<div class="card"><h3>What fits in 24 card-hours</h3><ul>
<li>Measured on the 12 GB card: the encoder trains at about 28,000 tokens a second and encodes 84 spans a second; the 150 M reader reads 108,000 tokens a second.</li>
<li>Assumed until read from the machine: one rented card = 2.5 × that.</li>
<li>Retriever: 150,000 examples × 4,500 tokens × 2 passes → 1.8 h on three cards.</li>
<li>Encoding again with the tuned encoder: 3.4 M spans in 1.5 h. This bounds how many repositories get full shortlists.</li>
<li>Reader: 3.5 h → about 200,000 questions × 16 spans × 700 tokens, one pass, taking its training speed as the encoder's (same size; an estimate).</li>
<li>In the first 20 minutes the real speed is measured and the example counts are scaled by rule; the retriever is finished first.</li></ul></div>
<div class="card"><h3>How it is judged</h3><ul>
<li>Only on repositories held out whole, on questions dated after every base model's cut-off; the owner's private repositories are the cleanest test.</li>
<li>Per question: is the delivered set exactly the needed set; share of needed spans missed; tokens sent that were not needed.</li>
<li>The ceiling of each stage: share of needed files the shortlist held (the reader cannot recover the rest).</li>
<li>The agent itself on the same tasks with and without the pipeline: whole-task tokens, time and whether the fix is right.</li>
<li>Per repository, with the share of repositories where it is worse than word search plus counting.</li></ul></div>
</div>
</section>

<section>
<h2>What is decided, what is new, what is still an estimate</h2>
<div class="three">
<div class="card"><span class="tag">From the written design</span><ul>
<li>One question record for issue, error and change.</li>
<li>Exact names, words, meaning, joint changes and links as separate channels; a file scores as its best span.</li>
<li>A learned merge on relative features.</li>
<li>History as exact counts, given to the reader as text.</li>
<li>Links as a one-hop step, no graph network.</li>
<li>A cross-encoder started from a pretrained reranker (the written design had about 0.5 B).</li>
<li>Whole repositories held out; tests after the cut-off.</li></ul></div>
<div class="card"><span class="tag">New in this version</span><ul>
<li>The unit is the span, with a skeleton span per file, so pinpointing is native.</li>
<li>A sixth channel: similar past changes.</li>
<li>The shortlist is cut by the reader's token budget, not at 50; the reader is the 150 M one, chosen by measured speed.</li>
<li>Two reader passes with anchors: how candidates see each other.</li>
<li>Binary cross-entropy in place of a softmax over the list.</li>
<li>Calibration, the cost rule with two measured costs, and a threshold that follows each repository.</li>
<li>Body, pointer or nothing per span.</li>
<li>The agent's hooks, the re-query tool, the stop check and the outcome log.</li>
<li>No teacher in the first run, by the hour arithmetic; base weights chosen by licence.</li></ul></div>
<div class="card"><span class="tag">Estimates and open measurements</span><ul>
<li>Every time on the PC except the measured rates and the readers' speed.</li>
<li>The rented card's speed (2.5 × is an assumption).</li>
<li>C is now measured at the median (1,900 tokens), on our own sessions only; the cost of a task where the file is never found is not in it.</li>
<li>How much of the needed set the shortlist holds on unseen repositories, with the trained encoder and merge. Untrained, on our three, 64 files hold 62 to 91 %.</li>
<li>Whether the second pass helps: the count could not tell, and the same idea in a cheap form gave no gain on our data. The reader form is untested.</li>
<li>How well the small reader judges against the 0.6 B one: only their speed was measured.</li>
<li>How many error questions with a known fix exist.</li>
<li>Files a fix adds cannot be answers; context the agent only reads is not in the labels.</li></ul></div>
</div>
</section>
</div>
`;
writeFileSync(resolve(here, 'pipeline.html'), html);
// a stand-alone copy to look at locally before publishing (the Artifact tool adds the document skeleton itself)
writeFileSync(resolve(here, 'preview.html'), `<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><style>body{margin:0}</style></head><body>${html}</body></html>`);
console.log(warn.length ? 'OVERFLOW:\n' + warn.join('\n') : 'no overflow', '| bytes', html.length);
