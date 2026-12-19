# Lane E: how the cell and genetic methods get massive parallel work done, and done right

Field session E of the kit's research and architecture round (brief `briefs/KIT-ARCH-LANE-EF.md`, part E; common brief
`briefs/KIT-ARCH-COMMON.md`, section 6 governs). Written as the reading went; this file is the checkpoint. Teaching
material only, read by the session that wrote each part (field session E for E1 to E9; its successor E2 for E10 to E15
and the additions marked "E2" below); no paper was opened for a result. Nothing here was run, simulated or built.
The subject is the cell and genetic methods themselves, not laboratory software and not AI tools for biology. E2 worked
at the level of organising principles only: no laboratory procedure was fetched or is written about.

How to read this file: section 0 lists the teaching texts the design session must read itself; section 1 holds what
governs, each principle in the field's own terms with its place, what it lets us rule out or forces for a coding job,
and the assumption that fails for model sessions; section 2 the pipelines where a later stage makes up for an earlier
one; section 3 the mapping table; section 4 candidate nodes; section 5 where the field stops; 6 not read; 7 ledger.
Figures quoted below are properties of mechanisms as the texts give them (error rates, sizes, speeds), not results.
"Counted" means a count of the owner's past transcripts (`units/kit-speed/MEASUREMENTS.md`); none is a test.

## 0. Teaching texts the design session must read itself

