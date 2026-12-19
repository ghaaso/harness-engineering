# Where test jobs in code the models have not seen can come from (12 December 2026)

Stage 1b of `research-tree/build/KIT-PLAN-TO-THE-END-2026-12-11.md`. Session df8b9be6 (Sonnet, kind collect); state
`research-tree/build/KIT-JOBS-SOURCES-STATE.md`. Nothing was run, built, installed, cloned or fetched as code: other
repositories were read only with `git log`, `show`, `diff` and `grep`; the public side is listings only. His other
projects are named here by a letter and their kind of work; the key from letters to folders and commits is in
`C:/Users/User/Documents/projects/research-runs/kit-jobs/KEY.md` (outside every repository, with the raw scans).
Marks: [c] counted by a program from the history, [proxy] a count that stands in for what the formula counts,
[quoted] from a named page, [not run] nothing was executed.

## The answer

**His own code has enough large jobs; none has a proven judge yet.**

- **Three of his repositories qualify**: a field-service business app (A: web, mobile and server; TypeScript and Python),
  a small-business inventory and accounts web application (B: Python), and a mobile-and-server application (C: a Rust
  workspace with Kotlin and C++ parts). The other nine repositories with history on this PC are research, empty, one day
  old, public copies or have no tests (section 3). Folders named in the session logs that are gone hold nothing here.
- **Single merged changes: 121 usable** (tests changed, at least 5 code files [c]). They are small to medium: the
  largest is about 390 (definitions added plus edit sites [proxy]), none reaches 500; 44 are under 60, which suits the
  job that should not pay; 14 are over 200.
- **Large jobs are stretches of consecutive merged changes, as the earlier jobs were.** Cut into non-overlapping
  stretches of 20 to 30 entries of each main line there are **13 large ones** (500 or more [proxy]; 15 counting two
  just under): 4 in A, 5 in B, 4 in C. Cut at twice the length there are 6, and one of 1,890 in A. They are
  alternatives, not additions.
- **With a judge, by structure: all 13.** Each adds 98 to 557 test cases in at least 10 new test files; none of them
  has been run, so **jobs with a proven judge: 0**. The next stage proves each by running base against end.
- **The suites can run offline on this PC** for two of the three, as far as the listings show: B has a test image
  already built here and A's web and mobile suites need only Node; A's server tests and B need a local database image
  that is also here; C needs the Rust toolchain that is on the host, not an image (section 4).
- **The public source adds** wholly new repositories created after the model's training data ends (**June 2026** [quoted],
  section 6). About five fit by size, language and merged volume (section 6); each is a download the owner would be
  asked to approve, and none was fetched.

## 1. What the tests will use, and its cut-off [quoted]

The timed sessions use Opus 5.5. The provider's models overview (`platform.claude.com/docs/en/about-claude/models/overview`)
gives, in the Claude Opus 5.5 column: "Reliable knowledge cutoff | Jun 2026" and "Training data cutoff | Jun 2026";
its own model page (`.../models/opus-5-5/overview`) says "Released September 22, 2026" and repeats both cut-offs.
So public changes merged **after 30 June 2026** cannot be in its training; a repository **created** after that date has
no code the model could have seen either, which is the stronger case (section 6). His repositories are private
(never given to any outside service by this session; whether any was ever public was not looked up: that would need an
outside request naming it, which rule 4 forbids).

## 2. His own repositories: the candidates

All three are read from the main line of each (first-parent history). A is on `main` (186 entries; 979 commits over all
branches), B on `main` (443 commits, 67 merges), C on its working line (155 entries; 576 commits, two authors: it is the
one the teammate also wrote in, see section 7).

| letter | kind of work | languages (code files in the stretches) | months | tests at the end [c] | a test command that runs offline |
|---|---|---|---|---|---|
| A | field-service business app: web manager, mobile app, server | Python, TypeScript, JavaScript | June to November 2026 | about 1,250 server test functions in 44 files; about 860 web and mobile cases | web: Vitest; mobile: Jest; server: pytest, 26 of its 42 test files need a local PostgreSQL (skipped without one) |
| B | small-business inventory and accounts web application | Python (Django), SQL | October to mid-November 2026 | about 1,880 test functions in 210 test files | pytest-django against PostgreSQL inside a container; a test image for it exists on this PC |
| C | mobile-and-server application | Rust (about 90 %), Kotlin, C++, JavaScript | December 5 to 11, 2026 | about 880 `#[test]` functions in about 170 files | `cargo test --offline --locked` (the workspace file says the one fetch needs the network once); Kotlin and C++ parts: no offline test found |

