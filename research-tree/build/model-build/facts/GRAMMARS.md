# Grammars: two facts for the parser unit (collected 2026-12-02)

Paths: PD = docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md; DC = same folder, DATA-CONTRACT.md;
BS = same folder, BUILD-SPEC-HYPOTHESIS-2026-12-02.md; INV = research-tree/build/model-build/facts/INVENTORY.md.
Also searched: COMPARISON-PLAN-HYPOTHESIS-2026-12-02.md (CP), GRAPH-TRANSFORMER-HYBRID-2026-11-30.md, MODEL-HYPOTHESIS-2026-11-26.md.

## Part 1. Our own files

(a) Size of a line window: NOT STATED. Search words: window, windows, "lines per", "-line", "window of", stride, chunk.
Only mention: PD 137-138 "...and line windows for files with no definitions." (no size). INV 21 (C02) repeats it via
PD 17-18, 143-145. PD 358 "Spans longer than the reader's 512 tokens are scored in windows" is a token window of the
reader, not a line window of the parser.

(b) Overlap of line windows: NOT STATED. Search words: overlap, stride, window. Hits for "overlap" are BS 543 and 562
("a unit (a span, a chunk, a line window) is right when it overlaps a carried range": label overlap, not window overlap)
and CP 231, 241 (a copy overlapping computation).

(c) Tokenizer that counts the tokens of a span: NOT STATED. Search words: tokenizer, tokenize, tiktoken, "token count",
tokens. Nearest lines:
- BS 380: "about 70, the code in 430 (PD 566-568), cut once on the text with the 150 M reader's tokenizer as the measure."
  (the reader's item, not the parser's span token count).
- PD 578: "the 150 M model's inputs were assembled by hand because its tokenizer class lacks one method."
- INV 21 (C02): the spans table has a `tokens` column; no tokenizer is named there or in PD 17-18, 132-158.

(d) Languages the corpus or parser must cover: NOT STATED as a list in the designs, the data contract or the
specification. Lines that touch it:
- INV 21 (C02): "which languages: not stated".
- PD 91: "tree-sitter (Python binding 0.27.0) with tree-sitter-language-pack 1.28.0 | MIT" (the pack has 371 languages; no subset chosen).
- PD 150: "tree-sitter parses without a build and tolerates broken syntax (`facts/library-facts.md`), which an unseen repository and a half-edited file both need."
- DC 107: "main_language, n_commits_mainline, n_files_head, archived" (a field, no list); DC 246 strata by language; DC 251 "languages" in describe.json.
- PD 203: "(diff headers; stack-trace forms per language)" with no list.
- BS: no language named (only "tree-sitter 0.27.0", BS 939).
- Outside the files named in the brief: DATA-EXECUTION.md 159-165 lists stack-trace patterns for Python, Java,
  JavaScript, Go, Rust, Ruby. That is for finding trace paths in issues, not a corpus or parser requirement.
Result: no language list is named. The table below covers the twenty of the brief, plus python and javascript (the
two extra names from DATA-EXECUTION 159-165; java, go, rust, ruby are already among the twenty).

## Part 2. tree-sitter-language-pack 1.28.0 (public sources only)

