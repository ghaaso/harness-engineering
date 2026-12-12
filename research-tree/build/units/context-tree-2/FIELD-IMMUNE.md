# Field file: the adaptive immune repertoire, from the full reading (field session C, 2026-12-02)

Session c5c86ffa, Fable, kind analyse. This file replaces the first refuter's version, written from passages and kept
beside it as `FIELD-IMMUNE.passages.md`. Entries IM1 to IM9 keep the subjects they had there, so the references in
`REFUTATION.md` (B6) still point at the right entry; IM10 to IM15 are new. Organising principles only. Nothing was
built, run or measured.

## 1. What was read, and how the sources stand against his scope rule

All of it read by me, in full unless the last column says otherwise.

| mark | text | kind (rule 1) | read |
|---|---|---|---|
| KA | Kaiser, Microbiology, unit 6: six pages (clonal selection; generation of diversity; the steps of an adaptive response; helper T cells; B cells; the memory response). On this PC under `...\kit-arch-2026-12-01\E\immune-kaiser*` | undergraduate textbook | whole |
| AMW | Altan-Bonnet, Mora, Walczak 2020, "Quantitative immunology for physicists" (`immune-altan-bonnet-2019`) | a long tutorial written to teach the field to physicists | the sections the helper kept (I; II.D; III.A, III.B; VI.A, B, C, F, G; VII opening and C; VIII opening, A, B, C), and, **added by me from the PDF,** III.C, VI.D, VI.E, VIII.D, IX and X. Not read: II.A to C (binding rates), IV (signalling between cells), V (cell fate), VII.A, B, D, the glossary and the methods appendix |
| MBMW | Mayer, Balasubramanian, Mora, Walczak 2015, "How a well-adapted immune system is organized" (`immune-mayer-2015`) | a paper with a model | sections I to III whole; the appendices are not on disk |
| XH | Xing and Hogquist 2012, "T-cell tolerance: central and peripheral" (`immune-hogquist-tolerance-2012`) | review | whole |
| GC | "Compartments and connections within the germinal center", 2021 (`immune-gc-compartments`) | short review | whole, **from my own re-extraction** (`text-full.txt`, 21.5 KB). The helper's `text.txt` (7.5 KB) had lost the start of every paragraph, about two thirds of the text |
| BE | **new:** Brown and Essigmann 2021, "Original antigenic sin: the downside of immunological memory ..." (`immune-oas-review-pmc8546681`) | an opinion and hypothesis article, 20 KB; not teaching material by itself | whole |

**Scope test (rule 8).** His note needs: what an entry matches; the two errors and their prices; the rewriting of
entries that are hit; and how the error rate is set. The field has one text written to teach (AMW) and an
undergraduate textbook (KA); the rest are reviews and one paper. What remains short:
- **No standard immunology textbook chapter** on tolerance, the germinal centre or memory. Janeway's Immunobiology
  ("Immunological memory", "B-cell activation by armed helper T cells", "Self-tolerance and its loss") and Alberts'
  chapter on the adaptive immune system are on the NCBI Bookshelf, **behind a bot check; not got round; listed for
  the owner.**
- **Immunodominance is still not covered.** The one text I found that treats it at book level, Frank, "Immunology
  and Evolution of Infectious Disease" (its chapters "Specificity and cross-reactivity" and "Immunodominance within
  hosts", the second with a section on original antigenic sin), is on the same Bookshelf: listed for the owner. A
  single research paper on it was fetched, found to be a laboratory report, rejected and deleted. AMW in full has
  neither term.
- **Original antigenic sin** now has one short open article (BE). Its account of the phenomenon is given as settled
  and with examples; its application to its own subject is marked by its authors as hypothesis.

## 2. Mechanisms

**IM1. One entry answers for many keys, by counting; and likeness is not one number.**
Possible targets outnumber receptors (about 2 x 10^14 short peptides of one length against 10^12 cells in a human,
10^8 in a mouse), so "each [receptor] must be able to recognize more than one antigen", and each target is seen by
many receptors; a random pair binds with a chance near 10^-5. "[They] do not interact as [a] set of locks and keys."
The textbook says the same from its side: a receptor fits "more or less", "at least to some degree". *Cannot:* be
predicted ("there exists no good predictive model"); binding is not a sum over positions (25 to 35 % of the
variation is interaction between positions); and two pairs with the same binding strength can act differently,
because one bond holds longer under pull and the other shorter. *Place:* AMW II.D.1 to II.D.3, III.A.3; KA clonal
selection, B cells.