All under `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\E\`, one folder per source, `text.txt`
beside the original; addresses and bytes in `E\MANIFEST.md`.

| short name | what it is | folder | read here |
|---|---|---|---|
| R | Jakubowski and Flatt, Fundamentals of Biochemistry (LibreTexts), 24.1 DNA Replication | `jak-replication` | all mechanism sections; the structure-viewer captions and the telomere end skimmed |
| KP | Helsinki course, Computational Molecular Systems Biology, lecture 10, kinetic proofreading (after Alon, ch. 9) | `helsinki-kp` | all |
| KPn | Neher (Basel), course slides on kinetic proofreading | `neher-kp` | all (slides only, short) |
| BN-err | Milo and Phillips, Cell Biology by the Numbers, "What is the error rate in transcription and translation?" | `bionumbers-error` | all |
| DR | same book, 24.2 DNA Mutations, Damage and Repair | `jak-repair` | the repair and response sections |
| PS | same book, 26.2 Protein Synthesis | `jak-protsynth` | elongation, initiation steps, summary |
| PD | same book, 26.3 Translational Regulation and Protein Degradation | `jak-protdeg` | all |
| MR | same book, 14.1 Regulation of Metabolic Pathways | `jak-metreg` | 14.1 all |
| MCA | same book, 14.2 to 14.4: metabolic control analysis, the flux control coefficient, concentration control and elasticity (E2) | `jak-metreg` (14.02 to 14.04) | the body text all; the AI-written learning goals, summaries and the problems "created using Claude" not used |
| IM | Kaiser, Microbiology (LibreTexts, CC BY), 12.5 the steps of adaptive immune responses, 13.1D generation of antibody diversity, 13.1E clonal selection and expansion (E2) | `immune-kaiser-steps`, `immune-kaiser-diversity`, `immune-kaiser` | all three pages |
| AS | Langmead (Johns Hopkins), lecture decks: assembly and the shortest common superstring; overlap-layout-consensus; de Bruijn graph assembly (E2) | `assembly-langmead` (`scs`, `olc`, `dbg`) | all three; the code and suffix-tree worked examples skimmed |
| BN-rep | Cell Biology by the Numbers, "How long does it take cells to copy their genomes?" (E2) | `bionumbers-copytime` | all |
| BN-txtl | same book, "What is faster, transcription or translation?" (E2) | `bionumbers-txtl` | all; the measurement-method paragraphs read for the principle only |
| LB | DNABarcodes concepts guide (Bioconductor vignette): label sets with a minimum distance, and assigning reads to samples (E2) | `labels-dnabarcodes` | sections 1, 2.1 to 2.3; the R output listings skipped |
| CH | Jakubowski, Biochemistry Online (course text, CC BY-NC), chapter 2D, protein folding in vivo: chaperones, chaperonins, folding and degradation (E2) | `chaperone-jak` | all |

Not for a model session: OS-cc (OpenStax, cell-cycle control), licence note in section 6. Bytes and sections read: section 7.

## 1. What governs: principles and limits, each with what it forces for a coding job

In one list (each entry below gives the place in the text, what it forces, and the assumption that fails):
1. Many starts at once need every start place prepared before any work starts, none added while work runs, and done work unable to be a start again; boundaries between workers are left open (E1). The cell does this only on a template: it parallelises copying, not designing (section 5).
2. Parallelism is paid for by a start and a join per fragment; the join is local and continuous, cheap only because the template fixes the seam (E2).
3. Keeping a worker on the track is what makes long stretches fast; the same worker is recycled to the next fragment (E3).
4. Accuracy comes in layers whose error rates multiply only if each is an independent chance to reject, each costing time and some good product (E4).
5. Checks stand only before irreversible steps, each watching one named condition; the drive forward is a ratchet (E5).
6. Repair needs a label on new work and a right copy to repair from; it is specialised by fault, goes first where work is blocked, and cannot act on correct material; where a stall would be worse than an error, the cell bypasses and repairs later (E6).
7. Detection and destruction are separate parts: many specific detectors, one gated remake path; the next stage starts on the front of a product still being made (E7).
8. Accuracy is spent where an error is inherited (E8).
9. Flow is set at the first committed step by the end product, with no controller; opposing work never runs at once (E9).
10. New information is made fast only by generating many whole variants before they are needed, selecting by fit to the real target, expanding the winners and refining them by near variants and re-selection; the first time is slow, the second fast (memory). It parallelises a choice among whole designs, never a division of one design (E10).
11. Selection is made safe in layers by selectors that are independent of the variants and of each other: must fit the shared interface, must not harm what is already there, must be confirmed by a second selector chosen against the same target; editing before discarding; a later suppressor for escapes (E11).
12. Pieces made with overlap carry their own join; redundancy gives a vote; places that repeat over a longer stretch than a piece can see make joins ambiguous whatever the algorithm, and the honest assembler leaves such a join open rather than collapse it (E12).
13. Labels let the work of many sources go through one shared stage and be sorted back; a label set is designed with distance so a damaged label is caught, never assigned to the wrong source (E13).
14. Control of the rate is shared by every step (the shares sum to one); it is a property of the whole, found by measurement, and it moves when any step changes; at a branch, more capacity on one side can lower the whole (E14).
15. When the time of one copy cannot be shortened, output is raised by starting the next round before this one ends; stages run coupled only at matched rates, and a stage pushed faster than the next can absorb makes errors (E15).
16. Help comes in tiers of rising cost, each taking only what the cheaper tier left; the fault to prevent is unfinished work sticking to other work; overload is met by more capacity, then shedding, then stopping (E16).

### E1. Work starts at many places at once only because every start place is prepared before any work starts, and none can be prepared while work runs (licensing, then firing)

**In the field's terms.** A bacterium copies its 4.6 Mbp chromosome from one origin in about 42 minutes, two forks at
about 1,000 nucleotides a second (R, "DNA Replication in E. Coli"). A eukaryote cannot: with 12 Mbp to 3 Gbp it starts
at "several hundred ... to tens of thousands" of origins (R, "Replication Initiation"). It does this in two phases kept
apart by the cell cycle. **Licensing** (late M and G1): an initiator complex loads the replicative helicase at every
*potential* origin "in an inactive, double-hexameric form"; nothing is copied. **Firing** (S phase): kinase
phosphorylation activates "only a subset ... (10-20 % in mammalian cells)"; the loading factors (Cdc6, Cdt1) "are no
longer required and are removed from the nucleus or degraded" (R, "Control of Origin Firing", Figure 35 B), so no new
origin can be licensed while copying runs. "The extra-licensed origins serve as backups and are activated only when
nearby replication forks slow or stall"; the excess of licensed origins and the cell-cycle control of licensing and
firing are "two important strategies to prevent under- and overreplication" (R, "Replication Initiation").
**Where a piece ends is not planned.** "Replication termination typically occurs when two replication forks collide,
anywhere between two active replication origins. The collision location can vary based on each fork's replication rate
and the timing of origin firing. Often, if a replication fork stalls ... replication can be rescued when a replisome
traveling in the opposite direction completes copying the region" (R, "Replication Fork Barriers").

**What it can do.** Start thousands of workers with no central partition: "copied once and only once" holds without
anyone knowing the pieces, because (a) start places are fixed in a phase where no work runs, (b) once work runs no new
start place can appear, (c) a stretch already copied cannot be a start place again. Load balances itself: a slow fork
covers less, its neighbour more; a dead fork is finished by its neighbour; spare start places absorb stalls.

**What it cannot do, and the case.** It works only on a one-dimensional template where "the next stretch" is defined
and copying a stretch needs nothing but that stretch (base pairing is local). It cannot divide work whose content
depends on decisions made elsewhere. The cell's slow, serial steps are exactly where information is *made* rather
than copied (selection, section E8); replication only parallelises information that already exists in a template.

**Forces or rules out for a coding job.**
- The present design's model (a lead alone plans, then hands out one piece per file) is the bacterial form: one origin.
  The eukaryotic form needs a cheap **licensing pass** that marks every potential start place before any writing (not
  a plan of the pieces: a list of places where work could begin, many more than workers), and **firing** that starts
  workers at a subset while the rest wait as backups. Licensing is cheap and local in the cell (one complex per site);
  in a codebase the analogue is a mechanical pass (search, the code's own structure) rather than the lead's model
  turns. Counted: the front is a median 126 s, 3 turns, 84 % model time (count 15, item 1); licensing would have to be
  cheaper than that to pay.
- "Once only" must come from **the state of the shared work**, not from a planner: a place being done or taken has to be
  visible to every worker (in the cell it is physical: the copied stretch). For sessions: a claim-and-done ledger on the
  start places.
- Boundaries between pieces can be left open: workers advance from their start places and stop where they meet.
- **The assumption that fails for sessions:** template-directed work. Code to be written is not in a template; its
  content depends on interfaces, names and decisions elsewhere. So E1 carries over **only to the part of a job that has
  become template-like**: after the shared decisions are fixed in one place (a skeleton, the interfaces, the list of
  edit sites with what each must do), the remaining writing is local, and only then can it start at many places. The
  field's lesson is the order: make the template (slow, serial, few heads), then copy at many origins.

### E2. The two strands are copied differently; the price of the second strand's parallelism is a start and a join for every fragment, and the field pays it locally and continuously

**In the field's terms.** Polymerases only extend 5' to 3' and only from a primer. So one strand (leading) is copied
continuously; the other (lagging) in Okazaki fragments, "1000-2000 NT" in bacteria and "about 100 to 200 bases" in
eukaryotes (R, "Introduction", "Eukaryotic DNA polymerases"). Every fragment needs its own primer, made by primase,
whose initiation step is rate-limiting and whose elongation "is slower ... because it is less processive, adds only
about 10 nucleotides" (R, "Human Primosome"). The primer is then handed to an accurate polymerase ("DNA replication
must be 'handed off' to another polymerase", R, "Eukaryotic DNA polymerases"); later the primer is displaced as a
flap, cut away by Fen1 and replaced with DNA, and ligase seals the nick (same section). "Because eukaryotic Okazaki
fragments are relatively short, discontinuous replication on the lagging strand is less efficient and more
time-consuming than leading-strand synthesis" (same).

**What it can do.** Keep both strands moving at the fork's speed although one of them runs against the enzyme's only
direction. The join is local (two neighbours, one nick) and happens behind the fork while copying goes on, not at the
end.

**What it cannot do.** A fragment cannot be shorter than the start-and-join cost allows: each fragment pays a slow,
sloppy start and a join; shorter fragments mean more of both (the lagging strand is the slower one).

**Forces or rules out for a coding job.**
- **Fragment size is set by the cost of a start and a join, against the cost of waiting.** Counted: a new helper takes
  a median 209 s and 13 turns to its first write (count 13), a thread already at work 44 s (helper) to 60 s (main) to
  its next new file (count 13, 6b). So in our data a "start" is about 150 s dearer than a "continue": a piece smaller
  than that is not worth a new worker; it is worth a worker that is already there (E3).
- **The join is done per fragment, as it lands, between neighbours** — the opposite of problem (4), one join at the end.
  It is cheap only because the fragments abut exactly (the template fixes the boundary). For code: a seam is cheap to
  join only if it was fixed beforehand (an interface named in the template); otherwise joining needs understanding.
- **Assumption that fails:** ligation is identical and trivial every time. A code seam is not. Carries over changed:
  per-piece joining at the seam named in the template, done by a cheap check (types, build, the neighbour's tests).

### E3. A worker kept on the track (processivity) is what makes long stretches fast; recycling the same worker to the next fragment avoids a new start

**In the field's terms.** Polymerases bind DNA weakly; a ring clamp keeps them on: the E. coli holoenzyme "can add
~1000 Nt/s and over 150 kb without falling off" (R, "DNA Polymerase III"); the eukaryotic clamp raises processivity
"up to 1,000-fold" (R, "Eukaryotic DNA polymerases"). On the lagging strand the same polymerase is released from the
clamp at the end of a fragment and "the same molecule rebinds to a new beta clamp to start the next Okazaki fragment",
or a "local pool of 'spare' polymerases" at the replisome is exchanged (R, Figure 11 C, D).

**Forces for a coding job.** The unit of work handed to a worker should be a *run of consecutive pieces in one area*,
not one piece per new worker: the worker keeps what it read (its clamp is its context). Counted support: 44 s to the
next new file for a working helper against 209 s for a new helper's first write (count 13). **Assumption that fails:**
a polymerase does not slow as it goes; a session does (its window grows, a median 111 K tokens of context per turn,
count 13), and its errors may compound along the run. So processivity for sessions has a natural length (the cell's
"falls off after about 150 kb" has a session analogue in the window), and a spare pool of warm workers beside the
active ones is the cell's answer to hand-over.

### E4. Accuracy is bought in layers whose error rates multiply; each layer costs energy and time and discards some good product; how much accuracy is bought depends on how many copies inherit an error

**In the field's terms.**
- Selection alone is limited by how different right and wrong look to the machine: with on-rates equal (diffusion), the
  equilibrium error is F0 = Kc/Kd, about 10^-2 for codon reading, against an observed 10^-4 (KP, 9.2.1). A proofreading
  step that is "virtually irreversible" (it spends energy), followed by a second chance for the bound molecule to fall
  off, gives F = F0^2; n such steps give F0^(n+1) (KP, 9.2.2). The price: energy for each irreversible step, a delay,
  and correct molecules also fall off during the delay (fewer products per unit time). The Picasso analogy (KP p. 1):
  close the two-way door, open a one-way exit; the enrichment exceeds the 10-fold of the stay times.
- Layers seen in one enzyme: RNA polymerase III, total about 10^-7 = about 10^-4 from initial selection times about
  10^-3 from proofreading (BN-err). DNA polymerase: an exonuclease subunit clips a mismatched nucleotide behind the
  growing end (R, "DNA Polymerase III"); the priming polymerase has no working proofreading domain (R, Figure 28 A,
  "Exo*"), and its product is always removed later (E2).
- The required accuracy follows the product's length and its copies. "If the per base/aa error rate is e, probability
  of an error free product is e^(-eL)"; a 10^7-base genome needs error rates well below 10^-7 (KPn). Transcription
  errors are rarer (10^-5 to 10^-4 per base) than translation errors (10^-4 to 10^-3 per codon); "an error in
  transcription would lead to many erroneous protein copies whereas an error in translation affects only one protein
  copy"; tRNA charging, which poisons every use of that tRNA, errs at about 10^-6 (BN-err).
- T cells use the same scheme: a chain of modifications; "at any stage, ligand can dissociate from the receptor,
  resulting in immediate loss of all of the modifications ... Only ligands that remain bound throughout this delay can
  trigger signaling" (KP, Fig 9.4).

**What it can do.** Reach accuracies far beyond what one look can discriminate, by repeating a weak discrimination at
independent occasions separated by an irreversible step.

**What it cannot do, and the case.** It multiplies only if each layer is an *independent* chance to reject; the
irreversible step is what makes the second look independent of the first (the wrong molecule must leave and re-enter).
It cannot catch an error the discrimination cannot see at all (an error with the same off-rate as the right answer
passes every layer). It slows the process and discards good product.

**Forces or rules out for a coding job.**
- With a redo rate of 0.096 per piece (count 2, a proxy), a job of N pieces finishes without a redo with probability
  about e^(-0.096 N): 0.38 at 10 pieces, 0.15 at 20. So **errors must be caught per piece, as it lands**, and the check's
  error rate must fall as the number of pieces rises; a single check at the end cannot be the only layer.
- **Spend checking where an error is copied**: an error in a shared decision (the template, an interface, a name every
  piece uses) is the transcription or tRNA-charging error, inherited by every piece; an error inside one piece is the
  translation error, affecting one product. The field buys 10^-6 for the first kind and accepts 10^-3 for the second.
- **Assumption that fails:** independence. A model re-reading its own output in the same context is not a new
  independent draw (molecules re-sample thermally each time; a session re-samples from the same context). Carries over
  changed: a layer counts as a new layer only if it is independent of the first: a deterministic check (build, types,
  tests), a different context (a fresh reviewer that did not write it), or a different kind of discrimination.
- The irreversible step has a session analogue: a piece that fails a layer is thrown out and made again from the
  template, not argued with (the ligand leaves and all modifications are lost). Whether to repair or remake is E7.

### E5. Checkpoints stand before irreversible steps; each one watches one named condition and lifts only when that condition is met; the drive forward is a ratchet

**In the field's terms.** The eukaryotic cycle is held at three points: the end of G1 (the restriction point, where the
cell irreversibly commits to dividing), the G2/M transition (all chromosomes replicated, DNA not damaged), and the
spindle (M) checkpoint, because sister-chromatid separation is irreversible: the cycle waits until every pair is
attached to both poles (OS-cc, "Regulation at Internal Checkpoints"; paraphrased, see the licence note in section 7).
Forward drive is cyclin bound to its kinase; the cyclins of a finished stage are destroyed (OS-cc, "Positive
Regulation"), and once the spindle checkpoint is passed "the APC/C E3 ligase complex stimulates and tags cyclin B and
securin for ubiquitin-mediated degradation" (DR, "Cellular Stress and DNA Damage Response"), so the cycle cannot slip
back. The brakes are inhibitors, each monitoring one particular event and lifting only when that event is done; one
failed regulator may have little effect where several control the same event (OS-cc, paraphrased). The damage
checkpoint has three parts: "(1) Sensing of damage, (2) activating the signaling cascade, and (3) switching on downstream
effectors", which block progress and "select the appropriate repair pathway"; "if DNA repair cannot be completed
successfully" the cell is removed by apoptosis (DR, same section). A fruit-fly embryo runs its cycle in about eight
minutes by dividing nuclei without dividing the cell (OS-cc, opening): it skips the costly separation while speed
matters.

**Forces or rules out for a coding job.** A check is placed **only where the next step cannot be undone**, and there the
whole job waits for the slowest condition (one unattached chromosome holds anaphase); elsewhere work flows without a
hold. In a coding job the irreversible steps are few and nameable: handing out pieces against a contract many will
build on (E4: the error is inherited), landing work into the shared line, and the final hand-back. Each check is a
**specific watcher of one condition** (this interface compiles; this test passes; this place is not claimed twice), not
a general review; redundancy comes from two watchers of one condition. **Assumption that fails:** a waiting cell costs
almost nothing; a waiting session costs its re-reads at each wake (library board, r57-0414). So a check holds only the
work that depends on it; independent work flows past.

### E6. Repair after the fact needs to know which copy is right (a label on new work), works behind the production line, and is specialised by kind of fault; where no right copy exists, the repair is fast and sloppy

**In the field's terms.**
- Mismatch repair "must determine which DNA strand is the template and which is newly synthesized"; in E. coli "the
  unmethylated strand is recognized as the new strand" (methylation lags behind the fork, so the label lasts a short
  time); in eukaryotes and most bacteria by "recognizing the strand discontinuities" (nicks between fragments not yet
  sealed). The new strand is cut from the nick past the error and copied again by the ordinary polymerase and ligase.
  "MMR increases DNA replication accuracy by 20-400-fold" (DR, "Mismatch Repair").
- The scanner cannot act on correct material: MutS "must scan millions of DNA bases without initiating repair until it
  localizes a mismatch"; on normal DNA its change to the acting form "cannot occur because of a steric block. Kinking of
  the DNA at the mismatch removes the steric block" (DR, same).
- Repair is specialised by fault: one glycosylase per kind of damaged base, fast (excess oxidised G removed "with a
  half-life of 11 minutes"); bulky damage excised as a 24-32 nucleotide piece after recognition by complexes whose single
  parts "have insufficient affinity and selectivity" and become specific only together; a transcription-coupled form
  "activated when RNA polymerase II stalls at damage sites": the stalled worker is the sensor, so repair goes first where
  production is blocked (DR, "Base Excision Repair", "Nucleotide Excision Repair").
- Double-strand breaks: end-joining is fast, needs no template and "is low-fidelity"; homologous recombination "is highly
  accurate" but needs a right copy (the sister chromatid) and is "largely inhibited while cells are in the G1 phase ...
  when the sister chromatid has not yet been replicated" (DR, "Repair of Double-Stranded DNA Breaks"). The kind of repair
  follows whether a right copy exists.
- A lesion met before it is repaired: a stalled fork is worse than an error, so "translesion synthesis uses an
  alternative DNA polymerase that can replace one that has stalled", tolerant of distortion, and copying goes on past
  the lesion, error-prone, so the stall does not become a break (DR, "Error-Prone Bypass").

**Forces for a coding job.**
- **Every landed piece carries a label saying it is new** (its diff against the base, its author, its claim); a
  disagreement between a new piece and the shared contract is repaired *on the new piece*, from the contract, by the
  ordinary writing path. The contract changes only at the template level (E1, E4), never by a repairer.
- **A repairer cannot act without a located failure**: the steric block becomes a rule that a reviewer or fixer changes
  code only at a failing test, a compiler error or a named conflict, never rewriting what passes. This is the cell's
  guard against repair damaging correct work.
- **Repair is specialised and goes first where work is blocked**: a type error, a conflict, a failing test, a missing
  file each have their own fixer; the stalled worker reports its own blockage (the transcription-coupled form).
- **Accurate repair needs a right copy**: where one exists (a passing base, a sibling that did the same pattern), repair
  copies from it; where none exists, the repair is a guess and is marked as one.
- **Bypass rather than stall**: a worker blocked on an open question goes on past it with a marked placeholder and the
  site is repaired after; a stall that holds a whole run is the double-strand break. Counted: a thread waiting alone on
  one command is 15.8 % of W (count 15, item 3).
- **Assumption that fails:** the label is free and automatic in the cell. For sessions it is kept deliberately (version
  control gives most of it: a diff, a branch, an author).

### E7. Faulty products are marked by many specific recognisers and destroyed by one generic, gated destroyer; the next stage starts on the front of a product still being made

**In the field's terms.** Proteins to be removed are tagged with ubiquitin by a three-enzyme cascade; humans have "an
estimated 600-700 E3 enzymes", so recognition is "highly substrate-specific"; tagged proteins go to one generic machine,
the proteasome, whose structure "confines the proteolytic active sites to a location inaccessible to native, functional
proteins, preventing uncontrolled degradation"; its gates open for tagged, unfolded substrates; tags are recycled (PD,
"Proteasome"). While a protein is made, its first 30-60 residues sit in the exit tunnel, and "the translation rate of
about 4-22 AAs per second in bacteria gives the NC enough time to explore its conformational space and start folding
while still bound" (PD, "Effects of the Nascent Peptide"): the next stage starts before synthesis ends. Known hard
stretches (proline runs) stall the ribosome and have their own rescue factor, EF-P (same). A drug that locks the
decoding centre in its accepting shape makes the ribosome take wrong tRNAs, "causing widespread mutagenesis", and kills
the cell (PS, "Prokaryotic Elongation"): a checker that always accepts is lethal.

**Forces for a coding job.** Keep **detection and remaking apart**: many narrow detectors, each able to flag one kind of
fault, and one generic remake path (discard the piece, write it again from the template) that alone may discard work,
and only flagged work. **Start the next stage on the front of a piece while its tail is being made** (tests run on the
first functions of a file before the file is finished). **Give known hard kinds of piece their own rescuer.** A reviewer
that accepts nearly everything is not a weak layer but a harmful one: it removes the discrimination that later layers
rely on. **Assumption that fails:** remaking a protein is cheap; remaking a code piece costs minutes (count 2b: a redo is
about 0.52 of a piece). The remake path pays only where detectors are cheaper than a redo and fire before other pieces
build on the fault (E4).

### E8. Accuracy is spent where the output is inherited, speed where it is not

Stated inside E4; kept as its own rule because it decides where a pipeline spends its checks. tRNA charging, inherited
by every protein that uses that tRNA, errs at about 10^-6; transcripts, each copied into many proteins, at 10^-5 to
10^-4; proteins, inherited by nothing, at 10^-4 to 10^-3 (BN-err). The genome, inherited by every cell, is guarded by
selection, proofreading and repair together (R, DR; its final rate is not given in the texts read here). For a coding
job: the shared decisions (the template, interfaces, names) get the dear, independent layers; each piece gets a cheap
one; no fault is checked twice by the same kind of check.

### E9. Flow is controlled at the first committed step, by the end product, with no controller; opposing work is not allowed to run at once

**In the field's terms.** "It is energetically advantageous for a cell if the end product of an entire pathway binds
the initial enzyme in the pathway and inhibits it, thereby inhibiting the entire pathway" (MR, "Changing the activity of
a pre-existing enzyme"). The enzymes worth regulating "catalyze reactions far from equilibrium, and ... catalyze early
committed steps in pathways"; the committed step "is essentially irreversible" and sits "immediately before or near
branches" (MR, "Which Enzymes to Regulate"): the valve on the water tower, not on a pipe filling a pool from a lake
level with it. Regulation serves "that pathway output meets biological demand and that energy ... is not wasted by
opposing pathways running concurrently in the same cell" (MR, opening). Fast control changes the activity of enzymes
already there; slow control changes their amount (transcription, degradation) (MR, both sections). The text warns that
"in reality, metabolic regulation is more complex and distributed across many steps", which is metabolic control
analysis (MR, end; its sections 14.2 to 14.4 are not read here, see section 6).

**Forces for a coding job.** Control the job's flow at the **decision to commit a worker to a piece** (the committed
step), and let **the backlog at the end** (pieces landed but not yet joined and checked) throttle that decision, with no
coordinator turn in the loop: backpressure, in the field's form. Do not regulate downstream steps that are near
"equilibrium" (a step that runs as soon as its input exists gains nothing from a valve). **Two speeds of control**: change
what running workers do (fast) before starting more workers (slow and dear: count 13, 209 s to a new helper's first
write). **No futile cycles**: two workers editing the same place in opposite directions is the futile cycle; counted
proxy: 9.6 % of files edited again by another thread (count 2), 1.7 % written by more than one thread (count 15, item 5).

### E10. New information is made fast by making many whole variants before they are needed and selecting by fit; winners are expanded and refined by near variants and re-selection; a remembered winner makes the next answer fast (E2)

**In the field's terms.** "The immune system of the body has no idea as to what antigens it may eventually encounter.
Therefore, it has evolved a system that possesses the capability of responding to any conceivable antigen" (IM, 13.1D).
The variety is made in advance, at random, by combining a few parts: "any combination of the multiple forms of each gene
can join together ... resulting in thousands of possible gene combinations" (combinatorial diversity), widened by
imprecise joins (junctional diversity); "most likely humans produce at least 10^11 different shaped" receptors, one kind
per cell (IM, 13.1D). Selection is by fit to the target that is actually present: "only around 1/1000 to 1/10,000
lymphocytes will have a receptor capable of binding the initiating antigen. Thus, proliferation allows the production
of clones of thousands of identical lymphocytes" (IM, 12.5, step 3). For most targets the selected B cell may expand
only with help from a T cell that was itself selected against the same target (IM, 12.5, steps 2 and 3). During
expansion the winners are varied again near themselves, at "a mutation rate between 1000 to 10,000 times greater than
other human genes", and "the longer and more tightly the antigen binds ..., the greater the chance that B-lymphocyte has
of surviving and replicating. In other words, the 'fit' ... can be improved over time" (IM, 13.1D; affinity maturation,
in germinal centres). The first response takes time: "4-5 days for a naive B-lymphocyte that has been activated to
complete clonal expansion" (IM, 13.1E). Some selected cells become memory cells that "initiate a rapid, heightened
secondary response" to the same target (IM, 12.5, step 5). The response is "turned on only in response to an antigen
and ... turned off once the antigen has been removed" (IM, 12.5, "Immune Regulation").

**What it can do.** Produce a good answer to a problem nobody anticipated, with no designer: generation is parallel and
blind, and all the information about the problem enters through the selector. Quality rises with rounds (vary near the
winner, select again). A second encounter skips the search.

**What it cannot do, and the case.** (a) It needs the target present to select against; a selector that rewards the
wrong thing selects the wrong thing (self-reactive cells are made by the same random process and must be removed by
another layer, E11). (b) It picks one whole variant; nothing in it joins parts of two variants into one product. (c) It
is slow the first time: the days go to selection and expansion rounds, not to making variants, which already exist. (d)
It is wasteful by design: at most one cell in a thousand fits a given target.

**Forces or rules out for a coding job.**
- This is the one mechanism in the field that runs **the step the cell does not run in parallel** (section 5: making
  new information, which for the kit is the template step, N2). It does not divide the template among workers; it makes
  **k whole candidate templates side by side** (interfaces, skeleton, list of places with what each must do) and keeps
  the one that fits. The time of the template step changes from "one attempt, and a redo when firing shows it wrong"
  to "the slowest of k attempts plus the time to select". It pays when one attempt is often wrong and the selector is
  cheaper than an attempt and discriminates; tokens rise k-fold (tokens are outside the pass rule since the owner's
  speed-first ruling; counted and shown).
- **The selector must exist before the product and come from the target, not from the variants**: an executable fit
  test built from the request and the codebase (the stubs compile against every place the licensing pass found; the
  existing tests still pass with the skeleton in; acceptance checks written from the request). Without such a selector
  generate-and-select has nothing to select with and gives no gain; where the selector is a model's opinion it is E4's
  non-independent layer.
- **Refine the winner, do not restart**: a second round varies the winning template near itself (a fix of the failing
  part) and selects again, as affinity maturation does; a full new round is the naive response.
- **Memory**: a template that won on a codebase is kept for the next similar job there (the secondary response); this is
  a cache across jobs, measured by how often the next job's licensing matches a kept template.
- **The assumption that fails:** variants are cheap, numerous and independent (10^11 cells, random joins). Sessions are
  dear, so k is a handful, and their answers are correlated: k sessions from one prompt and one context tend to make the
  same template with the same fault. **Diversity has to be made, as the cell makes it, by combining different parts**:
  a different decomposition, a different first file read, a different model, a different stated approach per variant;
  resampling one prompt is not diversity. If variants share their faults, the mechanism gives nothing.
- Counted basis: none yet. How often a single template is wrong is not counted (N2's measure would give it: pieces that
  needed a template change after firing); without it the gain of k variants cannot be estimated.

### E11. Selection is made safe in layers, by selectors independent of the variants and of each other: fit the shared interface, harm nothing already there, be confirmed by a second selector chosen against the same target; edit before discarding; suppress what escapes (E2)

**In the field's terms.** T cells pass **positive selection** first: "eliminates T-lymphocytes that cannot recognize MHC
molecules", the shared molecule every T cell must work through; those that pass "must undergo negative selection. Any
T-lymphocytes recognizing 'self' peptides bound to MHC molecules are eliminated" (IM, 12.5, "Immune Regulation").
**Negative selection is run where only self is present**: "Since the bone marrow ... is normally free of foreign
substances, any B-lymphocytes that bind substances there must be recognizing 'self' and are eliminated" (same). **Edit
before discarding**: "immature B-lymphocytes with self-reactive B-cell receptors may be stimulated to undergo a new gene
rearrangement to make a new receptor that is no longer self-reactive. This process is called receptor editing" (same).
**Two selectors must agree**: negative selection "also occurs in secondary lymphoid organs whenever a T-dependent
B-lymphocyte binds to an antigen but is then unable to react with its specific T-4 lymphocyte because the T4-lymphocyte
does not recognize that antigen as foreign" (same): a B cell's own fit is not enough; a helper selected separately
against the same target must confirm it. **A later layer for escapes**: "Some autoreactive T-lymphocytes are able to
slip through the system but ... Treg cells are able to suppress their action" (same).

**Forces or rules out for a coding job.** A variant (a candidate template from E10, or a landed piece) passes in this
order, each check a different kind (E4: independence makes layers multiply):
1. **Positive selection, fit the shared interface**: it builds against the contract and the code it must call. A
   variant that cannot work through the shared interface is dropped before anything else is spent on it.
2. **Negative selection, harm nothing already there, run where only "self" is present**: the existing tests and
   behaviour on the base line, without the new work's own tests (they are the "foreign" signal). The field runs this
   before the cell is ever used.
3. **Confirmation by a second selector chosen against the same target**: an acceptance check written from the request
   by a session that did not write the variant (the helper T cell is selected against the same antigen, not against the
   B cell). A variant that passes its own tests but not the independent one is dropped.
4. **Edit before discarding**, when a fail is local and the edit cheap (receptor editing); otherwise the gated remake
   path (E7, N11).
5. **A later suppressor** (the final check before hand-back) for what slips through, not relied on alone.
- **The assumption that fails:** the cell's "self" set is complete where negative selection runs. A codebase's tests
  cover only part of what must not change, so negative selection is only as good as the suite; on a codebase without
  tests the layer is absent unless the kit builds one (a snapshot of current behaviour on the touched places) before
  writing. Say which, per job.

### E12. Pieces made with overlap carry their own join; redundancy gives a vote; repeats longer than a piece can see make joins ambiguous whatever the algorithm; the honest assembler leaves such joins open (E2)

**In the field's terms (a computing course, AS).** Whole-genome shotgun reading copies and breaks the genome at random;
"we don't know what came from where" (AS, scs). Reads overlap many times over ("average coverage is ~ 30 - 50" in
typical projects, AS, dbg). "The more similarity there is between the end of one read and the beginning of another ...
the more likely they are to have originated from overlapping stretches of the genome" (AS, scs): the join is found in
the pieces themselves. Finding the shortest string that contains every read is NP-hard; the greedy merge of the longest
overlap first is a fair approximation but collapses repeats: from pieces of "a_long_long_long_time" it returns
"a_long_long_time", and that wrong answer has the larger total overlap, "Better than the correct path!" (AS, scs).
"Repeats foil assembly no matter the algorithm. This is a property of read length and repetitiveness of the genome";
pieces long enough to span a repeat "anchor" it to its unique context, and one can "walk in from both sides" (AS, scs).
Real assemblers "give up on unresolvable repeats" and emit **contigs**, the stretches they can join without doubt (AS,
olc, dbg). Overlap-layout-consensus works in three stages: overlap (an index filters out "the vast majority of
non-overlapping pairs", then exact alignment for the rest; overlapping "is typically the slowest part"), layout (remove
edges that can be inferred from others, emit the non-branching stretches as contigs, prune a branch that "ends
abruptly" as a likely error, while a mismatch "could be due to sequencing error or repeat"), consensus ("majority vote"
at each position over the reads that cover it; unreliable with high error and "only about 6 reads covering the
position") (AS, olc). The de Bruijn form is fast (linear time, a graph the size of the genome) but "read coherence is
lost", and errors and uneven coverage break it, so real pipelines put error correction before it and refinement and
scaffolding after it (AS, olc, dbg).

**What it can do.** Join a very large number of pieces whose places are unknown, with no plan, from the pieces' own
overlaps; outvote each piece's own errors by coverage.

**What it cannot do, and the case.** Place a piece inside a repeat longer than the piece: any algorithm either collapses
the copies or cannot tell which way in leads to which way out (AS, scs, "Repeats"). Vote where coverage is thin.

**Forces or rules out for a coding job.**
- **The seam can be made checkable by overlap.** A piece written with a view across its seams (the callee's signature,
  the caller's call, the neighbour's side of a shared type) can be joined by checking that both sides agree on the
  overlap. This is E2's per-piece join with a check that needs comparison, not understanding (N14).
- **Repeats are the "clean but wrong" join.** In code the place of a piece is written on it (path, symbol), which removes
  most of assembly's problem. What remains is the semantic repeat: many places that look alike (the same pattern in many
  files, two functions with near names, boilerplate). A worker that edits by pattern with a view shorter than the repeat
  can put a change in the wrong copy or treat two copies as one, and the result reads well, as the greedy merge scores
  better than the truth. The defence the field gives: **anchor every piece in its unique context** (the licensing pass
  hands each place out with what makes it unique), and **leave an ambiguous join open and report it** rather than take
  the most plausible merge.
- **A vote needs one truth and enough coverage.** Two independent writers of a small, inherited seam (E8), joined only if
  they agree, is consensus with coverage 2; it works only where the contract fixes one right answer (a template-directed
  seam), because two sessions may both be right in different ways where it does not.
- **Pairing to copy:** a cheap filter that drops most candidates, then a dear check on the few left (the overlapper); a
  stage weak at errors followed by pruning; a stage weak at ambiguity followed by a stage with longer-range information
  (scaffolding).
- **The assumption that fails:** reads are cheap and many (30 to 50 times over). Coverage above one is affordable for
  sessions only at seams and in the template.
- **Standard parts with agreed joins (as an idea only; no source read for it, on purpose).** Parts whose ends are fixed by
  a standard join in one step because the ends make the order unique; two parts sharing an end are the repeat problem
  again. For code: the template names every seam as a typed interface with a unique name, so the join of all pieces is
  mechanical, and two pieces claiming the same seam are caught as an ambiguity, not merged.

### E13. Labels let work from many sources go through one shared stage and be sorted back; a label set is designed with distance, so a damaged label is caught, never assigned to the wrong source (E2)

**In the field's terms (LB).** Reads from many samples, each carrying its sample's label, are processed together and
then "demultiplexed, i.e., assigned to their original reference barcode" (LB, section 1). The set of labels is designed
with a minimum distance: the number of errors it can correct is at most floor((dist - 1)/2), the number it can detect at
most dist - 1 (LB, 2.1.1: distance 3 corrects 1 and detects 2); more samples at a given distance need longer labels;
the distance must match the kind of damage (substitution, or insertion and deletion, which needs a different metric)
(LB, 2.1.1, 2.1.2).

**Forces or rules out for a coding job.**
- **One shared run for many pieces, sorted back by label.** Many workers' landed pieces go through one build and one test
  run, and each failure is sent back to the piece that owns the failing code (diff ownership, claim id): the label is
  what lets a shared stage with a fixed cost per run be shared (the check: the board's c1-0300 family; pooled testing:
  c1-0311). **It fails where a failure belongs to the combination** (an interaction between two pieces): the label points
  at two pieces or at none; the pool is then split, as group testing does.
- **Pieces finer than a file.** Ownership by label (claimed symbols or regions), not by file, lets two workers write one
  file and the join sort by label (the board's w1-0400 to w1-0407 on claims below the file).
- **Names handed out with distance (hypothesis).** In code, labels read by tools (paths, ids) are read without error, so
  the correcting part does not carry over. It carries over for **names a model writes from memory**: names the template
  hands out to parallel workers should not be near each other, and a reference that is near a valid name but not equal
  to it should be flagged, not resolved to the nearest. The field's rule is that a label set without distance
  mis-assigns silently.

### E14. Control of the rate is shared by every step, the shares sum to one, they are properties of the whole, found by measurement, and they move when any step changes (metabolic control analysis) (E2)

**In the field's terms (MCA).** The flux control coefficient of step i is the fractional change of the pathway's flux
for a fractional change of that step's activity, C = dlnJ/dln u_i; "these coefficients are properties of the whole
pathway as an emergent system" (MCA, 14.3, "Introduction"). The summation theorem: the coefficients of all steps sum to
1, so "if one magical enzyme X were truly rate-limiting", it would have 1 and every other step 0; instead "all enzymes
share control of flux", and since flux against activity bends like a hyperbola, "'Control' gets redistributed in the
pathway" as activities change (14.3). The textbook's "key" step does not always hold control: raising
phosphofructokinase 3.5-fold "did not affect ethanol production flux", and perturbing the three big irreversible steps
had "minor effects on the flux"; in another state control sat at a step nobody named (GAPDH), and "negative flux control
coefficients were found and confirmed for several steps thought to be rate-limiting"; "you can't predict the enzymes that
control flux without this kind of mathematical analysis" (14.3). (How a coefficient turns negative is not worked out in
the body text; that it happens where pathways branch or feed back is this session's reading, from the text's remark that
an enzyme removing the end product "also determines flux".) Concentration control coefficients sum to 0 and can be large: a step at a
tenth of its activity keeps the flux only if its substrate rises tenfold (14.4). Elasticity is the local counterpart (how
one step's rate answers its own input), and the connectivity theorem links the two (14.4). In the cell "the velocity
determines the substrate concentration", not the reverse, and a pathway model built from isolated enzymes matched the
measured fluxes "within a factor of two for only about half of the enzymes" until branches were added (14.2).

**In our terms (this session's own derivation, not from the text).** For a job whose time is a chain of serial stages,
T = sum of t_i, take stage i's "activity" as its speed: the control coefficient of stage i on the rate 1/T is t_i/T, and
these sum to 1. The summation theorem in this form is Amdahl's law. Checked against `units/kit-speed/start/ceiling.txt`:
the front is 38 % of T_lim over all jobs, so halving it should raise the ceiling by 1/(1 - 0.19) = 1.235, from 3.08 to
3.80, which is the file's "front halved" column (3.80); for jobs under 7 minutes the front is 63 %, so 1.24 x
1/(1 - 0.315) = 1.81 against the file's 1.80. The ladder of ceilings is therefore a table of control and how it moves.

**Forces or rules out for a coding job.**
- **No node is "the" fix.** Each lever's whole gain is bounded by 1/(1 - C_i), and once it is taken, control moves to
  the others. The design has to say, per class of job, where control sits and where it goes after each node is added.
  The ladder already shows it moving: in jobs under 7 minutes the front holds most of it (63 % of T_lim); in jobs over
  240 minutes the front holds 5 % and control sits in the session limit and the size of pieces (no session limit 8.54 to
  13.26; pieces twice as fine 8.54 to 10.88).
- **Choose by measured control, not by which step looks dear** (the phosphofructokinase lesson): the lead's model turns
  look like the obvious target, but where they are 5 % of the time, speeding them is the 3.5-fold enzyme that changed
  nothing.
- **At a branch, control can be negative.** More capacity on one branch can lower the whole rate when it draws on an
  intermediate the main line needs: more helpers draw on the check, the lead's wakes and the landing line. The design
  must carry the shared resources in its model (the board's r57-0414 per-resource numbers are the form).
- **Make every stage elastic except one chosen valve.** A stage whose rate rises with the work queued for it (a pool that
  grows with its queue) holds little control; a stage that cannot respond (one lead, one check slot) holds much. This is
  E9's committed step seen from control: one deliberate valve, everything else answering its input.
- **A long queue in front of a stage marks where control sits**, and it has a price for sessions that molecules do not
  pay (a waiting session's re-reads at each wake).
- **The assumption that fails:** steady state. The analysis is defined for a pathway running steadily and for small
  changes; a job is a transient that starts empty and ends empty. The coefficients describe the long middle of a big job
  (many pieces in flight), not its front or its tail; for the whole job the serial-chain form (shares of time on the
  critical path) is the usable one.

### E15. When the time of one copy cannot be shortened, output rises by starting the next round before this one ends; coupled stages run together only at matched rates, and a stage pushed faster than the next can absorb makes errors (E2)

**In the field's terms.** Two forks need "at least 2500 sec (≈40 minutes)" to copy the bacterial genome, "much longer
than the minimal division time of ≈20 minutes"; the paradox "is resolved by ... nested replication forks ... that begin
replicating the granddaughter and grand granddaughter cell's genomes while the daughter cells are still themselves
engaged in replication. At fast growth rates more than 6 origins of replication and over 10 replication forks coexist"
(BN-rep). The fork's speed is fixed; output is raised by overlap. Transcription (about 40 to 80 nucleotides a second)
and translation (about 20 amino acids, so about 60 nucleotides, a second) are nearly matched; "if translation was faster
than transcription, it would cause the ribosome to 'collide' with the RNA polymerase"; coupled translation is rarer than
the textbook pictures, most of it happening after the message has moved away; the ribosome behind keeps the polymerase
"from backtracking and pauses" (reverse coupling); and making translation faster "results in errors in folding",
suggesting "translation rate is limited by the time needed to allow proper folding" of the product behind it. Total
time is elongation plus initiation, and initiation "can be longer in some cases" (BN-txtl).

**Forces or rules out for a coding job.**
- **Overlap phases when a phase cannot be made shorter.** When a job has phases, the next phase's licensing and template
  can run beside the current phase's pieces: the mechanism of the ladder's "front beside the pieces" lever (3.08 to
  3.64). The cell starts a new round only at an origin; the session form needs the next phase's template not to depend
  on the current phase's unfinished pieces. Where it does, the overlap is a bet on the expected outcome, discarded on a
  mismatch, and its price is the redo.
- **A checker on the front of a piece being written (E7) pays only at a matched rate**; otherwise put a queue between
  writer and checker (land per function, check from the queue). A checker close behind can speed the writer (a function
  reported failing is not built upon: the reverse coupling).
- **A writer pushed faster than the next stage can check makes more errors**: a stage's speed is set by what the stage
  after it needs, E9 seen from downstream.
- **The assumption that fails:** the cell's overlapped rounds copy one fixed template. A coding job's phases are often not
  independent, so the overlap is speculative for sessions and has a redo price the cell does not pay.

### E16. Help is given in tiers of rising cost, each taking only what the cheaper tier left; the irreversible fault to prevent is half-done work sticking to other work; overload raises capacity, then sheds, then stops (E2)

**In the field's terms (CH).** In bacteria a first chaperone bound to the ribosome "catalyzes correct folding of about
70% of bacterial protein"; the rest goes to a cycle that binds and releases the chain, round after round, and "for
about 20% of proteins ... leads to complete post-translational folding"; "if folding is still incomplete after several
rounds, the fully synthesized yet incompletely folded protein" goes to the chaperonin, a closed chamber in which it
folds "without 'fear' of aggregation" (CH). Chaperones do not fold proteins; they bind "denatured proteins in the cells
before they aggregate", because misfolded chains with exposed sticky parts clump into masses (inclusion bodies) that
cannot be undone, and aggregation rises "when a protein is over-expressed or expressed at a higher temperature" (CH).
When "demand for protein synthesis in the ER exceeds capacity, unfolded proteins accumulate"; the stress response then
raises folding capacity (more chaperone genes, a larger compartment), sends unfolded proteins back out to be destroyed,
and "if the stress can not be mitigated", ends in programmed death; cells known to face heavy demand (antibody
factories) carry large chaperone capacity in advance (CH, "Folding and Degradation of Proteins in vivo").

**Forces or rules out for a coding job.**
- **Escalate help by tier, each tier taking the residue of the one before**: a stuck piece first gets the cheapest help
  (its own worker retries with the located failure), then a few rounds with a second session, then the dear isolated
  treatment (a strong fresh session in its own copy, away from the shared line: the closed chamber), and only then the
  remake path (E7, N11). The cell's shares say most work never leaves the first tier; the kit's shares are not counted.
- **The fault to prevent is not the error but the clump**: half-done work whose open ends other pieces start to build on
  becomes a tangle that is dear to undo. Keep unfinished work out of the shared line until it passes (own copies, the
  board's w1-0400 floor); a piece that cannot finish is held apart, not landed half-done.
- **Overload has three responses, in order**: when landed but unchecked work exceeds the check's capacity, raise capacity
  first (more check slots, warm workers moved to checking: E14's elastic stage), shed second (send the oldest failing
  pieces to the remake path), and stop the job last (fail it early with a report rather than let it run on in a
  tangle); and where the licensing pass shows a large job, start the capacity before the load arrives (the antibody
  factory).
- Pushing work faster than it can be finished correctly raises the clumping (over-expression), the same rule as E15.
- **The assumption that fails:** proteins are cheap and remade freely; a session's piece costs minutes, so the tiers must
  be cheap before they are many.

## 2. How the cell composes its processes: pipelines where a later stage covers an earlier stage's weakness

Each line: stage, what it is weak at, which stage covers it, with the place. Error rates only where the text gives them
as a property of the mechanism.

**2.1 Copying DNA (R, DR).**
1. Priming: primase plus the priming polymerase start every fragment; slow (rate-limiting initiation), not processive,
   no working proofreading (R, "Human Primosome", Figure 28 "Exo*"). Covered by: removal of the whole primer as a flap
   and its replacement by an accurate polymerase, then ligase (R, "Eukaryotic DNA polymerases"). *The sloppy part is
   made to be discarded.*
2. Base selection by the replicative polymerase: limited by how different right and wrong pairs look. Covered by: the
   exonuclease subunit that clips a mismatched end in editing mode (R, "DNA Polymerase III"); the same two-step logic
   gives 10^-4 x 10^-3 in RNA polymerase III (BN-err).
3. Proofreading sees only the base just added. Covered by: mismatch repair behind the fork, which needs the new-strand
   label (methylation lag or unsealed nicks) and gives 20-400-fold (DR, "Mismatch Repair").
4. All three are local and cannot see a stretch left uncopied or a fork that died. Covered by: dormant licensed origins
   fired near stalled forks, the converging fork (R, "Replication Initiation", "Replication Fork Barriers"), restart at
   the abandoned fork (R, Figures 8 and 10), and the G2 checkpoint that will not enter mitosis until all is replicated
   and undamaged (OS-cc; DR, "Cellular Stress").
5. A lesion met before repair stalls the fork, which can break. Covered by: translesion polymerases that copy past it,
   error-prone, and repair later (DR, "Error-Prone Bypass").

**2.2 Making protein (KP, PS, PD, BN-err).**
1. tRNA charging: errors here poison every use; guarded hardest, about 10^-6 (BN-err).
2. Initiation: a wrong start ruins the whole product; checked by its own kinetic checkpoint (initiation factors IF3 and
   IF1, "the last kinetic checkpoint of translation initiation fidelity", PS, "Prokaryotic Initiation", step 9).
3. Codon selection: equilibrium discrimination alone gives about 10^-2 (KP 9.2.1). Covered by: an irreversible GTP
   hydrolysis that separates initial selection from proofreading (PS, "Prokaryotic Elongation"; KP 9.2.2), giving the
   observed 10^-4 to 10^-3 per codon (BN-err).
4. Folding: covered as it is made, the next stage starting on the front of the chain in the exit tunnel (PD).
5. Stalls at hard sequences: covered by a specialised rescue factor (EF-P) (PD).
6. Faulty or unneeded proteins that escape: covered by specific E3 recognisers tagging them and the gated proteasome
   destroying them (PD, "Proteasome").

**2.3 Dividing the cell (OS-cc, DR, R).** Licensing in G1 (all potential origins; no copying) → G1 checkpoint (commit,
irreversible) → S (firing a subset; no re-licensing) → G2 checkpoint (all copied, not damaged) → spindle checkpoint (every
chromosome attached) → irreversible separation → cyclin destruction (the ratchet). At any point damage → sensors →
cascade → halt and choice of repair → apoptosis if repair fails. Weakness covered: each phase's own work is local and
cannot see the whole; the checkpoint before each irreversible step sees the whole.

**2.4 Choosing a repair (DR).** Sensor by kind of damage → base excision (one specific enzyme, fast) / nucleotide
excision (generic sensors, a cut-out patch) / transcription-coupled (where production is blocked) / end-joining (no
template, sloppy) or recombination (template, accurate). Weakness covered: no single repair handles all faults; the
accurate one exists only when a right copy does, and the sloppy one covers the time when it does not.

**2.5 Running a pathway (MR).** Committed step regulated by the end product → the rest flows. Weakness covered: no
controller is needed to match supply to demand; opposing pathways are kept from running at once. E2 (MCA): the
regulated step is not necessarily the one that holds control; control is shared and moves (E14), and what covers the
designer's intuition about "the rate-limiting step" is measurement by perturbation (14.3).

**2.6 Answering a target nobody anticipated (IM; E2).**
1. Repertoire made in advance by random combination of a few parts; weak: almost every variant is useless for a given
   target, and some attack the body itself. Covered by the selections that follow.
2. Positive selection: a variant that cannot work through the shared molecule (MHC) dies. Covers: variants that could
   never act.
3. Negative selection where only self is present (bone marrow, thymus). Covers: self-reactive variants. Weak: only
   self that is present there is tested.
4. Receptor editing. Covers: discarding a cell whose fault can be remade cheaply.
5. Clonal selection by the actual target. Covers: which of the many variants fits.
6. Confirmation by a helper selected against the same target. Covers: a single selector's false positive; a binder
   without help is removed.
7. Clonal expansion. Covers: too few cells to act.
8. Near variation and re-selection during expansion (affinity maturation). Covers: the first fit is weak.
9. Suppression of escapes (Treg). Covers: what slipped through 2 to 6.
10. Memory cells. Covers: the slowness of the first response, the next time.

**2.7 Assembling a genome from pieces whose places are unknown (AS; E2).** Overlap: an index drops most pairs cheaply
(weak: exact only), then alignment checks the rest with mismatches allowed (dear; covers the index's rigidity) → layout:
remove inferable edges, emit non-branching stretches as contigs, prune branches that end abruptly as errors (covers the
mess of the overlap graph and many single-read errors; weak at repeats, where it stops) → consensus: a majority vote per
position over the covering reads (covers each read's own errors; weak where coverage is thin) → scaffolding with
longer-range information (covers the breaks at repeats). In the de Bruijn form: error correction first (covers the
graph's fragility to errors) → the graph and its walk (fast, small; weak: loses which pieces belonged together) →
refinement and scaffolding (cover the loss of coherence and the repeats).

**2.8 Copying faster than one round allows, and coupled stages (BN-rep, BN-txtl; E2).** Fork speed fixed → nested rounds
started before the current ends (covers division faster than one copy). Transcription and translation at matched rates
→ run coupled; where not, the message moves away and is translated later (decoupled through a pool); the ribosome
behind the polymerase keeps it from pausing (the follower covers the leader's stalls); translation slowed to the
folding the product needs (the next stage sets the speed of the one before).

**2.9 Folding a new protein (CH; E2).** A chaperone at the ribosome (cheap; most chains need nothing more) → repeated
bind-and-release rounds (covers what the first tier left) → the closed chamber (dear, isolated; covers what several
rounds did not fold, without letting it clump) → destruction of what still fails (PD, the proteasome; covers the rest).
Overload of the whole → more capacity, unfolded chains sent to destruction, death if stress persists (covers demand
beyond capacity).

## 3. The mapping to a coding job done by model sessions

| mechanism | role in a coding job | what it needs to work | assumption that fails for sessions | verdict |
|---|---|---|---|---|
| licensing then firing (E1) | a cheap pass marks every potential start place; workers start at a subset; the rest are spares | each place's work is local once shared decisions exist | the cell copies a template; code is not in one until the shared decisions are made | carries over **changed**: only after a template step |
| forks meet anywhere; neighbour finishes a stalled stretch (E1) | no fixed partition; workers advance through places and stop at others' claims | an order of places and a visible done-state | code places form a graph, not a line | **changed**: order along the code's dependency structure; a claim ledger |
| fragments, primer, ligase (E2) | small pieces; a quick disposable start; a join per piece at its seam, as it lands | seams fixed before the pieces | a code seam is semantic, not uniform | **changed**: join per piece at seams named in the template |
| processivity, recycled polymerase (E3) | one worker over a run of places in one area; a warm pool | identical, memoryless workers | a session slows and errs more as its window grows | **changed**: runs of bounded length |
| helicase coupled to polymerase | look-ahead kept just ahead of writing | | | analogy only; dropped |
| restart at the abandoned fork | a replacement starts from the partial work, not the brief | the state is in the artefact | none | carries over (common already) |
| kinetic proofreading (E4) | independent check layers multiply | each layer an independent chance | a model re-reading its own output is not independent | **changed**: layers of different kinds |
| error budget by inheritance (E4, E8) | dear checks on shared decisions, cheap ones on pieces | knowing what is inherited | none | carries over |
| checkpoints before irreversible steps (E5) | gates only at hand-out, landing, hand-back; specific watchers | waiting is cheap | a waiting session costs re-reads | **changed**: hold dependents only |
| new-strand label, repair from template (E6) | the diff marks new work; repair rewrites the new piece to the contract | the label | not free for sessions | carries over via version control |
| scanner blocked on correct material (E6) | a fixer may act only at a located failure | a local failure signal | design faults may have no local signal | **changed**: those go to the template step |
| specialised and transcription-coupled repair (E6) | per-fault fixers; the blocked worker reports | faults distinguishable | none | carries over |
| end-joining vs recombination (E6) | accurate repair only with a right copy; otherwise marked as a guess | a right copy | new code often has none | carries over as a rule to say which |
| translesion bypass (E6) | a marked placeholder and go on; repair later | the marker | an unmarked placeholder ships | carries over with a marker that blocks the hand-back |
| E3 tagging and proteasome (E7) | many narrow detectors; one gated remake path | remake is cheap | remake costs minutes | **changed**: detectors cheap and early |
| folding in the exit tunnel (E7) | the next stage runs on the front of a piece | a partial product is meaningful | partial code may not compile | **changed**: per finished function |
| locked decoding centre (E7) | an always-accepting reviewer is harmful | | | carries over as a warning |
| feedback at the committed step (E9) | backlog at the end throttles hand-out | a measurable backlog | none | carries over (backpressure) |
| futile cycles (E9) | no two workers undoing each other | | | carries over |
| nuclei divide without cytokinesis (E5) | workers share one checkout in the fast phase, separate later | rare collisions (1.7 % of files written by more than one thread, count 15) | shared text can be overwritten (library board, w1-0400 to w1-0407) | open; a hypothesis for session D, not a finding |
| repertoire made in advance, clonal selection (E10) | k whole candidate templates side by side; keep the one that fits | a selector built from the target before the product | variants are few, dear and correlated (same model, same context) | **changed**: small k, diversity made on purpose |
| affinity maturation (E10) | vary the winning template near itself and select again | a graded fit, not pass or fail only | none beyond E10's | carries over |
| memory cells (E10) | keep a winning template per codebase for the next similar job | similar jobs recur | jobs vary more than antigens recur | open; measure how often a kept template matches |
| positive, then negative selection where only self is present (E11) | build against the contract; then the existing tests on the base line | a complete "self" set | test suites cover part of what must not change; some codebases have none | **changed**: say per job how complete; build a behaviour snapshot where there is none |
| linked recognition by a separately selected helper (E11) | an acceptance check written from the request by a session that did not write the variant | the second selector chosen against the target, not against the variant | none | carries over |
| receptor editing (E11) | edit a variant whose fault is local and cheap before discarding it | a located fault | none | carries over (as E6, E7) |
| suppression of escapes by Treg (E11) | a final check for what slipped through, not relied on alone | | | carries over |
| overlap as the join (E12) | each piece sees across its seams; join by agreement on the overlap | the overlap is in both pieces | none | carries over (N14) |
| repeats foil assembly; leave the join open (E12) | similar places: anchor each piece in its unique context; report an ambiguous join, do not merge it | unique context exists | code places carry their path, so only semantic repeats remain | **changed**: for pattern edits and near names |
| consensus by coverage (E12) | two writers of a small inherited seam, joined only if they agree | one right answer and enough coverage | sessions are dear; two right answers may differ | **changed**: only at template-fixed seams |
| greedy merge scores above the truth (E12) | the most plausible merge is not evidence of the right one | | | carries over as a warning |
| standard parts with agreed joins (idea only) | seams as typed interfaces with unique names; the join is mechanical | unique ends | none | carries over as an idea; no source read |
| barcodes and demultiplexing (E13) | one shared build and test run for many pieces; failures sorted back to the owning piece | a label on every change; failures local to one piece | interactions between pieces have no single owner | **changed**: split the pool when the label is ambiguous |
| labels designed with distance (E13) | names handed to parallel workers kept apart; near-miss references flagged | names written from memory | tool-read labels have no errors | **changed**: only for names a model writes |
| control shared, summation theorem (E14) | per class of job, the share of time each stage holds; each lever bounded by 1/(1 - C) | a steady middle phase | a job is a transient | **changed**: serial-chain form for the whole job |
| negative control at a branch (E14) | more helpers can slow the job through a shared resource | shared resources modelled | none | carries over |
| elastic stages and one valve (E14) | every stage grows with its queue except the chosen committed step | spare capacity to move | starting a worker is dear (count 13) | **changed**: warm pool (N4) is the elastic capacity |
| nested replication rounds (E15) | the next phase's licensing and template beside this phase's pieces | the next phase independent of this one | phases of a job often depend on each other | **changed**: speculative, with a redo price |
| matched rates of coupled stages; reverse coupling (E15) | a checker right behind the writer only at matched rates; else a queue between | rates known | none | carries over |
| faster translation, folding errors (E15) | a writer pushed faster than its checker makes more errors | | | carries over as a warning |
| chaperone tiers (E16) | help a stuck piece by rising cost: own retry, rounds with a second session, a strong session in its own copy, remake | most work needs no help | tiers cost minutes, not molecules | **changed**: few, cheap tiers |
| aggregation (E16) | unfinished work landed where others build on it | | | carries over: keep it apart until it passes |
| unfolded protein response (E16) | overload: raise check capacity, shed the oldest failures, stop the job early; capacity ahead of a known large load | a measurable backlog | none | carries over |

The analogies that could not be made into something a session can do: helicase-polymerase coupling (dropped);
telomeres and the end-replication problem (no counterpart); chromatin and histone re-assembly behind the fork (no
counterpart found).

## 4. Candidate nodes for the kit's pipeline (from this field; not a design of the kit)

Each with what it must know and when, how it changes the shape of a job, its cost, what must stand beside it, and what
would have to be measured. Counted facts from `MEASUREMENTS.md`; nothing here has been run.

**N1. Licensing pass.** Before any writing, a cheap pass lists every place the change may touch and, per place, which
shared decisions it depends on (search, the code's own structure; a cheap model or a script, not the lead's turns).
Knows: the request and the codebase, at the start. Shape: the front becomes licensing (cheap, can itself run at many
places) plus a short template step; places, not files, become the unit, so the largest indivisible part shrinks. Cost:
its own time, and misses (a place not licensed cannot be fired; the cell answers with an excess of origins). Beside it:
N2, N3. Measure: the share of the final edit sites the list held (recall) and its time against the front's median 126 s.

**N2. Template step, guarded dearly.** The shared decisions made once (interfaces, names, the contract of each place)
and checked by two independent layers (one deterministic, one fresh reader), because every piece inherits them (E4,
E8). Shape: the job's serial part is this step and only this; after it, pieces are local. Beside it: N6. Measure: how
many pieces needed a template change after firing (the template's error rate), and the step's length.

**N3. Firing with a claim ledger and open boundaries.** Workers start at licensed places, claim each place as they take
it, carry on to the next unclaimed place in their area, and stop at another's claim; a stalled worker's unclaimed places
fall to its neighbours; spare places absorb stalls. "Once only" comes from the ledger. Shape: no partition is planned;
the tail after the slowest worker shrinks because its leftovers are taken. Beside it: N4, N5. Measure: duplicate claims
(must be zero), the tail after the last worker, idle workers while places remain.

**N4. Processive warm workers.** A worker keeps its context over a run of places in one area; a small warm pool takes
over a run whose worker is done or full. Counted basis: 44 s to the next new file for a working helper against 209 s to
a new helper's first write (count 13). Measure: time per place for warm against fresh workers, per place not per file;
the run length at which errors or time per place rise (the session's "falls off the track").

**N5. Join per piece at its seam.** As each piece lands, a cheap local check of the seams it shares with neighbours
(build or type check of the touched unit, the neighbour's tests), not one join at the end. Shape: problem (4) becomes
many small joins in parallel with writing. Measure: the share of final-check failures a seam check would have caught.

**N6. Layered independent checks, priced by inheritance.** The template gets two layers of different kinds; each piece
one deterministic layer; no fault checked twice by the same kind of check. Measure: whether layers miss the same faults
(independence), which decides whether a second layer is worth its time.

**N7. Located-failure repair on the new piece.** Fixers act only at a failing signal, on the new piece, from the
contract, by the ordinary writing path; specialised by kind of fault; called first where a worker reports itself
blocked. Measure: changes made by fixers to code that was passing (must be near zero); time from failure to fix.

**N8. Bypass marker.** A worker blocked on an open question writes a marked placeholder and moves on; a repair pass
resolves markers; a marker left at hand-back fails the hand-back. Counted target: a thread waiting alone on one command
is 15.8 % of W (count 15, item 3). Measure: the share of that waiting removed; markers unresolved at the end.

**N9. Gates only before irreversible steps.** The irreversible steps named (template frozen, landing into the shared
line, hand-back); each gate a set of specific watchers of one condition; dependents wait, independent work flows.
Measure: time held at gates, and faults found after a gate that it should have caught.

**N10. Backpressure at the committed step.** The rate of handing out new places is throttled by the backlog of landed,
unjoined pieces, without a coordinator turn. Measure: the backlog over time and whether workers idle or pile up.

**N11. One gated remake path.** Discard and rewrite from the template, allowed only for flagged pieces. Measure: the
redo cost per piece (count 2b gives 0.52 of a piece as a proxy) against the time detectors take.

**N12. Generate-and-select template (E10; E2).** k candidate templates made side by side by sessions started differently
on purpose (decomposition, first files read, stated approach, model), each judged by N13; the winner, refined near
itself if it nearly passes, is the only one fired. Knows: the request and the licensing pass's list of places, at the
start. Shape: the serial template step becomes the slowest of k attempts plus selection, instead of one attempt and a
redo when firing shows it wrong; the first stretch of the job runs k-wide. Cost: k times the template's tokens; the
selection time. Beside it: N1 (the places to fit against), N13. Measure: how often one template needs a change after
firing (the single attempt's error rate, from N2); whether k variants fail on the same faults (if they do, the node gives
nothing); selection time against a template attempt's time.

**N13. Independent layered selector (E11; E2).** Built from the target before any variant exists: (1) builds against the
contract and the code it calls, (2) the existing tests on the base line, without the new work's own tests, (3) an
acceptance check written from the request by a session that writes no variant; edit a local fault before discarding;
a final check for escapes. Serves N12 and every landed piece (N6). Measure: faults each layer catches that the others
miss (independence); share of codebases where layer 2 is thin or absent, and the time to build a behaviour snapshot there.

**N14. Overlap-checked seams, ambiguous joins left open (E12; E2).** Each piece is handed out with a view across its seams
and its unique context; it lands with both sides of each seam; the join is an agreement check on the overlap; a seam
whose agreement fails or whose place is ambiguous (a semantic repeat) is reported and held, not merged; at a few
inherited seams, two writers and a join only on agreement. Extends N5. Measure: final-check failures that an overlap
check would have caught; wrong-copy edits in places that repeat; time held at open joins.

**N15. Labelled pool check, sorted back (E13; E2).** Landed pieces queue; one build and test run covers many of them;
each failure goes back to the owning piece by its label; a failure with no single owner splits the pool. Shape: the
check's fixed cost per run is shared (board c1-0300, c1-0311); per-piece checks (N5) stay for what is cheap. Measure:
share of failures attributable to one piece; run cost against per-piece runs; time a piece waits for its pool.

**N16. Control map and elastic stages (E14; E2).** Part design rule, part running node. Design: per class of job, the
share of time each stage holds (from counts: count 15, `ceiling.txt`) and where it moves after each node; no node is
chosen without its bound 1/(1 - C). Running: watch the queue in front of each stage; move warm workers (N4) to the stage
whose queue grows; keep one valve only (N10). Measure: queue lengths over a job; whether adding helpers ever lowered the
job's rate (negative control through a shared resource).

**N17. Overlapped phases (E15; E2).** When a job has phases, the next phase's licensing and template start beside this
phase's pieces; if the next phase depends on this phase's outcome, it starts on the expected outcome and is discarded
on a mismatch. Shape: the front of a later phase leaves the critical path (the ladder's "front beside the pieces",
3.08 to 3.64). Measure: share of jobs with independent phases; discard rate and its redo cost where they are not.

**N18. Names handed out with distance (E13; E2).** The template's new names for parallel workers are kept apart; a
reference near a valid name but not equal to it is flagged. Small and cheap; measure: near-miss references caught.

**N19. Tiered help and overload response (E16; E2).** A stuck piece climbs tiers of rising cost (own retry at the located
failure; a few rounds with a second session; a strong session in its own copy; remake), each tier taking only what the
one before left; unfinished work stays out of the shared line. On overload at the check: more check capacity, then shed
the oldest failures to remake, then stop the job with a report; capacity started early when licensing shows a large
job. Measure: the share of pieces finished at each tier (the cell's first tier takes about 70 %; ours is not counted);
time a piece spends climbing; jobs stopped by overload.

How these change the four limits the brief names: (1) work starts in one place: N1 to N3 make the serial start only the
template step, and N12 runs that step k-wide (N17 takes later phases' fronts off the critical path); (2) the smallest
piece is a file: N1 and N3 make a place the unit, and N15's labels let two workers share a file; (3) errors found late:
N5 to N8 catch them per piece, at the seam, from a located signal, N13 before a template or piece is used, N14 by
overlap; (4) one join at the end: N5 and N14 make joins per piece and checkable, N15 shares the check's run among pieces.
What none of them removes: the need for one coherent template. N12 shortens the time to a good one; it does not divide
it (section 5). N16 says, per class of job, which of these is worth its place.

## 5. Where the field stops: what the cell does not do that the kit would need

- **The cell parallelises copying, not designing.** Every massive parallel process read here is template-directed:
  replication, transcription, translation, repair from the sister copy. New information is made slowly and serially, or
  by generating variants and selecting (immune maturation, read by E2: E10, E11), and the variants are never joined into
  one product. Nothing in the cell makes one coherent new design out of many workers' parts. That is the kit's template
  step (N2). Generate-and-select runs it in parallel only as **a choice among whole templates** (N12), and only with a
  selector that exists before the product and is independent of the variants (N13); its price is k variants and the
  selection rounds, and the first answer is the slow one (days in the primary response, IM 13.1E).
- **Selection assumes a cheap, independent, numerous supply** (10^11 receptors, random joins); sessions are few, dear and
  correlated, so the diversity that makes selection work has to be designed in (E10).
- **Assembly's hard problem is unknown placement; code's places are written on the pieces.** What carries over is the
  overlap check at seams, consensus at a few seams, and the rule to leave ambiguous joins open (E12); the algorithms for
  placing reads do not.
- **Control analysis is defined at steady state and for small changes**; a job is a transient. Its whole-job form for us
  is the serial share of time on the critical path (E14).
- **Molecules are cheap, identical, memoryless, and wait for free.** Every mechanism above that relies on waste (an
  excess of origins, discarded primers, discarded correct molecules in proofreading) or on waiting (checkpoints) must be
  re-priced for sessions that cost minutes and tokens and pay to wait.
- **Joins are chemical and uniform.** A nick is the same everywhere; a code seam is not. The cell's cheap join rests on
  the template fixing the boundary.
- **Labels come free.** Methylation lag and unsealed nicks mark new work automatically; sessions must keep the label.
- **Independence comes free.** Thermal noise makes each look at a molecule a new draw; a model's second look at its own
  output is not.

## 6. Not read, not found (sessions E and E2)

- **Left by session E, done by its successor E2**: the immune system's selection (IM), assembly by overlaps (AS), pooled
  samples told apart by labels (LB), metabolic control analysis 14.2 to 14.4 (MCA), nested replication rounds and
  coupled transcription and translation (BN-rep, BN-txtl). Folded into E10 to E15, sections 2.6 to 2.8, the table and
  N12 to N18.
- **Left out on purpose (E2's brief)**: laboratory procedure of every kind: long DNA built from short pieces, pooled
  screens, methods for making or altering genetic material. Standard parts with agreed joins are written as an idea only
  (E12), with no source fetched.
- **Not read (E2)**: the germinal centre's cycle in detail (where variants are made and where they are selected, and the
  competition for limited help): the open teaching page found (a university pathology teaching site) answered with a
  wait-and-reload page, not got round; the publisher's hosted textbook section did not resolve; nothing here rests on
  the search summaries of that cycle. Chaperone triage was read after all (CH, E16), at the lane E session's request
  with the owner's words that the successor cover all the remaining reading. Fetched and not read: the
  immunity unit's memory, B-cell and T4-cell pages (`immune-kaiser-memory`, `-bcells`, `-t4`) and a course page on
  assembly (`assembly-nekrut`, built on the same decks as AS). MCA 14.5 (steady state, adaptation and homeostasis), not
  fetched.
- **AI-written parts of the MCA pages (E2)**: the learning goals, summaries and the "interactive graph and problems ...
  created using Claude" with their answers; nothing here rests on them.
- **Bot check:** NCBI Bookshelf (Alberts, Lodish, Cooper, Janeway) answered with a reCAPTCHA page; not got round. The
  open LibreTexts and Cell Biology by the Numbers copies were used instead.
- **Licence note:** the OpenStax page carries a notice that the book may not be "ingested into large language models"
  without its permission. One OpenStax page (OS-cc, cell-cycle control) was read before the notice was seen; it is
  paraphrased above, not quoted, and no further OpenStax page was used. The design session, being a model session,
  should not read it; the owner may.
- **AI-written parts of LibreTexts pages:** the "Learning Goals" and "Summary" blocks of the Jakubowski and Flatt pages
  say they were written by a Claude model; nothing here rests on them (quotes are from the body text). PS step 9 and the
  initiation checkpoint are from the body.

## 7. Reading ledger

Teaching sources read end to end or by whole section: 7 (R, DR, PS by its elongation and summary sections, PD, MR
14.1, KP, BN-err) plus 2 short slide or page texts (KPn, OS-cc). Papers opened: 0. All fetched 2026-12-01, under
`C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\E\`.

| short | source | folder | bytes (html; text) | read |
|---|---|---|---|---|
| R | Jakubowski and Flatt, Fundamentals of Biochemistry III, 24.1 DNA Replication (LibreTexts) | `jak-replication` | 314,149; 94,736 | all body sections; structure-viewer captions and the telomere end skimmed |
| DR | same book, 24.2 DNA Mutations, Damage and Repair | `jak-repair` | 265,578; 81,407 | damage response, mismatch, base and nucleotide excision, double-strand breaks, bypass (start); mutation types and damage chemistry skimmed; practice problems not read |
| PS | same book, 26.2 Protein Synthesis | `jak-protsynth` | 211,052; 49,014 | elongation and summary; initiation by its step list; termination skimmed |
| PD | same book, 26.3 Translational Regulation and Protein Degradation | `jak-protdeg` | 186,863; 33,008 | all |
| MR | same book, 14.1 Regulation of Metabolic Pathways (14.2 to 14.4 fetched, not read) | `jak-metreg` | 179,414 (14.1); 27,589 | 14.1 all |
| KP | Helsinki, Computational Molecular Systems Biology 2009, lecture 10, kinetic proofreading (after Alon ch. 9) | `helsinki-kp` | 162,246; 8,839 | all |
| KPn | Neher, Basel, slides on kinetic proofreading | `neher-kp` | 6,893; 1,641 | all |
| BN-err | Milo and Phillips, Cell Biology by the Numbers, error rate in transcription and translation | `bionumbers-error` | 88,315; 6,231 | all |
| OS-cc | OpenStax Biology 2e, 10.3 Control of the Cell Cycle (licence note in section 6) | `openstax-cellcycle` | 377,799; 15,772 | all |

Successor E2 (2026-12-01): teaching sources read end to end or by whole section: 7 (MCA as three sections of one
chapter, IM as three pages of one unit, AS as three decks of one course, BN-rep, BN-txtl, LB, CH). Papers opened: 0.
Lane E in all: 16 teaching sources, 0 papers. Rows below fetched 2026-12-01 by E2 into the same folder.

| short | source | folder | bytes (original; text) | read |
|---|---|---|---|---|
| MCA | Jakubowski and Flatt, 14.2 Basic Principles of MCA; 14.3 The Flux Control Coefficient; 14.4 Concentration Control and Elasticity Coefficients | `jak-metreg` | 225,627; 41,500 / 186,814; 32,598 / 166,621; 21,038 | body text of all three; AI-written parts excluded (section 6) |
| IM | Kaiser, Microbiology (LibreTexts, CC BY): 12.5 steps of adaptive immune responses; 13.1D generation of antibody diversity; 13.1E clonal selection and expansion | `immune-kaiser-steps`, `immune-kaiser-diversity`, `immune-kaiser` | 197,342; 30,566 / 141,951; 10,910 / 142,173; 7,440 | all |
| AS | Langmead, lecture decks: assembly and shortest common superstring; overlap-layout-consensus; de Bruijn graph assembly | `assembly-langmead` | 456,239; 23,830 / 431,960; 31,403 / 772,828; 26,827 | all; code and suffix-tree examples skimmed |
| BN-rep | Milo and Phillips, Cell Biology by the Numbers, "How long does it take cells to copy their genomes?" | `bionumbers-copytime` | 92,913; 7,751 | all |
| BN-txtl | same book, "What is faster, transcription or translation?" | `bionumbers-txtl` | 101,379; 12,633 | all |
| LB | DNABarcodes, Bioconductor vignette (concepts guide) | `labels-dnabarcodes` | 652,074; 14,488 | sections 1, 2.1 to 2.3 |
| CH | Jakubowski, Biochemistry Online, chapter 2D, protein folding in vivo | `chaperone-jak` | 20,642; 13,085 | all |
| (fetched, not read) | Kaiser 13.1F memory response, 12.3F B-lymphocytes, 12.3C T4-lymphocytes; a course page on assembly (BMMB554 lecture 8) | `immune-kaiser-memory`, `-bcells`, `-t4`, `assembly-nekrut` | 136,559 / 156,778 / 163,927 / 41,558 | not read |
