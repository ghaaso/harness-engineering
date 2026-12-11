# What the mechanisms of build systems, test selection, continuous integration and snapshots can and cannot do

Compiled 2026-12-11 by session e292148f (field session F1 of the round that takes the kit's bottlenecks through their
fields), which wrote `docs/program/hypotheses/KIT-FIELD-1-CHECKS-HYPOTHESIS-2026-12-11.md`, from material it read
itself. The lens is the owner's (CLAUDE.md rule 9): what a mechanism can and cannot do, the law it obeys with its
conditions, and the counterexample, with the place in the source. No leaderboard figures; where a source gives a gain
it is not carried. This file holds no choice about the kit; the hypothesis does. Entries marked "derived here" are
short arguments of this session that rest on the entries beside them; they are not in the sources. Line numbers are
those of the plain copies named in the state file `research-tree/build/KIT-FIELD-1-STATE.md`, which also gives each
source's address, size and why its scope fits.

## Sources

| short | source | read |
|---|---|---|
| **BS** | Mokhov, Mitchell, Peyton Jones, "Build Systems a la Carte" (2018): the framework that takes build systems apart | whole |
| **G18** | "Software Engineering at Google", chapter 18, "Build Systems and Build Philosophy" | whole |
| **G23** | the same book, chapter 23, "Continuous Integration" | whole |
| **YH** | Yoo and Harman, "Regression testing minimization, selection and prioritization: a survey" | section 2 (lines 137 to 268) and section 4, test case selection (lines 689 to 1259) |
| **PY** | Pezze and Young, "Software Testing and Analysis", the lecture deck of chapter 22 | whole (the regression part is slides 26 to 34) |
| **EK** | Gligoric, Eloussi, Marinov, "Practical Regression Test Selection with Dynamic File Dependencies" (the paper of the mechanism adopted for the reach map; the record's copy) | lines 1 to 696: all but the related work, the conclusion and the references |
| **RC** | the Rust compiler's development guide, "Incremental compilation" | whole |
| **BW, BC** | Bazel's documentation, "Persistent workers" and "Remote caching" | the pages' own text less the server recipes (lines 39 to 135 and 244 to 264; 39 to 105 and 316 to 343) |
| **GO** | the Go command's own documentation (`alldocs.go`) | the `-overlay` flag and "Build and test caching" only |
| **VT, TM** | Vitest's command-line guide; the pytest-testmon read-me | the `related` command; whole |
| **CW, FC, RF** | MIT 6.1810, the copy-on-write lab; the Linux manual page of `ioctl_ficlone`; Microsoft's "Block cloning on ReFS" | the problem and the solution; description and errors; whole |

---

## 1. A build, taken apart

**1.1 What a build is.** A store maps keys to values; some keys are inputs; every other key has a task that computes
its value from the values of the keys it depends on. A build system brings a target key and everything it depends on
up to date. It is correct if, afterwards, no input was changed and every non-input key holds exactly what its task
would compute from the final store. (BS lines 385 to 407, 643 to 674)
- Can: be said of anything with this shape: object files, spreadsheets, test results, an index of a codebase. The
  task description "is completely isolated from the world of compilers ... It just computes a single output, in a
  side-effect-free way". (BS lines 495 to 498)
- Cannot: hold for a task with dependences that form a ring; every system in the paper is correct "only under the
  assumption that the given task description is acyclic". (BS lines 676 to 679)

**1.2 Minimality: the law of the field.** "A build system is minimal if it executes tasks at most once per build and
only if they transitively depend on inputs that changed since the previous build." It is "their raison d'etre". The
only way to run a task at most once and be correct is to build keys in an order that respects their dependences.
(BS lines 131 to 134, 766 to 768)
- Size. The work of a minimal build is the tasks downstream of what changed, each once. It does not depend on the
  size of the store. Regression testing without it is "often proportional to product size, not change size".
  (PY slide 27)
- **Counterexample (the busy build).** A build with no memory recomputes a key once for every key that depends on
  it: "it cannot keep track of keys it has already built, and will therefore busily recompute the same keys again
  and again if they have multiple dependents". (BS lines 528 to 531)
- Cannot: be reached by a system that is not told, or cannot observe, what a task reads (1.6).

**1.3 Two choices that are independent of each other.** In which order tasks run (the scheduler), and whether a task
needs to run at all (the rebuilder). Any scheduler can be combined with any rebuilder. (BS lines 770 to 773, 1058 to
1060; the table at 926 to 935)

**1.4 Deciding whether to run: four ways.** (BS lines 814 to 914)
- A dirty bit (a changed input marks everything downstream): minimal, but no early cutoff: the dependents are
  already marked. Make's file times are this, and can be fooled by a touched file. (lines 821 to 848, 170 to 172)
- Verifying traces: for each key the hashes of the dependences used last time; run again only if one differs.
  Supports dependences found while running, minimality and early cutoff. (lines 850 to 879)
- Constructive traces: the same, and the value itself is kept, many per key, so a result made before, by anybody,
  is fetched and not rebuilt. This is what a shared cache is. (lines 881 to 896; 261 to 313)
- Deep constructive traces: keyed on the hashes of the terminal inputs only, so nothing in between is looked at.
  Cannot do early cutoff, and needs every task to be deterministic.
- **Counterexample (the Frankenbuild).** A profile is produced by a task that is not deterministic; a report made
  from an earlier profile is fetched by the hash of the program alone; the store now holds a report that does not
  match its own profile, incorrect by every definition. (BS lines 1513 to 1528)

**1.5 Early cutoff.** "When it executes a task and the result is unchanged from the previous build, it is
unnecessary to execute the dependent tasks." (BS lines 255 to 258, the figure at 229 to 230) The Rust compiler's form
of it: after re-executing a query whose inputs changed, "we always check whether it produced the same result as the
previous time. If it did, we can still mark the query as green, and hence avoid re-executing dependent queries",
because "the query may only use part of its input". (RC, "The basic algorithm")
- Can: stop a change at the first key whose value did not change. A change inside a body stops at the body's own
  interface if the interface is a key of its own.
- Cannot: help where the keys are coarse. If one key holds a whole module, any change to it changes the key. A
  project in one module means "the build system will always need to build the entire project all at once", cannot
  spread or cache parts; finer targets are rebuilt less often and let the system run "only a limited subset of tests
  that could be affected by any given change". (G18 lines 369 to 375)

**1.6 Tasks that are not functions.** Untracked dependences (the compiler's version), tasks that are not
deterministic, and volatile tasks that change in every build. A task with untracked dependences can be made safe by
marking it volatile, "at the cost of minimality". (BS lines 1412 to 1435) A shared cache works only if the build is
reproducible: "the same set of inputs will produce exactly the same output on any machine"; and fetching must be
faster than building, which "is not always the case". (G18 lines 325 to 327) Sandboxes hold a task to its declared
inputs. (G18 line 297)

**1.7 Dependences found by running.** Some dependences are known only when the task runs. They are recorded by
running the task with a callback that notes every key it asks for; they cannot be had without running it. (BS lines
718 to 741) A scheduler for them either restarts a task whose dependence is not ready, which is not minimal ("a task
may start, do some meaningful work, and then abort"), or suspends it until the dependence is built. (BS lines 788 to
812)

**1.8 Running at once.** With the dependences known, "whenever all dependencies of a task are complete, the task
itself can be started". (BS lines 1395 to 1396) A system can do this safely only if it knows what each step reads and
writes: a script-like task "can do anything", so the system "has to restrict the entire build to running on a single
thread" or risk conflicts; with declared inputs and outputs steps run side by side and their outputs are reused.
(G18 lines 189 to 195, 269 to 273)

**1.9 Memory against recomputation.** Memoization stores values instead of computing them again; a minimal build
does that and more: when one input changes, "only necessary, incremental recomputation will be performed -- an
optimisation that cannot be achieved just with memoization". (BS lines 1682 to 1688, 1726 to 1728)
- Not read: self-adjusting computation's own bounds (BS section 7.2 only names them).

**1.10 Start-up paid once.** A persistent worker is a long-running process that takes a sequence of requests; it
"decreases start-up overhead, allows more JIT compilation, and enables caching of for example the abstract syntax
trees". (BW lines 39 to 58) Law (derived here): k requests cost one start-up plus k services in place of k of each.
- Cannot: be trusted to forget. "The tool may still leak information between requests internally, for instance
  through a cache"; a worker is a weaker sandbox than a fresh process. (BW lines 244 to 264)
- More workers are not better without limit: each pays its own cold start and holds memory; for an incremental build
  "the benefit of multiple worker instances is even smaller". (BW lines 94 to 113)

**1.11 What three toolchains already hold** (facts of the tools, fetched 2026-12-11). Go caches build outputs and
"also caches successful package test results"; the build cache "correctly accounts for changes to Go source files,
compilers, compiler options", and not for C libraries. Its `-overlay` flag makes a build "run as if the disk file
path exists with the contents given by the backing file paths", with the limit that "overlays will not appear when
binaries and tests are run through go run and go test". (GO lines 213 to 226, 2373 to 2394) Vitest's `related` runs
"only tests that cover a list of source files. Works with static imports ... but not the dynamic ones". (VT lines 60
to 70) pytest-testmon "selects and re-executes only tests affected by recent changes" from a recorded database. (TM)

---

## 2. Choosing which tests to run again

**2.1 The problem, and the classes of test.** Given a program, its changed version and a test suite, find the subset
with which to test the changed version. Tests of the old suite are reusable (they execute only unchanged parts: "it
is unnecessary to execute these"), retestable (they execute changed parts) or obsolete: "their input/output relation
is no longer correct due to changes in specifications", or they no longer test what they were made for. Two further
classes are tests that do not exist yet: for new structure and for new specification. (YH lines 194 to 197, 225 to
252; PY slide 29)
- Corrective against progressive. Corrective regression testing changes no specification, so old tests keep their
  expected outputs. Progressive regression testing changes the specification. The literature on selection "is largely
  concerned with corrective regression testing only". (YH lines 217 to 223, 262 to 267)
- Cannot: tell, by selection alone, a faulty change from a test made obsolete by the change. That needs "an
  effective procedure for determining ... whether t is obsolete". (YH lines 708 to 709)

**2.2 Safe selection, and its three assumptions.** A test is modification-traversing if it executes new or changed
code, or formerly executed deleted code. If (i) every test passed on the old version, (ii) obsolete tests can be
identified, and (iii) "all factors that might influence the output ... except for the code ... are kept constant"
(controlled regression testing), then the fault-revealing tests are among the modification-traversing ones. Selecting
all of those is "safe": "A safe RTS technique is not safe from all possible faults; however ... if there exists a
modification-traversing test case in the test suite, it will definitely be selected." (YH lines 698 to 751)
- The teaching form: "A test case can't find a fault in code it doesn't execute." (PY slide 31)
- Cannot: hold where (iii) fails: "non-determinism in programs and time dependencies are also difficult to control".
  (YH lines 742 to 745) A selection by what a test is "for" carries no such guarantee: "A test case that isn't 'for'
  changed or added feature X might find a bug in feature X anyway." (PY slide 33)

**2.3 The families, each with what it cannot see.** (YH section 4)
- A matrix of which test runs which segment: cannot follow a change of control flow without running every test
  again. (lines 811 to 815)
- Data-flow pairs: blind to a change that alters no definition or use, such as a new call with no parameters.
  (lines 833 to 838)
- Slices: precise, and incomplete for an added statement that uses no variable. (lines 949 to 961)
- A walk over the two versions' graphs: general; without data dependence it selects tests that cannot change their
  output. (lines 995 to 1006, 1024)
- Entities executed by each test (functions, types, variables), recorded by monitoring: safe if every use can be
  seen in the source; not with unbounded pointer arithmetic. (lines 1142 to 1160)
- A firewall around changed modules: safe and coarse; it selects tests that are not modification-traversing.
  (lines 1187 to 1191)
- A technique that ignores deleted statements or new paths is not safe. (lines 1111 to 1113, 1133 to 1138)

**2.4 Granularity, and the whole cost.** Selection has three phases: analysis (choose), execution (run), collection
(record for next time). The measure is "the end-to-end time that the developer observes", not the number of tests
selected. (EK lines 72 to 87)
- Dependences recorded per test as files with checksums: the analysis "checks if the checksums of all used files are
  still the same"; no comparison of two versions is needed; a new test with no record is selected; a file "attempted
  to be accessed but did not exist" is recorded too. Non-code files count: with classes alone the selection "is not
  safe". (EK lines 152 to 170, 190 to 193, 252 to 257)
- **Counterexample (finer is not safer or faster).** Intersecting changed methods with executed methods is unsafe:
  a new method that overrides one the test called changes the test's outcome although the test never executed the new
  method. To be safe at the level of methods a technique must collect more and compare the two versions, which costs
  more than the tests it saves: the paper's fine-grained tool is on average slower than running everything.
  (EK lines 162 to 190, 594 to 602, 635 to 655)
- **Counterexample (short suites).** Where the whole suite is short, selection can cost more than it saves: its own
  phases are a fixed cost. (EK lines 517 to 534)
- Cannot: see a dependence a test did not exercise in the recorded run: "if a dependency changes for another run
  that was not observed, the test will not be selected". (EK lines 694 to 696 and the lines before)
- Running tests side by side and selecting them are independent of each other. (EK lines 637 to 652)

**2.5 Selection against order.** Prioritised rotation "executes all test cases, eventually", some sooner. (PY slide
34) Order changes when a failure is seen, not the work of a pass.

---

## 3. Checking a stream of changes

**3.1 Two stages.** Before a change is taken in: "only fast, reliable" tests. After: everything, asynchronously.
The saving exists "if tests pass far more frequently than they fail"; the price is that what slips by must be found
and undone, which needs a way to find the culprit and a rollback. (G23 lines 134 to 152, 292 to 316)
- Law (the record's c1-0311, Dorfman, quoted there): testing k items together and one by one only when the pool
  fails costs 1/k + 1 - (1 - p)^k tests an item; it pays only for a small failure rate p.
- Cannot: give the author of a change the failure while the change is still in hand; a later failure costs more to
  trace. (G23 lines 43 to 58)

**3.2 Changes that pass alone and fail together.** "It is possible for two changes that touch completely different
files to cause a test to fail": a mid-air collision. A smaller system avoids it "by serializing submits so that there
is no difference between what is about to enter and what just did". (G23 line 140) The record's c1-0324 holds the
same principle as a queue that tests each change on top of those ahead of it.
- So a verdict belongs to a state of the whole, not to a change taken alone.

**3.3 Batches and culprits.** When every change cannot be tested alone, related changes are tested together; a
failing batch is split into single changes, or searched by halving. A batch "can obscure which change in the batch
caused a test to break". (G23 lines 306 to 308)

**3.4 Which tests, at scale.** "An analysis of the downstream dependency graph for every change": the tests
downstream of the change, the "minimal set to be sure the change is safe". (G23 lines 320 to 322) This is 1.2 applied
to tests.

**3.5 Hermetic tests.** A test whose environment is self-contained gives the same result for the same code; only
such tests are fit for the stage before. A flaky test costs like a broken one. (G23 lines 228 to 244)

---

## 4. A copy that is not copied

**4.1 Copy on write.** Do not copy at the start; share, mark the shared pages read-only, and copy one page when
somebody writes it. A count of references says when a page may be freed. The copy at the start "is often largely
wasted". (CW)
- For files: a clone shares the storage of two files; "if a file write should occur to a shared region, the
  filesystem must ensure that the changes remain private to the file being written"; clones are atomic. (FC) On ReFS a
  clone is "a low-cost metadata operation rather than reading from and writing to file data". (RF)
- Law (derived here from the three): a clone costs in proportion to the number of files and extents, not their
  bytes; a later write costs the blocks written.
- Cannot: cross a file system: "both files must reside within the same filesystem"; the file system must support it
  (the manual names XFS and Btrfs; ReFS on Windows; "the source and destination files must be on the same ReFS
  volume"). (FC; RF) Where there is none, a tool's own overlay (1.11) gives a build its changed files with no copy,
  within the tool's limits.

---

## 5. Derived here

**5.1 A job's checks are a build.** Take the changed places as inputs, and as tasks: the type check of each place,
and each test. A test's dependences are the places it reaches. By 1.2 a minimal system runs each test once for each
state of the places it reaches that has to be judged. A check made place by place, where a test reached by k changed
places runs once for each of them and again for each of their tries, is the busy build of 1.2's counterexample.

**5.2 A test that reaches several changed places has no verdict for one of them alone.** A job that changes
behaviour is progressive (2.1): a test that reaches a changed place may be obsolete until the test itself, or another
place it reaches, has been changed too. Run on a state in which only one of those places is new, its failure does not
say which is at fault (3.2), and assumption (ii) of 2.2 is not met. Its first meaningful run is on a state that holds
every changed place it reaches.

**5.3 The floor.** Slot work cannot go below one type check for every version of a place that is written, plus one
run of every test that reaches a changed place on the final state (2.2: none of them may be skipped safely). With c
slots the time is at least the larger of that work over c and the longest single test (the scheduling bound in
`MECHANISMS-PERFORMANCE-MODELS.md` 3.2). Below it lies only unsafe selection.

---

## 6. What the record's earlier work on the check (the c1 series) held, and what it left out

It held the queueing side: where a shared check saturates, c (S + Z)/S workers; that shortening the run comes first;
Dorfman's law for batches; testing ahead on the success path. It treated the check as a server with one service time
S and each change as complete in itself. It did not open the check: that tests are tasks with their own inputs and
are owed one run per state (1.2, 5.1); early cutoff at an interface (1.5); kept verdicts (1.4); start-up paid once
(1.10); that parts of one change cannot be judged apart (5.2); copies (4.1). Its sources were result papers; the
framework of 1.3 and 1.4 and the assumptions of 2.2 were not in it.

## 7. What the material read does not cover

Bounds of self-adjusting computation; the survey's sections on minimisation and prioritisation (not read); how often
real suites break assumption (iii) of 2.2; the cost of remote execution for one person's machine; chapter 22 of the
Google book (large changes; fetched, not read); the paper EK's related work; any law for how a model's failures
depend on the state its change is tested on, which is a measurement, not a text.