**IM2. The repertoire is an allocation of a fixed budget against priced misses; the best allocation is flatter than
the demand.**
The cost is the expected harm: for each target its probability times a harm that grows with the time until first
recognition; frequency and severity enter only as their product. "If more receptors recognize an antigen, there are
less to protect against other threats." The result: for harm that grows in proportion to waiting, the best share
for a target goes with the *square root* of its frequency; "steeper cost functions imply more flattened
distributions"; where late is as bad as never, targets below a cut-off get nothing. The system "will have more
receptors for rare antigens than expected from the frequency of encounters". The same reasoning for growth on a
hit: "it would seem beneficial not to expand clones that are already big, as the organism is already well
protected"; the best growth is less than exponential and has to be regulated by the size of what already answers.
*Rests on:* an estimate of what will come, steady while the repertoire adapts; a fixed total. *Place:* MBMW I,
II.A, table I; AMW VI.F, VII.C (the optimal expansion).

**IM3. With broad matching the best repertoire is a sparse tiling; and the width of a match is set by what must
never be matched.**
The optimum "concentrates all its resources on a few receptors, which together tile" the space; the kept types sit
about one matching-width apart and "repel each other", which "limits redundant protection"; coverage is even at
large scale and irregular in detail; two individuals in the same surroundings end with "similar coverages" from
"largely non-overlapping repertoires". Past a critical width cost rises, "since the receptor is unnecessarily
broadly reactive". Separately: if a new entry must match none of n forbidden items, the best chance of a match per
item is 1/n, 37 % of new entries survive the screen (seen: 25 to 45 %), and the least size of the repertoire grows
with n. The real repertoires are several thousand times larger than that least size, which the simple argument does
not explain. *Place:* MBMW II.B, figures 3, 4; AMW VI.A, figure 10.

**IM4. No planner is needed to reach that allocation.**
Entries that score a hit multiply, entries compete for the limited supply of targets, all die at a steady rate.
Competition "effectively enforc[es] an exclusion between similar receptors", and the population settles at the
optimum when the availability of a target falls with its coverage in the way the cost function dictates. *Rests
on:* hits that are observed; a death rate; that match between availability and cost. *Place:* MBMW II.C; AMW VII.C.

**IM5. Entries are tested when made, from both sides, with four outcomes; the test needs the forbidden set shown at
the gate; and it leaks.**
A new receptor that binds nothing of the body is left to die as useless (about 80 %); one that binds weakly is
kept; one that binds strongly is deleted, or turned into a suppressor of responses to that item, or its receptor is
made again ("receptor editing"), or it is switched off (50 to 80 % go at this step). Weak and strong signals are
"qualitatively different responses", not one scale with two thresholds. For the test to cover items made only in
one organ, special cells at the gate display "a large number of tissue-specific" items of the whole body; when that
display fails, many organs are attacked. The leak: each cell meets a small share of the forbidden items (hundreds
to a few thousand of 5 x 10^5 to 5 x 10^6), so the chance that nothing dangerous passes "quickly goes to 0". A
failed test against an item present everywhere is less dangerous than against an item of one organ, because the
first kind fails the "useful" test as well. *Place:* AMW VI.C; XH "Central tolerance", "Clonal deletion", "Thymic
APCs", "Clonal diversion"; KA diversity, steps ("Immune regulation").

**IM6. So further guards act at the moment of use; a match without confirmation counts against the entry.**
(a) *A second signal.* A cell that matches but gets no second signal from the presenting cell is not merely left
idle; it enters "a state of long-term hyporesponsiveness". (b) *Two kinds of entry must agree.* A B cell answers a
protein target only with help from a T cell that recognises the same target; where no T cell does, the B cell is
removed. (c) *A quorum.* A response needs "a minimal number t" of independent receptors on the same target; own and
foreign differ in the count of responders, and can be told apart when (receptor types) x (binding chance) x (share
screened)^2 is well above 1, which the text's numbers "barely" satisfy, with t near 10^4. (d) *Suppressors* picked
for stronger binding to the body's own. (e) *Deletion on constant stimulation:* a cell stimulated again and again
by something always present is killed. *Place:* XH "Peripheral tolerance", "Anergy", "Peripheral deletion"; KA
steps, helper T cells, B cells; AMW VI.C.

