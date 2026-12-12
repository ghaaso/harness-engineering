# Parts written apart that must fit: what each mechanism can and cannot do

Compiled 11 December 2026 by session a67e6484 (kind analyse, Fable) from teaching material it read itself, for the
brief `research-tree/build/briefs/KIT-ROUNDS-REDO-2026-12-11.md`. The lens is the owner's (CLAUDE.md rule 9): what a
mechanism can and cannot do, its law or bound with its conditions, and the counterexample. No "X beat Y". Marks:
[quoted] with source and place; [mine] this session's reasoning. The notes hold no choice for the kit; the hypothesis
does. The classical problem these notes are about is **integration**: parts developed apart against an interface,
and how, when and against what each is verified.

## Sources, and how far each was read

Texts under `C:/Users/User/Documents/projects/research-runs/kit-rounds-redo-2026-12-11/` (fetched here, each in its
own folder) or already on this PC under `.../kit-bottlenecks-2026-12-11/`. Line numbers are those of the `.txt` copies.

| short | source | address | bytes (file; text) | read |
|---|---|---|---|---|
| **PY21** | Pezzè and Young, "Software Testing and Analysis", the authors' slide deck for chapter 21, "Integration and Component-based Software Testing" | ix.cs.uoregon.edu/~michal/book/slides/pdf/PezzeYoung-Ch21-integration.pdf | 301,802; 26,221 | whole (40 slides) |
| **PY17** | the same, deck for chapter 17, "Test Execution" (scaffolding, drivers, stubs, oracles) | same site (on this PC: `F2/pezze-young/`) | 933,747; 6,373 | whole |
| **SG13** | "Software Engineering at Google", chapter 13, "Test Doubles" | abseil.io/resources/swe-book/html/ch13.html | 83,223; 54,423 | whole |
| **SG14** | the same, chapter 14, "Larger Testing" | abseil.io/resources/swe-book/html/ch14.html | 96,623; 64,355 | whole |
| **SG23** | the same, chapter 23, "Continuous Integration" | same site (on this PC: `F2/swe-google/ch23.txt`) | 80,267; 60,958 | whole |
| **MT3** | MIT 6.031, reading 3, "Testing" | web.mit.edu/6.031/www/sp22/classes/03-testing/ | 189,366; 63,075 | whole |
| **NA52, NA63** | NASA Systems Engineering Handbook, sections 5.2 "Product Integration" and 6.3 "Interface Management" | nasa.gov/reference/5-2-product-integration/ ; .../6-3-interface-management/ | 285,751; 279,630 | both sections whole (text lines 639 to 756; 645 to 733) |
| **WI15** | Wirth, "Compiler Construction", chapter 15, "Modules and Separate Compilation" | (on this PC: `F4/wirth-cc/cc2.txt`, lines 2712 to 3148) | 318,294 (book) | chapter whole |
| **ME** | Meyer, "Applying 'Design by Contract'", IEEE Computer, October 1992 | se.inf.ethz.ch/~meyer/publications/computer/contract.pdf | 2,026,223; 63,227 | whole (a teaching paper; the scanned columns are jumbled in places) |
| S6, S10 | MIT 6.031 readings 6 and 10, through this repository's `MECHANISMS-CODE-POSITIONS.md` sections 1.1 to 1.4 | | | the notes' entries, not the texts again |