Each of the three also has its design documents in the same repository (hundreds of files): see section 7, "the answer
may sit in the base".

### 2a. The large stretches (13), by structure

Size = definitions added plus edit sites in non-test code [proxy]; the earlier jobs held 570 to 650 counted places, a
different unit, so these are comparable in kind, not in number. "Largest piece" = the largest group of changed files
tied to each other by import lines among the changed files [c, file level: coarse; the earlier cut counted places and
found 1 to 4 % in one hand, so file level overstates ties]. "Days" are the calendar days the stretch spans.

| id | kind | commits | code files | test files (new) | size [proxy] | test cases added | days | largest piece of files | pieces / alone | where the files lie |
|---|---|---|---|---|---|---|---|---|---|---|
| A-1 | field-service | 45 | 81 | 33 (10) | 617 | 149 | 7 | 46 % | 27 / 25 | server 41, web 21, mobile 19 |
| A-2 | field-service | 72 | 126 | 36 (25) | 716 | 173 | 6 | 42 % | 24 / 22 | server 70, mobile 52, web 4 |
| A-3 | field-service | 20 | 115 | 77 (35) | 842 | 557 | 110 | 43 % | 23 / 21 | server 52, mobile 49, web 14 |
| A-4 | field-service | 20 | 44 | 44 (30) | 574 | 357 | 2 | 33 % | 30 / 29 | server 27, web 17 |
| B-1 | inventory and accounts | 52 | 109 | 62 (55) | 832 | 506 | 1 | 62 % | 34 / 31 | one package, 109 files |
| B-2 | inventory and accounts | 49 | 61 | 45 (35) | 615 | 322 | 2 | 49 % | 25 / 23 | one package |
| B-3 | inventory and accounts | 70 | 111 | 69 (55) | 1,089 | 476 | 2 | 57 % | 49 / 48 | one package |
| B-4 | inventory and accounts | 83 | 96 | 70 (25) | 936 | 286 | 2 | 68 % | 25 / 22 | one package, 6 SQL |
| B-5 | inventory and accounts | 153 | 71 | 54 (31) | 629 | 229 | 5 | 68 % | 17 / 15 | one package |
| C-1 | mobile-and-server | 79 | 77 | 47 (41) | 1,280 | 201 | 1 | 48 % | 18 / 9 | Rust only, at least 5 crates |
| C-2 | mobile-and-server | 81 | 102 | 49 (34) | 1,413 | 133 | 3 | 70 % | 23 / 19 | Rust 81, scripts 21 |
| C-3 | mobile-and-server | 88 | 102 | 40 (19) | 1,453 | 98 | 1 | 44 % | 51 / 49 | Rust 58, Kotlin 30, scripts 14 |
| C-4 | mobile-and-server | 220 | 167 | 81 (47) | 2,574 | 207 | 3 | 61 % | 66 / 65 | Rust 110, Kotlin 28, C++ 13, scripts 16 |

Two more of A (45 and 62 commits; 492 and 497) lie just under 500 and are not counted in the 13.
Alternatives at twice the length (6 stretches; each contains two of the above and shares their files):
A: 739, 1,173 and 1,275 (90, 134 and 66 commits; 15 to 52 new test files); B: 1,614 and 1,430 (119 and 236 commits;
90 and 56 new test files); C: 2,702 (169 commits). At eight times the shortest, one stretch of A: 200 commits, 284
code files, 126 test files, 1,144 test cases added.

How they hang together, as far as file and import lists show:
- A is three trees side by side (server in Python, web in JavaScript, mobile in TypeScript) that do not import each
  other; inside each tree the files tie in groups. The server's groups and the web and mobile's groups can be written
  apart; the checks cannot be joined until the server's interface is settled. A-3 spans 110 calendar days with only 20
  entries: each entry is a large squashed change.
- B is a single Python package; its stretches add new modules (a stage of the plan at a time: the history names each
  stage and records that its gate passed), so most new files stand alone or tie to one shared kernel: the largest piece
  is 49 to 68 % of the files, the pieces number 17 to 49.