**IM7. Entries that hit are copied, the copies changed and selected, in rounds; it is done on copies and in a
closed place, and it has known failures.**
On a hit with help, the cell first divides without change for about a week, to about 1,500 cells. Then rounds:
select, divide, mutate, select. The three acts are kept in separate places and states, mutation never together
with division, "to mitigate" the risk, since the mutating machinery damages the cell's own material (the site is
the origin of several cancers). The number of divisions a cell is granted follows the strength of the help it won.
Two checks a round: does the changed receptor still work at all, then how well it binds against the others. A
round takes four to six hours, the whole two to three weeks; about 90 % go round again; binding improves about a
thousand-fold; the mutation rate there is 10^3 to 10^4 times the normal. Selection against the body's own "appears
to have primacy over selection for affinity". The products are of two kinds: the best binders become producers
now; "low-affinity" clones with weak help become the memory. *Failures and limits:* selection has to be middling
("too stringent ... will kill all cells, while too lenient ... will fill the [site] with existing cells"); most
changes "do not ... improve antigen binding"; a site "is binary: either it produces many high-affinity cells, or
it fails"; several good changes arising together slow each other down; and 3 of 5 strongly selected lines in one
study bound neither the target nor its carrier ("bystander"). Only one of the two receptor families is ever
rewritten. *Place:* AMW VIII opening, A, B, C, D; GC whole, chiefly "A new GC model" and "Selection in the LZ";
KA diversity, B cells; BE "What makes ... different".

**IM8. The order of presentation decides whether a broad entry can be learned.**
Three variants at once: no broad binders ("frustration"); one after another: broad binders in 69 % of simulated
runs, because the entry can "focus on the only non-moving part of the target". *Place:* AMW VIII.C.

**IM9. Two routes to a response: rewrite an old entry or recruit a fresh one.**
Long exposure to little of the target favours heavily rewritten entries; short exposure to much favours fresh
ones; 7 % of responders to a booster carried no change at all; with age the system leans on its memory. *Place:*
AMW VIII.C.

**IM10. At one receptor the decision is taken on how long a match lasts, by a chain of steps that resets, with a
brake that scales with the crowd.**
A match has to survive N steps; any release sets the chain back to zero. A two-fold difference in holding time
becomes up to 2^N in output (N up to 20: about 10^6). The price is fuel, speed and sensitivity, and the plain
chain is "overwhelmed by a large quantity" of weak matchers. The repair: the first step of every match, weak or
strong, raises an inhibitor in proportion to the number of matches, so the output for weak matchers stays "flat"
whatever their number: "a single agonist ligand can trigger ... while a large number (> 10^5) of non-agonist ligands
cannot", and two steps can be enough. The three demands, "speed, sensitivity and specificity", are "hard to achieve
all at once". *Place:* AMW III.A.1, III.A.2, figure 3; III.C.

**IM11. Memory: a second answer is faster, larger and longer; it is kept alive by a kept sample of the target; and
not every kind of target gets one.**
First response peaks at 5 to 10 days, second at 1 to 3. Memory cells "replicate ... periodically when they are
exposed to persisting [target] remaining on the surface of" special cells that hold samples. Targets that are plain
repeats and need no T help get a limited response and "no ... memory". *Place:* KA memory, B cells.

**IM12. The price of memory: an old entry beats a fresh one for a target that is like but not the same.**
Memory cells "activate at lower signaling thresholds", so fresh cells "stand little chance of competing", even when
they fit a different part of the target. If the old entry's answer is useless for the new target, "not only can
the memory response be ineffective, it can ... attenuate the response of newly activated" cells that would have
been right; in the article's worst case, "so long as the [shared part] is present", the right answer is "unlikely
to develop". Examples given as observed: people given a vaccine of four components and later one of nine answered
poorly to the five new ones; a first childhood strain of influenza protects against related strains and not
against distant ones. A variant view puts the weight on repeated exposure, not on the first. The article names the
rounds of IM7 as the cause: without them "[it] would not exist". *Place:* BE whole; AMW VIII.C on age.

**IM13. Sizes of clones are heavy-tailed, and a null model of how entries arise tells chance from cause.**
Clone sizes follow a power law, the tail mostly memory; estimates of how many kinds exist are "susceptible to huge
errors". Most entries shared between two individuals are shared by chance, because they are cheap to make; an entry
found more often than its chance of being made predicts is there for a reason. *Place:* AMW VI.B, VI.D, VI.E.

**IM14. Entries are generated blindly, not stored as a list; the knowledge is in the screens and in what survives.**
Storing every receptor in the genome "would make it impossible"; a random joining process makes them, alike in its
statistics from one individual to the next. Generate, screen (IM5), multiply what hits (IM4, IM7). *Place:* AMW
VI.B; KA diversity.