Not reachable: Parnas, "Designing Software for Ease of Extension and Contraction" (the "uses" relation; four class
mirrors answered with an error page or not at all); Cardelli, "Program Fragments, Linking, and Modularization" (host
did not answer). Not fetched: the textbook chapters 21 and 17 themselves (free, behind a form that asks for personal
details, which was not filled in; the authors' decks were read instead); the handbook's expanded guidance 5.2.2 and
6.3.2. Fetched and unread: none.

**Why the scope fits.** The task has four parts: what must be fixed before parts are written apart (S6, S10, ME, WI15,
NA63); what each kind of check can see and against what (PY21, PY17, SG13, SG14, MT3); in what order parts are joined
and what a join finds when (PY21, NA52, SG23); what is done when a misfit is caught and when the interface itself is
wrong (SG23, ME, NA63, MT3). Software, systems engineering and compiler construction each treat the same problem;
together they are wider than one pipeline of model requests. What is thin is in section 9.

---

## 1. The words

**1.1 Levels of test.** Module test is judged against the module's interface, integration test against "interface
specs, module breakdown", system test against the requirements; they look for faults in modules, in "interactions,
compatibility", and in system functionality [quoted, PY21 slide 3].

**1.2 Scaffolding.** A *driver* is "a 'main' program for running a test"; a *stub* is a "substitute for called
functions/methods/objects"; a *harness* substitutes "for other parts of the deployed environment"; all are "code
produced to support development activities", "not part of the product" [quoted, PY17 slides 6, 7].

**1.3 Test double, fidelity.** A test double "can stand in for a real implementation in a test"; *fidelity* is "how
closely the behavior of a test double resembles the behavior of the real implementation" [quoted, SG13 lines 14, 39].
Kinds: a *fake* ("a lightweight implementation of an API that behaves similar to the real implementation"), a *stub*
(a function given hard-coded return values), *interaction testing* (checking how a function is called without calling
it) [SG13 lines 185, 207, 230].

**1.4 Contract.** Preconditions are what "any call must satisfy if it is to be correct", postconditions what is
"ensured in return" [quoted, ME line 103]; the typed part of a contract is checked by a compiler, the rest "depends
on human beings" (S6, through the positions notes 1.2).

**1.5 Separate compilation.** Compiling modules apart "with type consistency checks across module boundaries", as
against *independent* compilation, where type information about imports is not available [quoted, WI15 lines 2806
to 2813].

---

## 2. What must be fixed before parts are written apart

**2.1 A constant interface lets the parts proceed alone.** The module concept "allows development of individual
modules separately under the assumption of constant interfaces of their imports"; "once agreement is reached about
the partitioning of a system into modules and about their interfaces, the team members can proceed independently"
[quoted, WI15 lines 2781 to 2791].
- Condition: the interface stays constant, or its change is known to every client (3.2).
- Cannot: be kept constant in practice: "later changes in the specification of interfaces are avoidable only rarely"
  [quoted, WI15 lines 2791 to 2792]. A design that fixes interfaces first needs a path for changing them (section 7).

**2.2 The interface is more than signatures.** "Interface includes everything that must be known to use the
component: more than just method signatures, exceptions, etc" [quoted, PY21 slide 35]. Integration faults are
"often traceable to incomplete or misunderstood interface specifications" [quoted, PY21 slide 40]. Their kinds
[PY21 slide 5]: inconsistent interpretation of parameters or values; violations of value domains, capacity or size
limits; side effects on parameters or resources; omitted or misunderstood functionality; nonfunctional properties;
dynamic mismatches.
- Counterexample (PY21 slides 6 to 8): a function clears a pointer to a structure "defined and created elsewhere";
  no line of it is wrong alone; the server leaks memory; "almost impossible to find with unit testing".
- Counterexample from the other side: none of the six kinds is a wrong type. A language with checked types removes
  the kind the list does not even name (section 3).

**2.3 A contract assigns each condition to one party, and with it the blame.** "A precondition violation indicates
a bug in the client (caller) ... A postcondition violation is a bug in the supplier (routine)" [quoted, ME lines 237
to 251]. "Either the condition is part of the precondition and must be guaranteed by the client, or it is not stated
in the precondition and must be handled by the supplier" [quoted, ME line 305].
- Can: tell whose fault a failure at a border is, without reading either body.
- Cannot: do so where the contract is not written; then both sides check everything ("defensive programming") and
  the checks themselves become the complexity [ME lines 21 to 23].
- A changed version of a routine may ask less of its callers or promise more, never the reverse; otherwise callers
  written against the original are "fooled" [ME lines 554 to 577]. [mine] So a change that removes a promised
  behaviour is not a change behind the interface: every user of the promise, tests included (the positions notes
  1.3: tests are users too), is touched by it.

**2.4 Interfaces between parties are managed, not only written.** Interface management is "a process to assist in
controlling product development when efforts are divided among parties"; its tasks: define the interfaces, "ensure
interface compatibility at all defined interfaces", "strictly control all of the interface processes" [quoted, NA63
lines 645 to 656]. Its inputs include "interface change requests" [line 677].

---

## 3. Separate compilation: what a check against declarations alone guarantees

