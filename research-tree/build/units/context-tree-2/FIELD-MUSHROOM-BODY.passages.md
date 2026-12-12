# Field file: the mushroom body of the fly's olfactory system (refuter b4b0f003, 2026-12-02)

**Read by me, at passages** (texts under `research-tree/build/teaching/context-tree/`; `FETCH-B.md`): Parnas, Manoim,
Lin 2024, "Sensory encoding and memory in the mushroom body", the section "Pattern separation by sparse odor coding
in Kenyon cells" and the opening of "Development and homeostasis of sparse coding" ("PML"); Litwin-Kumar and others
2017, "Optimal degrees of synaptic connectivity", summary and the first part of the introduction ("LK"); Dasgupta
and others 2018, "A neural data structure for novelty detection", significance, abstract and opening ("DSSN").
**Not read:** Lin and others 2014 (the experiments on the inhibitory neuron); the rest of the three texts,
including how sparseness is kept steady over time. **Not fetched** (a bot check stopped it): the paper that reads
the circuit as similarity-preserving hashing. So that reading rests here on MB5 and on DSSN's opening only.

His words: about fifty channels projected sparsely and at random onto a couple of thousand cells; one inhibitory
neuron lets only a few fire; the cap is global, not per bucket; "posting lists with a fixed sparsity budget,
enforced by competition, retuned as the workload shifts".

## Mechanisms

**MB1. Fan out, then fan in, and learn only at the last step.** About 50 input channels feed about 2,000 cells; each
cell "randomly selects about 6 of the 50" and sums them; the 2,000 converge on 34 output cells; "learning occurs by
modifying synapses from the expansion layer to the output layer". The wiring into the wide layer is "sparse,
approximately binary, and random" ("mostly random", with some channels over-represented). The classic theory
assumes these inputs "are random and not modified during learning". *Place:* PML; DSSN; LK introduction.

**MB2. Why widen: two separate gains.** (i) More dimensions: patterns that cannot be parted by a line in the narrow
layer can be parted by a plane in the wide one, and the learning rule at the output "is equivalent to drawing a
hyperplane". (ii) Sparse activity: one stimulus drove on average 59 % of the input cells and 6 % of the wide layer.
Only the cells a trained stimulus activates change their output; if a new stimulus shares them, it "would ...
inappropriately trigger a learned behavior". *Place:* PML.

**MB3. One global brake sets how many may be active.** Every cell of the wide layer excites a single inhibitory
neuron, which inhibits all of them; "as a result of this winner-take-all computation, only the top ~5 % ... of the
highest-rate [cells] fire". Sparseness also comes from high thresholds (a cell needs several inputs at once).
Without the brake responses are less sparse and the animals "are less able to learn to discriminate between similar
odors". *Rests on:* all candidates competing at once on one scale of strength. *Place:* DSSN; PML.
*Without the field's words:* for each input, a fixed small share of all index entries is set: those that match it
best; the share is enforced over the whole population by one feedback, not by a threshold per entry.

**MB4. Sparse, but not as sparse as possible.** One cell per stimulus "would only be able to encode as many odors as
there are [cells] (2000) and would not be robust to noise". And the same stimulus never arrives twice alike, so
recognising it needs overlap. "Sparse - but not extremely sparse - ... coding may strike a balance between
discrimination and generalization/robustness"; below about 10 % active, responses get "more variable between
trials". *Place:* PML.
*Counterexample this gives:* pushing the cap down buys specificity and loses recall of the same thing seen slightly
differently.

**MB5. Overlap between codes is kept on purpose: it carries likeness.** "Odors eliciting more similar [input]
patterns also elicit more similar [wide-layer] patterns", the same across individuals; the bias in the wiring
makes the likenesses that matter to the animal count. *Place:* PML.

**MB6. A filter for "have I met this", graded by likeness and by time.** One output cell's connections from the
cells of a stimulus weaken each time it is met, so its response to a familiar stimulus falls; a new stimulus like a
familiar one is "treated as partially familiar to the extent of the similarity"; connections from inactive cells
recover, so familiarity fades with time. The paper calls it a variant of a Bloom filter that "adjusts novelty
responses based on ... similarity ... and the time elapsed". *Place:* DSSN; PML.

**MB7. How many inputs a cell should take depends on whether those inputs learn.** With random, fixed inputs the
representation has most dimensions at a small number of inputs per cell, matching the anatomy: "sparse connectivity
is sometimes superior to dense connectivity". "When input synapses are subject to supervised plasticity, however,
dense wiring becomes advantageous." *Place:* LK, summary.

**MB8. Whether to tell two things apart or treat them as one is decided by the situation.** Trained with one of two
similar stimuli rewarded and the other not, the animals discriminate; trained on one only, they generalise.
*Place:* PML.

## Against his wording

MB1 and MB3 are his sentences. "Retuned as the workload shifts": the section on how sparseness is set and kept
steady exists in PML and was not read beyond its first lines; not confirmed by me.

## For sessions, this needs

A wide set of index entries each fed by a few features; a strength of match computed for all entries against the
present input; one cap on how many are set per input (MB3), placed where specificity and recall balance (MB4); a
decision elsewhere on whether the present need is to tell apart or to treat alike (MB8).
