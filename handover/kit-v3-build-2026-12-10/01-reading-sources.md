# The texts for the code-structure reading (part B of the build plan)

Every text below is public. All 24 addresses answered on 10 December 2026 with the sizes shown. Nothing here has to
be asked of anyone.

**Fetch them all** (Git Bash, macOS or Linux; run in this folder; on Windows add `--ssl-no-revoke` after `curl` if it
complains about certificate revocation):

```bash
mkdir -p ~/kit-v3-reading && while IFS=$'\t' read -r id file url; do curl -L -s -o ~/kit-v3-reading/"$file" "$url"; done < 01-reading-sources.tsv
```

Keep the downloads outside the repository: they are other people's texts and the repository is public. For a model
session, `pdftotext -layout file.pdf` (from poppler) gives text that can be read and cited by line.

**Already in the repository** (read these first):
[LANE-C.md](../../research-tree/build/units/kit-speed/arch/LANE-C.md), the field's own file from the earlier round
(section A, from line 42: the principles in the field's terms), and
[AUDIT-C.md](../../research-tree/build/units/kit-speed/arch/audit/AUDIT-C.md) (section 3, from line 116: what the
field teaches that would change the design).

## What the design session read, and what it left

From the design's section 15. Line numbers are those of the `pdftotext -layout` text.

| read by the design session | left unread |
|---|---|
| LANE-C.md, section A whole; AUDIT-C.md, section 3 whole | the rest of both |
| the slicing survey (C8) at lines 360 to 372, 849 to 872, 1353 to 1400, 2894 to 2935, of about 2,900 | the rest, its sections on pointers and on unstructured control flow among them |
| the shorter reachability paper (C9b) at lines 555 to 600 and 1032 to 1058 | the rest of it, and the longer report (C9a) whole |
| the large-scale-change chapter (t4-swegoogle) around lines 125 to 133, 200 and 272; the build engine's page (t3-skyframe) around lines 47 to 51; the impact lecture (t4-impact) around lines 50 to 52 | the rest of each |
| | the dependence deck (C10), and every other text of the table below, end to end |

## The texts

| id | what it is | bytes | address |
|---|---|---|---|
| C8 | Tip, "A survey of program slicing techniques" (CWI report, 1994) | 649,570 | https://faculty.cc.gatech.edu/~harrold/6340/cs6340_fall2009/Readings/tip94.pdf |
| C9a | Reps, "Program analysis via graph reachability", the longer report (TR1386, 1998) | 278,199 | https://www.csa.iisc.ac.in/~deepakd/atc-common/reps-cfl-reachability-tr1386.pdf |
| C9b | the same title, the author's version of the paper | 139,008 | https://web.eecs.umich.edu/~ryanph/jhu/cs624/spring21/readings/program-analysis-graph.pdf |
| C10 | CMU 15-411, lecture deck on data dependence in arrays | 1,331,043 | https://www.cs.cmu.edu/~15411/slides/20-dep.pdf |
| t1-mit6189 | MIT 6.189, lecture 11, "Parallelizing compilers" (68 slides) | 953,848 | https://ocw.mit.edu/courses/6-189-multicore-programming-primer-january-iap-2007/d8172b0d04b6bd462126dc552bccd52b_lec11compilers.pdf |
| t1-cs243 | Stanford CS243, lecture 9, "Basic parallelization" (data dependence analysis) | 1,354,340 | https://suif.stanford.edu/~courses/cs243/lectures/L9.pdf |
| t2-cmu210 | CMU 15-210 notes, "Parallel scheduling" (work, span, greedy) | 1,914,044 | https://www.cs.cmu.edu/~15210-s26/notes/scheduling.pdf |
| t3-skyframe | Bazel documentation, "Skyframe" (the build engine's evaluation model) | a live page, about 168,000 | https://bazel.build/reference/skyframe |
| t3-salsa | Salsa book, "The red-green algorithm" and "Durability" | 3,654 and 650 | https://raw.githubusercontent.com/salsa-rs/salsa/master/book/src/reference/algorithm.md and https://raw.githubusercontent.com/salsa-rs/salsa/master/book/src/reference/durability.md |
| t3-rustanalyzer | rust-analyzer, "Architecture" | 28,013 | https://raw.githubusercontent.com/rust-lang/rust-analyzer/master/docs/book/src/contributing/architecture.md |
| t4-york | York University EECS 4313, module 11, "Slicing" | 186,102 | https://wiki.eecs.yorku.ca/course_archive/2014-15/W/4313/_media/module11-slicing.1.pdf |
| t4-impact | EMU CMSE520, lecture 4, "Impact analysis" (a Word file) | 804,467 | https://staff.emu.edu.tr/alexanderchefranov/Documents/CMSE520/CMSE520%20Spring%202026/Lecture%204.%20Impact%20Analysis.docx |
| t4-swegoogle | Software Engineering at Google, chapter 22, "Large-scale changes" (open online edition) | 70,383 | https://abseil.io/resources/swe-book/html/ch22.html |
| t5-aider | aider documentation, "Repository map", and its design post | 30,519 and 40,219 | https://aider.chat/docs/repomap.html and https://aider.chat/2023/10/22/repomap.html |
| t5-stackgraphs | Creager, "Introducing stack graphs" (GitHub engineering blog, 2021) | a live page, about 115,000 | https://github.blog/2021-12-09-introducing-stack-graphs/ |
| bsac | Mokhov, Mitchell, Peyton Jones, "Build systems à la carte: Theory and practice" (2020, open access) | 3,112,784 | https://www.cambridge.org/core/services/aop-cambridge-core/content/view/097CE52C750E69BD16B78C318754C7A4/S0956796820000088a.pdf |
| zimmermann | Zimmermann and others, "Mining version histories to guide software changes" (2005) | 1,948,399 | https://thomas-zimmermann.com/publications/files/zimmermann-tse-2005.pdf |
| crystal | Brun and others, "Proactive detection of collaboration conflicts" (2011) | 1,032,693 | https://people.cs.umass.edu/~brun/pubs/pubs/Brun11fse.pdf |
| codeplan | Bairi and others, "CodePlan: Repository-level coding using LLMs and planning" (arXiv 2309.12499) | 2,177,115 | https://arxiv.org/pdf/2309.12499 |
| llmcompiler | Kim and others, "An LLM compiler for parallel function calling" (arXiv 2312.04511) | 1,020,527 | https://arxiv.org/pdf/2312.04511 |
| agentless | Xia and others, "Agentless: Demystifying LLM-based software engineering agents" (arXiv 2407.01489) | 1,384,716 | https://arxiv.org/pdf/2407.01489 |
| llmmodulo | Kambhampati and others, "LLMs can't plan, but can help planning in LLM-Modulo frameworks" (arXiv 2402.01817) | 1,926,112 | https://arxiv.org/pdf/2402.01817 |

Three lectures could not be had by the earlier rounds (a sign-in page, a refusal, a page that is gone); C8, C9 and
C10 were fetched in their place. If an address stops answering, search the title: each row says what the text is.

Where these lists come from: `research-tree/build/units/kit-redo/manifests/kit-C-codestruct-MANIFEST.md` (C8 to C10)
and the earlier round's list of its lane C texts (the rest).