**3.1 The guarantee.** If every module is checked against the same declarations of what it imports, type
consistency holds "across module boundaries" without any module seeing another's body [WI15 lines 2806 to 2819].
"If an interface remains unchanged, a module's implementation can be improved (and corrected) without needing to
adapt and recompile the module's clients" [quoted, lines 2783 to 2786].
- Bound, stated by the author: this covers "the declarations of types and variables, and ... the signatures of
  procedures, and only implicitly ... their semantics": "exported procedures must in their semantics not have
  altered, because compilers could not detect such changes reliably" [quoted, WI15 lines 3025 to 3028].
- Cannot: say anything in a language without declared types, or about a name resolved at run time.

**3.2 Configuration consistency: the key.** A client checked against one version of an interface and bound with
another "almost certainly leads to disaster when the inconsistent parts are bound and executed", and "this fact ...
cannot be determined by a compilation" of the client alone [quoted, WI15 lines 3090 to 3094]. The cure: every
interface file carries "a unique key"; clients record the key they were compiled against; a mismatch is found by the
compiler or, at the latest, "upon loading and binding the module configuration ... before execution is attempted.
This is absolutely essential" [quoted, lines 3098, 3125 to 3130]. "Unless this guarantee is provided, the entire
notion of modules and separate compilation is perhaps enticing, but hardly a useful tool" [quoted, lines 3101 to
3102]. A key computed from the interface's own content (a fingerprint) is the same for the same text, so an
interface changed and changed back invalidates nobody [lines 3145 to 3148].
- Can: name, without running anything, every part that was made against a declaration no longer in force.
- Cannot: tell whether a stale part would still happen to work; it refuses it.
- Counterexample (WI15 figure 15.9): B was compiled when A.Q took two parameters, C after it took three; each is
  right alone; bound together they are inconsistent, and only the keys show it.

---

## 4. The order in which parts are joined, and what each order finds when

**4.1 All at once ("big bang").** "Test only after integrating all modules": it "does not require scaffolding ...
the only excuse, and a bad one"; "minimum observability, diagnosability, efficacy, feedback"; "high cost of repair",
since the cost of repairing a fault "rises as a function of time between error and repair" [quoted, PY21 slide 13].
MT3: "If all you have are integration tests, then when a test fails, you have to hunt for the bug. It might be
anywhere in the program" [quoted, lines 1238 to 1239].
- Counterexample: for a handful of parts with a compiler between them, one join is the cheapest; the texts' case is
  many parts and behaviour.

**4.2 Bottom-up, in the order of use.** "Starting at the leaves of the 'uses' hierarchy, we never need stubs ... but
we must construct drivers for each module (as in unit testing)" [quoted, PY21 slides 19, 20]. In systems
engineering: "the optimal sequence of assembly is built from the bottom up ... each of which should be checked prior
to fitting it into the next higher assembly" [quoted, NA52 lines 706 to 707]; received parts are confirmed validated,
"including interface requirements", before assembly [lines 715 to 718]. Meyer's method builds "successive clusters
of classes in a bottom-up order" [ME line 387].
- Can: run every test against real parts only; a failure at a step points at what that step added.
- Cannot: show the top of the system working until the end; and it needs the parts in an order, so the longest
  chain of use sets how many steps follow one another.
- Where code already has tests, the tests are the drivers [mine, on PY21 slide 20 and PY17 slide 7].

**4.3 Top-down.** From the top level "toward the bottom", with "stubs of called or used modules at each step"; "as
modules replace stubs, more functionality is testable" [quoted, PY21 slides 15 to 17].
- Cannot: test, through a stub, anything that needs the stubbed part's answer (section 5).

**4.4 Mixed and by function.** Sandwich (from both ends, "fewer drivers and stubs", "complex to plan"); thread ("a
portion of several modules that together provide a user-visible program feature"); critical modules first:
integration "as a risk-reduction activity, designed to deliver any bad news as early as possible" [quoted, PY21
slides 25 to 30]. "Reducing risk: trial integration early" [slide 38].

**4.5 The plan of joining is part of the build plan.** The "integration test plan drives and is driven by the
project build plan"; "order construction, integration, and testing to reduce cost or risk" [quoted, PY21 slides 12,
40]. The alternative is named: "I implemented module A, but I didn't test it thoroughly yet. It will be tested along
with module B when that's ready" means "I didn't think about the best order to build and test" [slides 10, 11].