**IM15. The target changes to escape; much of the design is a hedge against that.**
Viruses are fittest against the answers of the recent past and less fit against those of the future; entries aimed
at what the target cannot change are hard to make and come late. *Place:* AMW VIII.D.2, IX.

## 3. His note, point by point

His words: "Each receptor is a posting for a shape. Cross-reactivity is a false positive, and it has a price:
autoimmunity. Missing a pathogen is the false negative, also priced. Affinity maturation edits the hot postings in
place. Steal: an approximate index whose false-positive rate is a cost you set, not a constant you pick at build
time, with local rewrites only on the keys that keep getting hit."

| his point | the texts say for it | the texts say against it or qualify it | the texts do not say |
|---|---|---|---|
| Each receptor is a posting for a shape | One receptor per cell, each fitting a neighbourhood of targets (IM1, IM14) | Many to many, "not ... locks and keys"; the "shape space" is a picture with no working model behind it; likeness is not additive and not one number (IM1) | A measure of likeness one could compute |
| Cross-reactivity is a false positive, priced by autoimmunity | An over-broad entry does cost (IM3) | Cross-reactivity is what makes coverage possible at all (IM1, IM3). The false positive the field fights is a match on a *forbidden* item, and it is met by layers: a test at making, a second signal, a second kind of entry, a quorum, suppressors, deletion (IM5, IM6, IM10). A second priced false positive fits his words better: an old entry firing on a new, similar target with a useless answer (IM12) | A price for autoimmunity in the cost model; MBMW leaves it out by its own statement |
| Missing a pathogen is the false negative, also priced | Stated as a cost: frequency times severity times delay (IM2) | Misses are built in: the screens cut holes (IM3, IM5), and a B cell cannot answer where no T cell agrees (IM6b) | |
| Affinity maturation edits the hot postings in place | Entries that hit are improved about a thousand-fold (IM7) | Not in place: on copies, in a closed site, with making, changing and choosing kept apart because the change machinery is dangerous; the first version is kept, and the weaker copies become the memory; only one family of entries is ever rewritten; "hot" means a hit *with* confirmation, not a count of hits; some of what is amplified never hit (IM7) | |
| A false-positive rate that is a cost you set, not a build-time constant | The allocation follows a stated cost (IM2); the breadth of a match follows the number of forbidden items (IM3); the decision at a receptor is a chain length and a brake that adjusts to the crowd while running (IM10); a quorum is a number (IM6c) | Most of these are set over evolutionary time, not while running; what does adjust while running is the brake (IM10), the switch-off after an unconfirmed match (IM6a) and the suppressors (IM6d); every setting is paid in speed and sensitivity (IM10); the quorum's condition is "barely" met (IM6c) | How the settings were reached |
| Local rewrites only on the keys that keep getting hit | Rewriting is local to the entries that hit, and memory favours them next time (IM7, IM11) | The best allocation gives the frequent *less* than its frequency, and large clones should grow less (IM2); favouring what was hit before blocks learning the new when the new resembles the old (IM12); fresh entries are still recruited (IM9); rewriting amplifies bystanders and stalls when good variants compete (IM7) | |

## 4. For sessions, this needs (questions for the designer; none is an answer)

- A statement of what will be asked for and what a late or missed answer costs (IM2), and whether the stored
  entries should then be allotted by frequency at all, given the square-root result.
- A measure of likeness with a width (IM1, IM3). The field has none it can compute; it works because binding is
  physics. For sessions this is the first missing feature.
- A set of things an entry must never fire on, shown at the place where entries are made (IM5), and a guard at use
  that needs a second, independent witness (IM6). What would count as "independent" between two notes written by
  one model is not obvious.
- A rule for a match that is not confirmed: the field switches the entry off (IM6a).
- If entries are improved by use: copies and a kept original, a separate place, selection of middling strength,
  and a check that the changed entry still works before it competes (IM7).
- A guard against the old entry that wins by being old (IM12): the field has none, and names it as the price.
- The critical differences to state (METHOD 2.2): (1) the field's target fights back (IM15); a codebase does not.
  The field's diversity is partly a hedge against that. (2) A hit is observed there by physics; a session's use of
  a note is not observed unless a program records it (REFUTATION A4). (3) Entries there are cheap, made by the
  billion and thrown away; a session's entries are written by a model at a price per token.

## 5. What these texts do not hold

Immunodominance; a textbook account of the germinal centre and of tolerance (bot check, section 1); the appendices
of MBMW, where its optimum is derived; AMW's sections on signalling between cells and on cell fate, which I did not
read; any price for autoimmunity set against the price of a miss in one cost function.