- C is a workspace of many small crates built by sessions through the kit's landing program; the ties run through
  crate interfaces. Each crate's own tests can be run apart.

### 2b. The single changes (121)

| letter | usable | under 60 | 60 to 199 | 200 to 499 | at 500 or more | with 3 or more new test files and 100 or more places |
|---|---|---|---|---|---|---|
| A | 59 | 33 | 23 | 3 | 0 | 13 |
| B | 28 | 4 | 17 | 7 | 0 | 15 |
| C | 34 | 7 | 23 | 4 | 0 | 1 |

Usable = tests changed, at least 5 test cases added, at least 5 code files, not a merge that only brings the main line
into a branch (10 of C's are such integration merges and are left out). These are the candidates for "should not pay"
(fast for a plain session) and for a second, smaller test beside the large ones. Of the 59 in A, 32 touch two or more
languages; none of B's does; 5 in C do.

## 3. What was left out, and why

| letter | what it is | why not |
|---|---|---|
| D | a small web project | 7 commits, all on one day: no history to cut |
| E | a university machine-learning project | 19 commits, no tests |
| F | an empty repository | nothing in it |
| G, H, I, J, M | the owner's research repositories (a model-building repository, this harness repository, the kit's test sandbox, a pilot, research notes) | research output, documents and data; G and H (the two scanned) have 8 and 11 changes with 3 or more code files, and the sessions that would work on them have this research in their own context |
| N | a one-commit demo kit around a public tool | public code |
| other folders in the session logs | older locations of the same products and school work | no longer on this PC or hold no git history |

## 4. The judge: what the listings show, and what they cannot

A candidate needs tests that fail at the base and pass at the end. By the history, **structure is present in all 13**:
tests were added or changed in the same stretch (98 to 557 cases in 10 to 55 new test files), and the end states are the
ends of gated lines: A's main line runs a CI of lint, format, web tests, build and mobile tests on every change (the
workflow file is in the repository); B's merge messages record each stage's "root gate passed"; C's landing program adds
a "Land-Check: all" line to each landing. That makes a passing end state likely. It does **not** make a judge: [not run].

| letter | to run | already on this PC | to be downloaded or built |
|---|---|---|---|
| A | Node 22 for web and mobile suites; Python 3.12 and PostgreSQL 16 for the server | Node 22 and Python images, a PostgreSQL 16 image | each base's packages (`npm ci`, `pip install`): not cached for an old base; a download to be named |
| B | pytest-django in the test image, PostgreSQL | a test image built twice here (2.3 GB), a PostgreSQL 17 image, Python 3.13 | the image's packages for a base whose lock file differs |
| C | Rust toolchain, the crate registry offline | toolchain and registry on the host | crates for a base whose lock file differs; Android and C++ builds not offline |

Whether the PC's copies of the packages match each base is **not checked**: each is a download, so no step of it was run.

## 5. The request in the author's own words

- **A**: 59 of the usable single changes carry 300 or more characters of the author's text in the merge or change message
  (pull request text); 45 session logs exist (39 start with a message of 600 characters or more), but their dates
  cover only the later months. The stretches' request would be those texts in order, as in the earlier jobs.
- **B**: 28 of 28 usable changes carry 300 or more characters; 42 session logs (32 long first messages), whose file dates
  were reset by a copy on 2 December, so they are not matched to jobs.
- **C**: only 9 of the 34 usable changes carry 300 or more characters; the request lies in the unit briefs (58 in the
  repository: written by sessions from his instructions, so not wholly his words) and in 183 session logs (154 with a
  long first message), where his own words are. Matching a stretch to its logs was **not done**.

## 6. Public repositories: changes after the model's training data ends

The generic listing used the provider's own cut-off: created after 1 July 2026. Queries were: language, stars over 150,
created after 1 July 2026, sorted by stars; and, per repository, counts of merged pull requests after 1 July and after
22 September. No project name or code of his went into any request; the client name was a generic string. Nothing was
cloned or downloaded. Descriptions below are the repositories' own text, read as data.