**4.6 What unit checking and joining each owe the other.** "Integration testing can never compensate for inadequate
unit testing"; "if module faults are revealed in integration testing, they signal inadequate unit testing. If
integration faults occur in interfaces between correctly implemented modules, the errors can be traced to module
breakdown and interface specifications" [quoted, PY21 slide 4]. So a failure at a join is sorted first: a part's
own fault, or the interface's.

---

## 5. What a check against a stand-in can and cannot see

**5.1 A test through a double tests the double's behaviour as much as the part's.** "If the behavior of a test
double significantly differs from the real implementation, tests that use the test double likely wouldn't provide
much value"; unit tests with doubles "often need to be supplemented by larger-scope tests that exercise the real
implementation" [quoted, SG13 lines 39 to 42]. With stubbing "there is no way to ensure the function being stubbed
behaves like the real implementation" [quoted, lines 497 to 503].
- Law [quoted, SG14 lines 187 to 189]: with doubles of lower fidelity "the chance of bugs when putting it all
  together is exponential in N", the number of doubled parts; its example: two doubles each 10 % accurate give a
  99 % chance of a bug.
- Can: test the paths of the part that do not depend on what the doubled thing answers (SG13's expired-card test,
  lines 90 to 98).
- Cannot: test a path that needs the answer, unless someone who knows the real behaviour wrote it into the double.

**5.2 Who can write a faithful double.** "The team that owns the real implementation should write and maintain a
fake" [quoted, SG13 line 407]; the engineer who mocks a peer "usually did not write the thing being mocked and can
be misinformed about its actual behavior" [quoted, SG14 lines 58 to 60]; and "mocks become stale" [line 62].
- [mine] For a part that is being written at the same moment, nobody yet knows its behaviour beyond its contract:
  a faithful double of it cannot exist before it does. What can exist is its declaration.

**5.3 A double that cannot answer should fail fast, and that failure is about the double.** "It is best to have the
fake fail fast in this case; for example, raise an error if an unsupported code path is executed. This failure
communicates to the engineer that the fake is not appropriate in this situation" [quoted, SG13 lines 438 to 439].
- [mine] So a crash inside a stand-in is a message about the test's surroundings, never a verdict on the part under
  test. SG23 puts the same in general: "If it isn't actually violating the invariants of the [system under test],
  it shouldn't be a test failure" [quoted, line 91].

**5.4 Real parts are preferred, and their cost is the reason for doubles.** "A real implementation is preferred if
it is fast, deterministic, and has simple dependencies"; "prefer realism over isolation"; with real parts a bug in a
dependency fails the dependent's tests, "this is good" [quoted, SG13 lines 264 to 278, 304].
- Counterexample: isolation is what tells whose fault a failure is: "When a unit test for a module fails, you can be
  more confident that the bug is found in that module"; a test of a caller "is testing ... also all the functions
  called"; "if the test fails, the bug might be in any of those functions" [quoted, MT3 lines 1235, 1294 to 1297].
  Realism and blame pull apart; the order of 4.2 is what gives both (the parts below are already checked).

**5.5 A correct test accepts every legal implementation.** "A correct test suite is a legal client of the
specification, and it accepts all legal implementations of the spec without complaint" [quoted, MT3 lines 270 to
272]. A test that pins more than the contract breaks under a legal change (the positions notes 1.3).

**5.6 Pairwise joins instead of one large one.** "Create multiple smaller pairwise integration tests that represent
the overall scenario" ("chained tests") [quoted, SG14 lines 198 to 199]. Contract tests: the same tests run
against the double and the real thing [SG13 lines 446 to 447; SG14 lines 310 to 313].

---

## 6. Joining at a line that is kept good

**6.1 Small joins, often, each verified.** Each integration "is verified by an automated build (including test) to
detect integration errors as quickly as possible" [quoted, SG23 line 6]. The cost of a fault grows with how late it
is caught, because someone else must sort it and the author must recollect it [lines 21 to 26].

**6.2 A verified state to stand on.** The build keeps "green head, or the latest change the [build] has verified";
work is synced "against green head to work with a stable environment" [quoted, SG23 line 46].

