# Field file: the adaptive immune repertoire (refuter b4b0f003, 2026-12-02)

**Read by me, at passages** (texts under `research-tree/build/teaching/context-tree/`; `FETCH-C.md`): Altan-Bonnet,
Mora, Walczak 2020, "Quantitative immunology for physicists", sections II.D (receptor-antigen specificity), VI.C
(thymic selection and central tolerance), the opening of VIII and VIII.B, VIII.C (cycles of selection; broadly
neutralising antibodies) ("AMW"); Mayer, Balasubramanian, Mora, Walczak 2015, "How a well-adapted immune system is
organized", sections I, II.B and II.C ("MBMW"). **Not read:** the review of tolerance (Xing and Hogquist), the short
review of germinal centres, AMW's sections on antigen discrimination, repertoire sizes and population dynamics,
MBMW II.A, and the six undergraduate pages already on this PC. Not in any text fetched: immunodominance, original
antigenic sin. Organising principles only.

His words: each receptor is a posting for a shape; cross-reactivity is a false positive with a price; a missed
pathogen is a priced false negative; affinity maturation edits the hot postings in place; "an approximate index
whose false-positive rate is a cost you set".

## Mechanisms

**IM1. One entry must answer for many keys, by counting.** Possible targets outnumber receptors (about 2 x 10^14
peptides of one length against about 10^12 cells in a human and 10^8 in a mouse), so "each [receptor] must be able to
recognize more than one antigen", and each target is recognised by many receptors; a random pair binds with
probability about 10^-5. "Receptors do not interact as [a] set of locks and keys." *Rests on:* a notion of nearness
between target and receptor. *Cannot:* be predicted from sequence today ("there exists no good predictive model").
*Place:* AMW II.D.1.

**IM2. The repertoire is an allocation of a fixed budget against priced misses.** The cost is the expected harm:
for each target, its probability times a harm that grows with the time until first recognition. "If more receptors
recognize an antigen, there are less to protect against other threats." Danger is frequency times severity: "some
pathogens are rare but very virulent ... others may be common but not very virulent", and only the product enters.
*Rests on:* an estimate of what will come, steady over the time the repertoire adapts; a fixed total. *Place:* MBMW
I.

**IM3. With broad matching, the best repertoire is a sparse tiling, not a copy of the demand.** The optimum
"concentrates all its resources on a few receptors, which together tile" the space of targets; the kept types sit
about one matching-width apart and "repel each other", which "limits redundant protection"; coverage is even at
large scale and irregular in detail. Two individuals in the same surroundings end with "similar coverages" from
"largely non-overlapping repertoires". Past a critical width the cost rises, "since the receptor is unnecessarily
broadly reactive". *Place:* MBMW II.B.
*Without the field's words:* when one entry answers for a neighbourhood of keys, keep few entries, spaced by the
width of that neighbourhood, weighted toward dangerous regions; near-duplicates are waste.

**IM4. No planner is needed to reach that allocation.** Entries that score a hit multiply, entries compete for the
limited supply of targets, all die at a steady rate. Competition "effectively enforc[es] an exclusion between
similar receptors", and the population settles at the optimum when the availability of targets falls with coverage
in the way the cost function dictates. "One might think that the globally optimal solution could only be reached
via some ... centralized mechanism"; it is reached "through self-organization". *Rests on:* hits that are observed;
a death rate. *Place:* MBMW II.C.

**IM5. False positives are screened when entries are made, from both sides, and the screen is known to leak.** A new
receptor that binds nothing of the body even weakly is discarded as useless (about 80 %); one that binds anything
of the body too strongly is discarded as dangerous (50 to 80 %). But each cell is tested against a small share of
the body's own patterns (hundreds to a few thousand out of 5 x 10^5 to 5 x 10^6), so the chance that no dangerous
one gets through "quickly goes to 0". *Place:* AMW VI.C.

**IM6. So a second guard acts at the moment of use: a quorum.** A response needs "a minimal number t" of
independent receptors recognising the same target. Own and foreign targets then differ in the *count* of
responders, and are told apart when (receptor types) x (binding chance) x (share screened)^2 is well above 1;
the text's numbers "barely" satisfy it, with t about 10^4. A separate class of cells, picked for *stronger* binding
to the body's own, suppresses responses to it. *Place:* AMW VI.C.
*Without the field's words:* the false-alarm rate is set by a threshold on how many independent entries must agree,
and can be moved; a standing list of "never fire on this" is kept by dedicated entries.

**IM7. Entries that hit are rewritten in place, in rounds, under competition for a scarce go-ahead.** On a hit, the
responding cells copy themselves with a high error rate, then must bind the target well enough and win "competitive
binding" to a limited helper; losers die; about 90 % go round again. Binding improves about a thousand-fold.
Diversity is kept (the leading line is typically under 40 %). Selection has to be middling: "too stringent ... will
kill all cells, while too lenient ... will fill the [site] with existing cells". Most changes "do not ... improve
antigen binding". And a site "is binary: either it produces many high-affinity cells, or it fails". *Place:* AMW
VIII, VIII.B, VIII.C.

**IM8. The order of presentation decides whether a broad entry can be learned.** Shown three variants of a target at
once, simulated maturation produced no broad binders ("frustration"); shown one after another, it did in 69 % of
runs, because the evolving entry can "focus on the only non-moving part of the target". *Place:* AMW VIII.C.

**IM9. Two routes to a response: rewrite an old entry or recruit a fresh one.** Long exposure to little of the
target favours heavily rewritten entries; short exposure to much favours fresh ones. With age the system leans on
its existing memory. *Place:* AMW VIII.C.

## Against his wording

In the texts cross-reactivity is not the false positive. It is what lets a small set cover a large space (IM1,
IM3). The false positive is firing on the body's own, and it is handled by IM5 and IM6. His "a cost you set" is
supported twice: the allocation follows a stated cost of misses (IM2), and the false-alarm rate follows a movable
threshold (IM6). "Edits the hot postings in place" is IM7, with its failure modes.

## For sessions, this needs

A statement of what will be asked for and what a late or missed answer costs (IM2); a measure of nearness with a
width (IM1, IM3); a fixed budget of entries (IM2); hits that a program can observe (IM4, IM7); a set of things an
entry must never fire on, and a test against it when the entry is made (IM5); more than one independent entry per
answer where a false alarm is dear (IM6).