**What the listing shows**: 3,011 Python, 1,667 TypeScript, 986 Rust and 425 Go repositories with over 150 stars were
created after 1 July 2026 [c, one listing a language, 10 December 2026]; most are very new (months) and many are viral
agent tools of 15,000 to 290,000 stars. By size, language and permissive licence, and leaving out those whose subject
is not neutral or whose size runs to gigabytes, the candidates by public name are:

| repository (public name) | language | created | size | merged PRs after 1 Jul / after 22 Sep [c] | largest merged PRs by comments (additions/deletions, files, commits) | test command by convention; tests seen at the root |
|---|---|---|---|---|---|---|
| libracoder/kiri | Rust, Apache-2.0 | 2 Nov 2026 | 17.8 MB | 525 / 525 | #119: +6,116/-267, 74 files, 62 commits; #47: +124/-15, 8 files | `cargo test`; crates folder, bench folder, Cargo.lock |
| net-merge/net-merge | Go, MIT | 12 Oct 2026 | 1.9 MB | 69 / 69 | #47: +1,293/-22, 20 files; #82: +979/-18, 16 files | `go test ./...`; `internal` and `cmd` folders |
| MobAI-App/simslim | Go, MIT | 20 Jul 2026 | 3.0 MB | 52 / 22 | #62: +1,499/-27, 13 files; #28: +1,391/-50, 11 files | `go test ./...`; `*_test.go` files at the root (macOS-only subject: may not run in a Linux container) |
| firecrawl/anydoc | Rust, MIT | 3 Aug 2026 | 0.8 MB | 27 / 6 | #112: +4,724/-299, 41 files, 34 commits; #117: +2,363/-37, 43 files | `cargo test`; `tests` folder, fuzz folder |
| google-research/harness2 | Python, Apache-2.0 | 6 Oct 2026 | 7.3 MB | 17 / 17 | #76: +443/-33, 5 files | `pytest`; `tests` folder |

Also listed but not looked into: deepseek-ai/DeepInfer (Python, Apache-2.0, 3.3 MB, 8 merged PRs after 1 July) and
browser-use/jev-ultrafast (Python, MIT, 4.6 MB, 5): too few merged changes. Excluded for size: repositories of 200 MB
to over 1 GB in the same listing.

What this gives: a single merged public change of the size of his medium ones (up to about 74 files) and, in kiri, a
stream of 525 merged changes from which stretches of the kind used above can be cut. All of them are whole new
repositories, so neither the code nor its history can be in the training data. Each would be a download (clone plus
its packages) to be named and approved once; sizes of a shallow clone are about the repository's size above.
Whether a pull request changes tests, and whether the suite passes offline, was not read.

## 7. What was not checked, and the risks

- **No judge was run**; no suite was run on any base; no package was downloaded. Everything in section 4 is from file
  lists and configuration.
- **The answer may sit in the base.** Each of A, B and C keeps its design documents (hundreds of files: stage plans, the
  decision records, the briefs) in the repository, and the work followed those plans. A session given a base may find the
  design of the change already written there. That is how real work often goes, but it means a job's difficulty is
  partly in reading, not in writing, and the packet should say which documents are in the base.
- **The models know the style.** Most of the code in the three repositories was written by Claude sessions in 2026. The
  code is unseen; its habits are not.
- **C is co-written with the teammate** (223 of 576 commits are theirs). It is on this PC, but using their changes as test
  jobs is his word, not this session's. A and B are his alone as far as the author lines show.
- **Sizes are proxies.** "Definitions added plus edit sites" is not the earlier count of places; the file-level piece
  sizes cannot be compared with the place-level ones of the earlier cut. A stretch's real number of places and its split
  are to be counted by the earlier programs in stage 2.
- **The plain session's pace on these jobs is unknown.** A job large by structure may still be quick for a plain session.
  Size, tied pieces and judge only make a job *eligible* (stage 1c decides the pass line).
- **Stretches overlap if cut differently**; the counts above are of one cut each, not the number of distinct jobs possible.
- **The public list** has pull-request size and merged volume only; test files in a pull request, the test command, and
  whether the suite runs offline were not read (reading them means fetching file lists or code). Repositories created
  this year change fast: the base chosen decides everything.
- **Search limits**: the listing service allowed 60 detailed requests an hour from this address; it was exhausted once, so
  the public detail is for the repositories named, not a survey.

DONE