**6.3 Two changes that are each fine can fail together.** "It is possible for two changes that touch completely
different files to cause a test to fail. We call this a mid-air collision"; smaller projects "can avoid this problem
by serializing submits so that there is no difference between what is about to enter and what just did" [quoted,
SG23 line 65]. This repository's record of human teams (quoted figures, not read again here): of all merges about
1 % failed to build and 6 % failed tests in one study; of clean merges 2.1 to 14.7 % failed to build and of correct
builds 5.6 to 35 % failed tests in another (library records x06-0356, x06-0360, r57-0305).
- Cannot: be found by checking each change alone against the old state, whatever the checks.

**6.4 Finding the culprit, then undoing it.** A failing batch is split "into individual changes" and re-run, or
searched by halves [SG23 lines 145 to 146]. "Rolling a change back is often the fastest and safest route ... because
it quickly restores the system to a known good state"; "tests give us confidence to change, rollbacks give us
confidence to undo" [quoted, lines 149 to 150].
- Condition for splitting: the state without the suspect half must itself be valid, or no half can be told apart
  [mine; the kit's own split met this with stand-ins in its base].

**6.5 Feedback has to be actionable.** A failing larger test should "have a message that clearly identifies what the
failure is" and "minimize the effort necessary to identify the root cause" [quoted, SG14 lines 747 to 757].

---

## 7. When the interface itself is wrong

**7.1 Expect it and loop on it.** "The specification can be incorrect, incomplete, ambiguous, or missing corner
cases"; the steps are specification, tests, implementation, "prepared to go back and revise your work in previous
steps"; writing tests uncovers problems "before you've wasted time working on an implementation of a buggy spec"
[quoted, MT3 lines 1409 to 1423].

**7.2 A change to an interface is a request with an owner and an impact.** After a baseline, a change goes through
"evaluate the impact of the proposed change", approval "from all sides", and an update of the documents; "changing
interface requirements late ... is more likely to have a significant impact" [quoted, NA63 lines 728 to 730].

**7.3 When a part cannot keep its contract.** A failure is "when an execution of a routine cannot fulfill the
routine's contract". Three responses "make sense": another strategy after putting things "back into a consistent
state" (resumption); give up and "report failure to the caller" (organized panic); or a false alarm. What is ruled
out is returning as if all were well, "fooling the caller" [quoted, ME lines 655 to 679].
- [mine] Read for parts: a part that cannot be made under its contract reports to whoever holds the contract; it is
  never passed on silently in an older or emptier form.

---

## 8. The problem in one view [mine, each line from the entries named]

| what must fit | decided by a part alone? | the mechanism | its bound |
|---|---|---|---|
| names, types, signatures | yes, against shared declarations (3.1) | separate compilation | typed languages; says nothing of behaviour |
| that every bound part was made against the declarations in force | yes, without running (3.2) | keys | refuses stale parts, cannot excuse them |
| behaviour inside a part | yes, if its tests stay inside it (5.4) | unit tests | "necessary foundation" (4.6) |
| behaviour that runs through another part | no: needs the real part (4.2) or a faithful double (5.1, 5.2) | joining in the order of use; fakes by the owner | the longest chain of use; a double of a part not yet written cannot be faithful |
| promises no test or type holds | no | the written contract, read by a reviewer (2.2, 2.3) | "depends on human beings" |
| two changes each fine, wrong together | no (6.3) | every join verified on the joined state, one at a time | cost of a verification a join |

---

## 9. What is thin, and what the material does not cover

- The chapter on integration was read as its authors' slides, not as text: the arguments behind the bullets are
  missing. The "uses" relation's own source (Parnas) was not reachable; it appears here only as PY21 cites it.
- Nothing read gives a size for how often separately written parts misfit when the interface was fixed first; the
  record's figures (6.3) are for human teams merging branches with no interface fixed first.
- No text treats writers that hold nothing between requests, or code written by models. Every transfer to the kit is
  the hypothesis's and is marked there.
- Assume-guarantee reasoning and typed effects (how a behavioural promise could be made checkable) were not read;
  the positions recheck's addendum touches effects.
- Languages without declared types: 3.1 does not apply, and everything it carries moves to section 4 and 5.