Licence: PyPI metadata licence_expression "MIT" (https://pypi.org/pypi/tree-sitter-language-pack/1.28.0/json); repository
https://github.com/xberg-io/tree-sitter-language-pack, LICENSE is the MIT text, "Copyright 2025-2026 Kreuzberg, Inc.".
Source read: crates/ts-pack-core/src/download.rs and download/transport.rs at tag v1.28.0 (raw.githubusercontent.com).

Host and pattern (transport.rs `resolve_manifest_url`; download.rs line 22):
- Manifest: https://github.com/xberg-io/tree-sitter-language-pack/releases/download/v1.28.0/parsers.json
  (29,981 bytes; overridable by env TREE_SITTER_LANGUAGE_PACK_MANIFEST_URL, file:// allowed).
- Form: ONE ARCHIVE PER PLATFORM, not one file per language. The manifest `platforms` map gives url, sha256 and size;
  download.rs 263 "Downloads the platform bundle if any requested languages are missing"; it checks the sha256 and
  extracts the shared libraries into a cache. The manifest has one group, "all" (371 languages). Bundle cap in code: 2 GiB.
- Windows x86_64: .../releases/download/v1.28.0/parsers-windows-x86_64.tar.zst = 22,340,196 bytes (manifest).
- Linux x86_64 (the training image): .../parsers-linux-x86_64.tar.zst = 23,733,146 bytes (manifest; a HEAD request
  returned HTTP 200, Content-Length 23733146). Others: linux-aarch64 23,034,748; macos-arm64 26,684,034;
  macos-x86_64 22,822,128; windows-aarch64 22,039,731.
- The per-language field `size` ("Size of the parser shared library in bytes", download.rs 118-120) is 0 for every
  language checked in the v1.28.0 manifest. No per-language download size exists in the sources reached.

Table. URL is the one platform archive for every row (parsers-<platform>.tar.zst under the release URL above).
Licence column: the pack's licence (MIT); the grammar's own repository is given, its licence was not read.

| language | bytes (per language) | licence of the pack | grammar repository in language_definitions.json |
|---|---|---|---|
| go | none (manifest 0) | MIT | tree-sitter/tree-sitter-go |
| rust | none | MIT | grammar-orchard/tree-sitter-rust-orchard |
| java | none | MIT | grammar-orchard/tree-sitter-java-orchard |
| c | none | MIT | xberg-io/tree-sitter-c |
| cpp | none | MIT | tree-sitter/tree-sitter-cpp |
| c_sharp (manifest key `csharp`) | none | MIT | tree-sitter/tree-sitter-c-sharp |
| ruby | none | MIT | tree-sitter/tree-sitter-ruby |
| php | none | MIT | tree-sitter/tree-sitter-php |
| kotlin | none | MIT | fwcd/tree-sitter-kotlin |
| swift | none | MIT | alex-pinkus/tree-sitter-swift |
| scala | none | MIT | tree-sitter/tree-sitter-scala |
| bash | none | MIT | TheAuditorTool/tree-sitter-bash |
| lua | none | MIT | MunifTanjim/tree-sitter-lua |
| html | none | MIT | tree-sitter/tree-sitter-html |
| css | none | MIT | grammar-orchard/tree-sitter-css-orchard |
| json | none | MIT | tree-sitter/tree-sitter-json |
| yaml | none | MIT | tree-sitter-grammars/tree-sitter-yaml |
| toml | none | MIT | tree-sitter-grammars/tree-sitter-toml |
| markdown | none | MIT | tree-sitter-grammars/tree-sitter-markdown |
| sql | none | MIT | Goldziher/tree-sitter-sql |
| python (extra) | none | MIT | grammar-orchard/tree-sitter-python-orchard |
| javascript (extra) | none | MIT | grammar-orchard/tree-sitter-javascript-orchard |

Totals. Languages part 1 (d) names: none, so 0 languages. The twenty: no per-language bytes exist; the download is the
one platform archive, 23,733,146 bytes (Linux x86_64) or 22,340,196 bytes (Windows x86_64), the same whichever languages
are asked for, since the code fetches the whole bundle when one language is missing.

## Not reached
- Per-language byte sizes: the manifest carries 0; member sizes would need the archive downloaded and unpacked (forbidden;
  it is zstd, so a HEAD request cannot list members).
- Licences of the upstream grammars: only the pack's MIT licence was read; the grammar repositories' LICENSE files were
  not fetched, nor were the "-orchard" and xberg-io forks examined.
- Whether the Python wheel's binding uses this same download path: the Rust core's download.rs was read, the binding's code was not.
- GitHub's API listing was rate-limited, so the repository tree was not listed; files were read by raw URL.
- Downloaded: parsers.json (30 KB), language_definitions.json, download.rs, transport.rs, CHANGELOG.md, README.md, LICENSE, and the PyPI JSON. No parser, wheel or sdist.

DONE
