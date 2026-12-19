# Account P13: published, engineered systems (step 2 of the kit's final-design round, 10 December 2026)

Reader P13. Field: published, engineered systems; existing account `research-tree/build/units/kit-redo/FIELD-PUBLISHED-SYSTEMS.md`.
Places are line numbers of the plain copy `text.txt` in each text's folder under
`C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\published-systems\`. Each text is written in its own
terms only: what the system does, with its law, sizes and conditions. No judgment, no design, nothing carried over. Under
rule 6 of the brief, laboratory procedure (amounts, temperatures, materials handling) is not written: where a figure is a
procedure figure, the entry gives its place and says it is left out.

| id | key | lines in plain copy | lines read | entries written |
|---|---|---|---|---|
| X-071 | lab-a-lab | 628 | 1 to 628 | 12 (P13-1 to P13-12) |
| X-070 | lab-chemos | 889 | 1 to 889 | 11 (P13-13 to P13-23) |
| X-080 | parabricks-pmc10230726 | 731 | 1 to 731 (1 to 107 and 616 to 731 are page furniture, front matter and references) | 8 (P13-24 to P13-31), each an addition to C10 |
| X-063 | plan-aizynthfinder | 417 | 1 to 417 | 11 (P13-32 to P13-42) |

What the existing account already held for these texts: `lab-a-lab`, `lab-chemos` and `plan-aizynthfinder` are named
only as "on disk and not read" (line 181 to 183); `parabricks-pmc10230726` is entry C10, read from the other copy of the
same paper (`parabricks-bmc-2023/text-from-xml.txt`), so its entries below carry only what C10 lacks or has differently,
under C10's name.

---

# X-071. Szymanski and others, An autonomous laboratory for the accelerated synthesis of inorganic materials (the A-Lab), Nature 624, 2023 (key `lab-a-lab`)

The text: the main article (lines 1 to 358), references (361 to 432), Methods (435 to 575), code and data availability,
acknowledgements and author contributions (558 to 616), captions of Extended Data Figs. 1 to 3 (617 to 628). Figures
come through as scattered labels (lines 61 to 83, 130 to 169, 212 to 234, 287 to 309); only their captions are used.

## P13-1. The closed loop: compute targets, propose recipes from the literature, run by robot, interpret by model, re-plan by active learning (X-071 lab-a-lab)
- What it is: a fixed sequence of stages, each automated, joined into a loop. Targets come from computed stability data;
  "the A-Lab generates synthesis recipes using ML models trained on historical data from the literature and then
  performs these recipes with robotics"; products are characterised and "two ML models working together" analyse them;
  "When synthesis recipes fail to produce a high target yield, active learning closes the loop by proposing improved
  follow-up recipes" (lines 30 to 38). The paper names the result: "`expert systems' that show autonomy as an emergent
  quality by the sum of its automated components" (lines 333 to 335), "a modular workflow that can synthesize materials
  with minimal human input" (lines 336 to 338).
- Law: the stopping rule of the loop, "Experiments are performed under the guidance of this algorithm until the target is
  obtained as the majority phase or all synthesis recipes available to the A-Lab are exhausted" (lines 120 to 122); the
  threshold for leaving the literature stage, "If these literature-inspired recipes fail to produce >50% yield for their
  desired targets, the A-Lab continues to experiment using ... ARROWS3" (lines 115 to 120; Fig. 1 caption, lines 88 to 91).
- Sizes: 17 days of continuous operation; 57 targets; 36 made, a 63 % success rate (lines 15 to 16, 121 to 123);
  353 experiments in 17 days (line 340); 105 of 353 recipes produced their target, "only 30%" (Fig. 2 labels lines 153 to
  154; lines 189 to 191); "a rate of >2 additional materials per day with minimal human intervention" (lines 355 to 356);
  the targets "span 33 elements and 40 structural prototypes" (line 39).
- Conditions: every target "new to the lab, that is, not present in the training data for the algorithms it uses to propose
  synthesis recipes" (lines 51 to 53); the experiments reported "represent the first attempts by the A-Lab to synthesize
  any of these targets" (lines 93 to 94); success counts an ordered or partly disordered version of the target (lines 104
  to 106). The authors: "we do not observe a clear correlation between decomposition energy and whether a material was
  successfully synthesized" (lines 178 to 180).
- Cannot do: the lab's choice of routes was "constrained to air-stable binary precursors"; "multistep heating, intermediate
  regrinding and expanded precursor selection" are named as system modifications still needed (lines 244 to 250);
  remedies such as longer or hotter runs or regrinding "are at present outside the domain of the A-Lab's active-learning
  algorithm" (lines 270 to 275).
- Depends on: P13-2 (targets), P13-3 (first recipes), P13-6 and P13-7 (interpretation), P13-8 (active learning), P13-5
  (control).
- Place: abstract and introduction, lines 11 to 53; "Autonomous materials-synthesis platform", lines 48 to 122; Outlook,
  lines 338 to 351.

## P13-2. Choosing the work list: a filter funnel over a computed database, with novelty checked against the literature (X-071 lab-a-lab)
- What it is: targets are found automatically by successive filters over a database of computed compounds, so that every
  item on the list is both predicted to be makeable and new. The screening algorithm "operates autonomously once given"
  four inputs (elements to consider, an upper limit on energy above the hull, the atmosphere, a threshold on reaction
  energies with the gases present) and "then scrapes the Materials Project and produces a list of candidate materials that
  satisfy these criteria" (lines 477 to 486). Novelty: "We first removed all compositions that appeared in SynTERRA, a
  text-mined set ... extracted from more than 24,000 publications" and any in a handbook (lines 458 to 463).
- Law: inclusion rule "predicted to be thermodynamically stable (at 0K) or very close to the convex hull (<10meV per atom)",
  marked "theoretical" (not in the experimental database) (lines 442 to 445; also lines 94 to 95); cross-referenced "with an
  analogous database from Google DeepMind" (lines 95 to 97).
- Sizes: Materials Project version 2022.10.28 (line 442); 432 candidates after the novelty filters (line 463); 146 stable
  in air (line 470); 57 chosen "for which precursors were readily available" (lines 470 to 472); 50 of the 57 predicted
  stable, 7 metastable (lines 206 to 208). (The exclusion lists of elements and material types, lines 446 to 455, and the
  air-stability conditions, lines 465 to 470, are laboratory scope; places given, not copied.)
- Conditions: "there are previous experimental reports of the same or closely related compositions for many targets ...
  However, these reports were not included in the algorithms" (lines 471 to 475). The last filter (availability and cost of
  precursors) "is done manually in the current version" (lines 486 to 491).
- Cannot do: the database "represents its compounds as ordered structures, even in cases where these materials may form in
  experiments with partial disorder ... ab-initio computations cannot represent partial atoms" (lines 99 to 104).
- Depends on: nothing else in the text; feeds P13-1.
- Place: lines 93 to 106; Methods "Materials screening", lines 439 to 491.

## P13-3. First proposals by analogy: rank known items by similarity to the target and walk down the ranking (X-071 lab-a-lab)
- What it is: for a new target, the first recipes are taken from the most similar known materials in a text-mined
  knowledge base, "mimicking the approach of a human to base an initial synthesis attempt on analogy to known related
  materials" (lines 108 to 113). "the initial recipe is selected on the basis of the most common precursors in the
  knowledge base. We then transition to a similarity-based strategy"; "Subsequent recommendations are implemented by moving
  down the list of known materials ranked to be most similar to the target" (lines 497 to 505, then 435 to 438: the plain copy
  puts the column break out of order). A gap is filled by a second model: when the reference's inputs "do not cover all the elements in the target,
  we use a masked precursor completion model" (lines 435 to 436). A second model then proposes the one operating parameter
  for each recipe (lines 440 to 448).
- Law: similarity is "the cosine similarity between their encoded vectors", the vectors from "a synthesis-context-based
  encoding model" (lines 500 to 503).
- Sizes: "up to five initial synthesis recipes" per target (line 108); a knowledge base of 33,343 procedures from 24,304
  publications (lines 496 to 497); 30 of the 36 successes came from these literature recipes (lines 182 to 184).
- Conditions: the recipes "were more likely to succeed when the reference materials are highly similar to our targets
  (Supplementary Fig. 3), confirming that target `similarity' is a useful metric" (lines 184 to 187). "precursor selection
  remains a highly nontrivial task, even for thermodynamically stable materials" (lines 188 to 189).
- Cannot do: only 30 % of all recipes tried produced their target (lines 189 to 191).
- Depends on: P13-2 (the target list); P13-4 (the batching choice applied to its proposals).
- Place: lines 108 to 117, 182 to 194; Methods "Synthesis recipes from text-mined knowledge", lines 493 to 505, 435 to 454.

## P13-4. One shared setting per target so that all its proposals fit one batch (X-071 lab-a-lab)
- What it is: the parameter model would give each recipe its own setting, but the lab fixes one per target so that the
  recipes of a target run together. "Although the proposed synthesis temperature is dependent on the precursors, not just
  the target, it may vary for each recipe. However, to maximize the efficiency with which the A-Lab operates, we chose to
  use one fixed temperature for each target ... This allowed all such precursor sets to be batched in a single furnace"
  (lines 448 to 454).
- Law: the shared setting is "calculated by averaging the proposed synthesis temperatures for the top five precursor sets
  recommended for a given target" (lines 451 to 453).
- Sizes: top five proposals averaged (line 453); the processing stage has "four box furnaces" (lines 96 to 97, 462),
  "Heating is performed in batches, with each furnace containing up to eight samples" (lines 486 to 488), so up to 32
  samples in heating at once (4 x 8, computed here from the two figures). (The heating programme itself, lines 488 to 495,
  is procedure; not copied.)
- Conditions: none stated beyond the efficiency reason.
- Cannot do: none stated.
- Depends on: P13-3.
- Place: Methods, lines 440 to 454, 484 to 495.

## P13-5. Stations joined by transfer arms and a control computer with a job interface; faults handled at one station without stopping the rest (X-071 lab-a-lab)
- What it is: the lab is "three integrated stations for sample preparation, heating and characterization, with robotic arms
  transferring samples and labware between them" (lines 124 to 125, 93 to 95). "The operations of the lab are controlled
  through an application programming interface, which enables on-the-fly job submission from human researchers or
  decision-making agents" (lines 99 to 102). Results go back to a central server: weight fractions "are reported to the
  management server of the A-Lab to inform subsequent experimental iterations" (lines 114 to 117). Communication: "A local
  area network (LAN) is built to connect all the pieces of the A-Lab with a control computer"; "only the control computer
  has access to the internet, whereas the LAN is isolated from it" (lines 625 to 628). Supplies and faults are dealt with
  locally: refilling "can be performed without stopping the workflow of the lab. Similarly, hardware exceptions can be
  handled manually in the affected station without interrupting operations in the rest of the lab" (lines 510 to 514).
- Law: none stated as a formula.
- Sizes: "The average exception rate across all stations in the A-Lab is about 3.9% over 1.5 years of operation" (lines
  515 to 516); two collaborative arms plus a central arm and a rail (lines 459 to 468, Extended Data Fig. 2 caption lines
  621 to 624); one measurement takes an 8-min scan (line 509).
- Conditions: consumables are "manually loaded before starting a new experimental campaign" (lines 471 to 475); sample
  holders "must be cleaned manually when the lab has depleted its stock" (lines 509 to 510).
- Cannot do: the manual steps named above are outside the automation.
- Depends on: none in the text.
- Place: lines 93 to 102, 114 to 117, 124 to 125; Methods "Robotic synthesis and characterization", lines 456 to 517;
  Extended Data Fig. 3 caption, lines 625 to 628. Detail is in Supplementary Notes 9 and 10 (not in this text).

## P13-6. Reading each result with an ensemble whose agreement is the confidence (X-071 lab-a-lab)
- What it is: the phases in each product and their fractions are estimated by "probabilistic ML models trained on
  experimental structures" (lines 104 to 107); a convolutional network is run as an ensemble at inference so that its
  answer carries a confidence.
- Law: "we apply Monte Carlo dropout to create an ensemble of 100 networks with 50% of their connections randomly excluded.
  The final prediction is taken as the phase that seems most frequently in the ensemble and its associated confidence is
  defined as the fraction of models that predict it" (lines 527 to 532).
- Sizes: six convolutional layers, three fully connected layers, dropout 50 % (lines 523 to 527); ensemble of 100 (line
  529); "A unique model instance is trained on the chemical space defined by each target" (line 534); 200 simulated
  patterns per reference phase, with stochastic variations from known artefacts; 50 epochs (lines 539 to 544).
- Conditions: because the lab "is given no prior experimental reports for the target materials", the target's reference
  patterns are simulated from computed structures and corrected (lines 107 to 112, 537 to 538). "while the automated XRD
  interpretation may not identify multi-phase mixtures conclusively, it is generally reliable in identifying the majority
  phase, which is then used to guide synthesis optimization" (lines 187 to 189; again lines 323 to 326).
- Cannot do: "there remains ample room for improvement in the automated interpretation ... Algorithms that can more
  effectively account for impurity phases" and further measurement kinds are named as needed (lines 326 to 331).
- Depends on: P13-7 confirms its output.
- Place: lines 104 to 117, 184 to 189; Methods "Phase analysis", lines 519 to 544.

## P13-7. A second, independent check confirms the first, a human looks when the fit is poor, and an after-the-fact review that does not feed decisions (X-071 lab-a-lab)
- What it is: three layers of checking on each result. (1) Automatic confirmation: "For each sample, the phases identified by
  ML are confirmed with automated Rietveld refinement" (lines 112 to 114), done by "An agent with two deep neural networks
  (actor/critic) ... trained using reinforcement learning" that "decides which parameters to refine and/or reset ... with the
  objective of minimizing the difference between the calculated and the experimentally observed patterns" (lines 546 to
  559). (2) Escalation: "When the automated refinement gives a poor fit, manual analysis is performed" (line 561).
  (3) External validation: "we manually performed Rietveld refinement on the XRD data ... This reanalysis served only as
  external validation of the claimed synthesis outcomes, and therefore did not contribute to A-Lab's decision making"
  (lines 571 to 575); in it, "a satisfactory fit ... can be obtained only when the target is included in refinement" for each
  of the 36 (lines 178 to 182), and alternative phases were tried against the target's fit (lines 506 to 512).
- Law: the success test in review, alternative known phases are fitted and "the quality of their fit to the experimental
  pattern was compared with the quality of the target's fit" (lines 506 to 510).
- Sizes: of the lab's own claims, 36 confirmed; four more "originally reported by the A-Lab, but manual reexamination deems
  inconclusive from XRD alone" (40 of 57 claimed) (lines 193 to 197; Fig. 2 caption lines 173 to 175).
- Conditions: refinement order is fixed for initialisation ("background, followed by the scale factor and sample
  displacement") and free afterwards (lines 551 to 556).
- Cannot do: a confirmed fit "does not necessarily imply the target was made with high purity" (lines 182 to 184).
- Depends on: P13-6.
- Place: lines 112 to 117, 178 to 197; Methods, lines 545 to 575, 506 to 515.

## P13-8. Active learning over a shared store of observed pairwise steps (ARROWS3) (X-071 lab-a-lab)
- What it is: when the first recipes fail, the next ones are designed from what was observed. Two stated hypotheses:
  "(1) solid-state reactions tend to occur between two phases at a time (that is, pairwise) and (2) intermediate phases that
  leave only a small driving force to form the target material should be avoided" (lines 200 to 204). From each run "the
  algorithm determines which pairwise reactions occurred and records them in a database that is referred to throughout all
  other experiments performed by the A-Lab" (lines 542 to 544); "In subsequent iterations, ARROWS3 gives priority to sets of
  precursors containing pairs of phases that are expected to form the desired target, while avoiding pairs that form
  unwanted impurities" (lines 544 to 547). New sets substitute "at least one precursor involved in the unfavourable pairwise
  reaction" (Fig. 3 caption, lines 238 to 239).
- Law: priority by "a maximal thermodynamic driving force to form the target", "calculated as the free-energy difference
  between a target and its associated precursors", energies from the computed database with a learned correction (lines
  530 to 537). Each set is first tried at a lower setting so as "to reveal which intermediate phases lead to the formation
  of each impurity", then at "iteratively higher" settings "until the target is obtained with a yield exceeding 50% or until
  the temperature reaches TNLP" (lines 521 to 542; the offset and the step, lines 522 and 540, are procedure figures and
  are not copied here). Overall: "This process is repeated until the target is successfully obtained or until all the
  available precursor sets have been exhausted" (lines 552 to 554).
- Sizes: "88 unique pairwise reactions" identified in this work (lines 206 to 208); the active-learning cycle "identified
  synthesis routes with improved yield for nine targets, of which six had zero yield from the initial literature-inspired
  recipes" (lines 196 to 198); one case: the step left by an avoided intermediate was 8 meV per atom, the chosen route
  left 77 meV per atom, "an approximately 70% increase in the yield of the target" (lines 253 to 259).
- Conditions: needs the observed products of each run (from P13-6, P13-7); hypotheses (1) and (2) are the stated premises.
  "This precursor behaviour can, in principle, be learned when sufficient pairwise reaction data have been collected"
  (lines 263 to 267).
- Cannot do: see P13-1, "Cannot do".
- Depends on: P13-6, P13-7 (observations), P13-9 (pruning), P13-2 (computed energies).
- Place: lines 196 to 259; Fig. 3 caption, lines 236 to 242; Methods "Active-learning algorithm", lines 517 to 556.
  Further detail in Supplementary Notes 4 to 6 and 11 (not in this text).

## P13-9. Pruning by known outcomes: a proposal whose intermediate result is already in the store is not pursued further (X-071 lab-a-lab)
- What it is: because observed pairwise steps are stored, some outcomes can be inferred rather than run. "This database
  allows the products of some recipes to be inferred, precluding their testing; a recipe that yields an observed set of
  intermediates (already present in the lab's database) need not be pursued at higher temperatures, as the remaining
  reaction pathway is already known" (lines 209 to 210, 244 to 247).
- Law: "to avoid testing redundant synthesis routes for which different precursors form identical products, the algorithm
  checks whether the low-temperature ... intermediates obtained from a given precursor set differ from those obtained with
  previous (unsuccessful) recipes. If not, then no further experiments are proposed for that set of precursors" (lines 547
  to 553). Fig. 3 caption: "In cases in which the new precursor set leads to identical intermediates as a previously tested
  set, it is not explored at any higher temperatures" (lines 239 to 241).
- Sizes: "This can reduce the search space of possible synthesis recipes by up to 80% when many precursor sets react to
  form the same intermediates" (lines 247 to 249); Fig. 3e plots experiments needed to exhaust or succeed against search
  spaces of up to about 120 possible experiments (axis labels lines 220 to 233; caption lines 237 to 240).
- Conditions: holds "when many precursor sets react to form the same intermediates" (line 248).
- Cannot do: none stated.
- Depends on: P13-8 (the store).
- Place: lines 206 to 210, 244 to 251; Fig. 3 caption, lines 236 to 242; Methods lines 547 to 553.

## P13-10. Failure analysis by category, feeding back to the decision rules and to the source database (X-071 lab-a-lab)
- What it is: every target not obtained is put into a failure category, and each category is traced to the part of the
  system it implicates: experiment-side ("could be overcome through minor adjustments to the lab's decision-making", lines
  41 to 43) or computation-side ("inaccuracies in the computed stability of the target and therefore cannot be addressed by
  modifications to the experimental procedures", lines 280 to 282). "These examples demonstrate the ability of the A-Lab to
  provide important feedback to high-throughput computed datasets" (lines 332 to 333); the lab as "an experimental oracle
  to validate predictions" of the database (lines 342 to 344); "the remaining discrepancies between current predictions and
  their experimental outcomes is a crucial signal" (lines 347 to 350).
- Law: four failure modes, "slow reaction kinetics, precursor volatility, amorphization and computational inaccuracy"
  (lines 263 to 267); two categories, "experimental barriers (blue, 13 targets) and computational barriers (green, three
  targets)" (Fig. 4 caption lines 311 to 316).
- Sizes: 17 not obtained; 11 of 17 hindered by slow kinetics, each with steps of driving force below 50 meV per atom
  (lines 270 to 272); one excluded as metastable, 16 stable remain (lines 313 to 316); manual follow-up on two raised the
  rate to 67 % (lines 275 to 280); with the three computation-side targets excluded, "our total success rate would increase
  to 70% (38/54 targets)" (lines 333 to 336); three targets' computed energies "may be suspect owing to computational
  errors" (Fig. 2 caption lines 174 to 176).
- Conditions: the 67 % needs "in-line solutions" not yet in the loop (line 351).
- Cannot do: the computation-side failures cannot be fixed by the lab itself (lines 280 to 282).
- Depends on: P13-1, P13-7.
- Place: "Barriers to synthesis", lines 261 to 336; Fig. 4 caption, lines 311 to 316; Outlook lines 340 to 351.

## P13-11. A short fixed hold chosen for throughput, at a cost to purity (X-071 lab-a-lab)
- What it is: a fixed, short processing time per batch is a throughput choice; the paper names its effect on the quality of
  the result. "many of the samples contain prominent byproducts that likely result from incomplete reactions. The A-Lab used
  a short hold time of 4h during its syntheses, which could be extended and combined with intermittent regrinding to improve
  the phase purity" (lines 183 to 186).
- Law: none stated.
- Sizes: 4 h hold (line 185; also 492).
- Conditions: none stated beyond the above.
- Cannot do: see P13-1 "Cannot do" (multistep heating and regrinding not in the loop).
- Depends on: P13-4.
- Place: lines 182 to 186.

## P13-12. Training data kept apart from the test items; the open code of each component (X-071 lab-a-lab)
- What it is: the system's claim of novelty is guarded by keeping the targets out of the proposal models' training data
  (lines 51 to 53, 471 to 475; see P13-2). Each component is published separately: screening, recipe proposal (precursor and
  temperature), diffraction analysis, active learning (lines 569 to 584); all data, including patterns "refined with and
  without manual intervention" (lines 560 to 565).
- Law: none stated.
- Sizes: four separate code packages (lines 569 to 584).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P13-2 to P13-8.
- Place: lines 51 to 53, 471 to 475, "Data availability" and "Code availability", lines 558 to 584.

---

# X-070. Roch and others, ChemOS: An orchestration software to democratize autonomous discovery, PLOS ONE 15(4) e0229862, 2020 (key `lab-chemos`)

The text: abstract and introduction (lines 20 to 150), Results (152 to 505), Conclusion (507 to 542), Materials and methods
(544 to 613), supporting information, acknowledgements, author contributions (615 to 655), references (657 to 889).
Funding and competing-interest notes run in the left column of pages 1 and 2 (lines 40 to 96). Figures 1 to 6 survive as
captions only. Most implementation detail is placed in the S1 File, which is not in this text.

## P13-13. A central workflow manager over six independent modules, three of them required for the closed loop (X-070 lab-chemos)
- What it is: "ChemOS follows a modular architecture composed of a central workflow manager and six independent modules"
  (lines 154 to 155). Required for closed-loop work: "(i) AI algorithms for experiment planning, (ii) automation and
  robotics to execute experiments, and (iii) characterization equipment to assess the performance of the conducted
  experiment"; added for practicality: "(iv) databases for long-term data storage, (v) intuitive interactions with
  researchers, and (vi) online results analysis" (lines 155 to 160). Effect: "The modularity of ChemOS is a crucial element
  which decouples interdependent tasks. Consequently, ChemOS can be easily extended by incorporating additional modules, or
  new features specific to an existing module, without interfering with the established workflow" (lines 160 to 163); "the
  flexible architecture enables to update modules independently" (lines 518 to 521). The manager "coordinates the overall
  computational and experimental workflow, monitors experiments, administrates data collection, data storage as well as
  details about the configurations of the available automated laboratory equipment, potentially distributed across
  different physical laboratories" (lines 130 to 133).
- Law: the layers "common to any self-driving laboratories" are named as "database management, experiment scheduling,
  collection of experimental feedback, interaction with different learning procedures, and recommendations of experimental
  conditions for the robotics platform" (lines 117 to 125); "a substantial number of processes are common across them, or
  can be abstracted" (lines 117 to 118).
- Sizes: six modules, three required (lines 154 to 160; Fig. 1 caption lines 172 to 175); five applications (lines 35 to 36,
  140); the same core deployed "on several different Unix-like operating systems" (lines 146 to 149).
- Conditions: the paper contrasts this with "in-house developed software packages tied to the hardware and to the
  scientific procedure" in earlier laboratories (lines 109 to 112).
- Cannot do: "distinct scientific challenges require distinct and tailored self-driving laboratories" (lines 112 to 117);
  the version is "the beginning of a comprehensive software package" (lines 534 to 535).
- Depends on: P13-14 to P13-19.
- Place: Introduction lines 106 to 150; Results lines 152 to 177; Conclusion lines 509 to 521.

## P13-14. The planner sees only an abstract response surface; the hardware modules map it to the real procedure (X-070 lab-chemos)
- What it is: the learning module "designs experimental campaigns for the scientific procedures requested by the researcher.
  ChemOS abstracts experimental procedures to stochastic response surfaces, which describe the merit of proposed generic
  experimental conditions with respect to user preferences" (lines 181 to 184). "The robotics and characterization modules
  provide the mapping between the abstract response surfaces on which the learning procedures operate to the actual
  scientific procedures" (lines 196 to 197). Effect: "Since the robotics and characterization modules contain specificity
  about the available hardware, the learning module in ChemOS can be agnostic about actual scientific procedures and can
  thus be applied to different procedures simultaneously" (lines 204 to 206).
- Law: in the worked case, "The learning algorithms generate five values on the [0, 1] interval. ChemOS formats these five
  values into an eight dimensional array, according to the specific experimental layout used"; the hardware side re-scales
  them (lines 562 to 566). In the second case "The parameter values were obtained as normalized values from ChemOS, and were
  scaled to the appropriate ranges. The scalars were user-defined to restrict the values within reasonable ranges accessible
  by the hardware" (lines 611 to 613). The planner receives one number back: "ChemOS receives only the maximum norm distance
  between the target normalized RGB vector and the measure RGB (also normalized). The latter is minimized" (lines 571 to
  572).
- Sizes: four planners supported, "Phoenics, SMAC, Spearmint, and random search" (lines 189 to 191); five planner outputs
  formatted to eight positions (lines 562 to 563); six independent parameters in the second case (lines 457 to 458).
- Conditions: "For new applications, the communication protocol and interaction layers allowing to integrate the new
  hardware and/or characterization equipment within the ChemOS workflow need to be implemented manually. It is important to
  emphasize that this programming exercise is the only manual step to the deployment, and cannot be automated as the
  application programming interfaces (APIs) may vary from one automated platform to another" (lines 197 to 202).
- Cannot do: the integration step above cannot be automated (lines 200 to 202).
- Depends on: P13-13.
- Place: lines 179 to 206; Materials and methods lines 562 to 572, 599 to 613.

## P13-15. Separate databases for parallel reading and writing, each a first-in-first-out queue served when inputs and hardware are free (X-070 lab-chemos)
- What it is: experimental data and instructions are kept in database systems. "Efficient closed-loop experimentation is
  enabled by storing information in distinct databases which allows for parallelized reading and writing operations"
  (lines 210 to 214).
- Law: "All DBs operate on the first-in-first-out (FIFO) principle. Consequently, new requests are queued chronologically,
  and they are processed as soon as parameters and the robotic hardware are available" (lines 214 to 216).
- Sizes: "negligible computational overhead (see Sec. S1 File)" (lines 211 to 212); no figure in this text.
- Conditions: a request waits on two things, its parameters and the hardware (line 216).
- Cannot do: none stated.
- Depends on: P13-13.
- Place: "Databases for long-term data storage", lines 208 to 216.

## P13-16. One configuration file per session: procedures mapped to the available hardware automatically, several run at once, the degree of autonomy set there (X-070 lab-chemos)
- What it is: "The modular implementation and the decoupling of individual tasks of the closed-loop experimentation process
  enable ChemOS to orchestrate multiple experimental procedures simultaneously at negligible computational overhead"
  (lines 249 to 251). "Individual experimentation sessions can be implemented by providing detailed information and feature
  selections for each of the modules in a single configuration file"; it holds the choice of learning procedure and
  communication channels and "informs ChemOS about the available automated experimentation platforms. Then, ChemOS
  automatically maps experimental procedures to the available hardware. Consequently, deploying ChemOS to new applications
  only requires to modify the configuration file" (lines 251 to 257). The level of human involvement is a setting: in the
  human-judged case "the ChemOS core was not modified to specifically suit this application. Instead, the degree of
  interaction was increased by simply modifying specifications in the configuration file" (lines 405 to 409).
- Law: none stated as a formula.
- Sizes: five applications run with the same core, "by only editing the configuration file" (lines 515 to 517).
- Conditions: the hardware integration of P13-14 must exist first.
- Cannot do: none stated.
- Depends on: P13-13, P13-14.
- Place: "Orchestrating experimental procedures with ChemOS", lines 247 to 259; lines 405 to 409, 515 to 517.

## P13-17. The closed loop as an adaptive campaign, against a campaign designed in advance (X-070 lab-chemos)
- What it is: "AI algorithms continuously learn from experimental results collected through real-time feedback to construct
  a model to hypothesize about the experimentation at hand. With new measurements, this model is refined to improve
  recommendations for the next experiment to run. This procedure defines the closed-loop approach" (lines 63 to 66). The
  contrast drawn: "in combinatorial chemistry, experimental campaigns are designed prior to starting the experimentation
  process, whereas the proposed approach has campaigns that adapt at every closed-loop iteration" (lines 69 to 72). One
  iteration in the worked case: the request is parsed, the learning module recommends an experiment, the robotics module
  maps it to hardware, the characterisation station measures, the result "compared to the target defined by the
  researcher", then the next recommendation (lines 276 to 281). One cycle in the second case: retrieve parameters, execute
  the sequence, clean, retrieve the measured value, "return of the integrated value to ChemOS" (lines 598 to 601).
- Law: the stated aim is "information-theoretic driven decisions to maximize knowledge acquisition in order to reach a set
  of predefined goals" (lines 66 to 68). Earlier closed loops: "grid search-based surveys, which identified the most
  promising starting points for a subsequent local optimization via different flavors of the simplex algorithm"; against
  them, "parameters evaluated from a grid are correlated, which might result in the omission of important features. In
  addition, grid search based methods require a substantial number of evaluations" (lines 84 to 90).
- Sizes: see P13-19.
- Conditions: the planners were given no prior knowledge: "By not supplying AI algorithms with any prior assumptions, the
  algorithms are enabled to discover solutions which can be beyond the researchers' expectations" (lines 366 to 368); in
  the first case the system "was not provided any information about the initial solutions and was not constrained to the
  number of solutions to use" (lines 288 to 291).
- Cannot do: none stated.
- Depends on: P13-14.
- Place: Introduction lines 63 to 94; lines 268 to 281, 364 to 373, 598 to 601.

## P13-18. The researcher as a module: requests, feedback and status through a message interface; a human rating as the measurement (X-070 lab-chemos)
- What it is: researchers interact through "a chatbot framework powered by a NLP module", which "processes new requests,
  filters and summarizes relevant results and customizes responses" (lines 223 to 227); it "classifies incoming messages as
  request or feedback" (lines 585 to 586). Researchers can "trigger new experiment from a distance, or to send commands and
  instructions at any point in the course of the ChemOS cycle. This includes requests for new experiments, status updates,
  or feedback in plain text messages" (lines 527 to 530); "Researchers can request a status report at any time" (line 244).
  When the objective is a human judgment, the human takes the place of the measuring station: the researcher "serves as the
  characterization module in the ChemOS cycle. A five-star rating system is used as feedback" (lines 391 to 393). The
  system sends "Order confirmations and notifications of completion" (lines 390 to 391).
- Law: none stated.
- Sizes: channels e-mail, Twitter (private and public), Slack, "multiple channels in one session" (lines 227 to 231);
  five-star rating (line 393); four researchers in one session (line 396).
- Conditions: "This integration is of utmost importance in processes requiring human approval" (lines 386 to 387). Result
  under a subjective objective: ratings "generally more positive ... towards the end", "However, we did not observe a strong
  preference for certain recipes as in prior applications. The outcome might reflect the subjective nature of the objective
  function due to the large differences in the taste among the researchers" (lines 398 to 403).
- Cannot do: graphical interfaces "raise the deployment obstacles as researchers need to acquaint themselves with the
  interface first" (lines 221 to 222), given as the reason for the message interface.
- Depends on: P13-13, P13-16.
- Place: "Interaction with researchers", lines 218 to 231; lines 377 to 409, 523 to 530, 584 to 588.

## P13-19. Online analysis of results during the run (X-070 lab-chemos)
- What it is: an analysis module "to process, summarize and visualize the results obtained from measurements", so that
  researchers can "quickly perceive the progress of the current experimentation" (lines 235 to 237).
- Law: what it computes: "the generation of time traces, runs statistics on repeated experiments, computes higher-level
  objectives from lower-level experimental observations and visualizes the search space of the experimental procedure"
  (lines 237 to 244).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P13-15.
- Place: "Online analysis of experimental results", lines 233 to 245.

## P13-20. Control across distributed platforms through a master platform; remote unattended runs (X-070 lab-chemos)
- What it is: the experiments were "controlled on and synchronized across three distinct physical platforms: (i) a master
  platform hosting ChemOS and the learning procedure, (ii) an automated robotic platform ..., and (iii) a characterization
  platform"; links between them by a file-synchronisation service and by secure copy; "All communications are supervised
  and instantiated by ChemOS from the master platform" (lines 268 to 276). In the remote case the hardware "is located in
  Vancouver, Canada, and controlled by ChemOS in Cambridge, USA"; "The workflow is fully controlled by ChemOS and does not
  require human intervention"; command line locally, Slack remotely, file synchronisation to the robot (lines 421 to 433;
  also 601 to 602). On the robot side, parameters become "a sequence of arm movements, pump manipulations, and valve
  switches. The commands in that sequence are function calls of Python class instances specific to the physical object being
  manipulated" (lines 604 to 609).
- Law: none stated.
- Sizes: "Each ChemOS session is set up for a total of 100 autonomous experiments over a time period of about seven hours";
  "two sessions accumulating a total of 1400 data points" (lines 433 to 435). (The paper gives no account of how 100
  experiments per session relate to 1,400 data points in this text; details are put in the S1 File, line 436.)
- Conditions: none stated beyond the links named.
- Cannot do: none stated.
- Depends on: P13-13, P13-14.
- Place: lines 261 to 281, 418 to 436, 590 to 613.

## P13-21. Budgets and outcomes of the closed loop on small searches; exploration and exploitation visible in the spread of chosen points (X-070 lab-chemos)
- What it is: the planners were run under a fixed budget of experiments per session and compared with an uninformed
  search. "The uniform random searches of the parameter space represent an uninformed exploration of the parameter space as
  acquired knowledge is not taken into account" (lines 466 to 468). The planner's mode shows in the distances between the
  points it chooses: "While uniform random search appears to yield a unimodal distance distribution, the optimization
  algorithms show tendencies of favoring broader distance distributions with more parameter points at both smaller and
  larger distances"; "the acquisition function emphasizes either exploitation of the acquired data (small distances) or
  exploration of the parameter space (large distances)" (lines 472 to 477). Phoenics' modes: "in exploration mode, Phoenics
  samples parameters to gather knowledge where the algorithms has only limited information. In exploitation mode, however,
  Phoenics makes the best decision given current information and suggests parameters in the vicinity of the best performing
  experiment" (Fig. 2 caption lines 304 to 307).
- Law: pairwise distances between sampled points "computed with the L2 norm" (Fig. 5 caption lines 449 to 451).
- Sizes: 25 experiments per session with each of three planners in the first case (lines 293 to 294); in a five-dimensional
  search, "experiment 10 already yielding" 6.809 against a target of 7.0 and the closest, 7.001, at experiment 17 (lines 343 to
  346); in a second five-dimensional search the target was reached "Within only nine
  experiments" of 25 (lines 358 to 362); 100 experiments per run in the six-parameter case, where "all implemented
  optimization algorithms ... quickly find parameter points which yield peak areas larger than those encountered in the
  random search" (lines 462 to 470); 12 exploitation points pictured (Fig. 2 caption line 301).
- Conditions: no prior knowledge given (P13-17). The paper's own reading: "performing at an optimal number of experiments
  even without prior knowledge" (lines 364 to 366).
- Cannot do: none stated.
- Depends on: P13-14, P13-17.
- Place: lines 283 to 373, 462 to 477; Fig. 2 and 5 captions, lines 301 to 307, 445 to 451.

## P13-22. Comparing planning strategies on an emulator of the experiment instead of repeating the experiment (X-070 lab-chemos)
- What it is: "Since repeated executions of individual experiments are time and resource intensive, we assess the
  performances of individual experiment planning strategies in detail with an emulator constructed to reproduce the
  experimental surface. Specifically, we train a Bayesian neural network (BNN) to reproduce the response ... for any given
  parameter point" (lines 486 to 489).
- Law: the design-of-experiment baseline: "a full factorial grid is used initially to probe the search space and a second,
  refined full factorial grid is constructed based on the initial responses for an in-depth analysis of a subregion"
  (lines 494 to 497).
- Sizes: "averaged over 200 independent executions" (line 493). Outcome: "DoE is outperformed by the random search strategy,
  which can be attributed to the high-dimensional nature of the search space. In addition, spearmint displays a comparable
  performance. Only SMAC and Phoenics demonstrate significantly better average performance" (lines 497 to 501).
- Conditions: the emulator is trained on the real system's data (lines 488 to 491); the BNN's details are in the S1 File.
- Cannot do: none stated.
- Depends on: P13-20 (the data the emulator is trained on).
- Place: lines 482 to 501; Fig. 6 caption line 482.

## P13-23. Throughput held by keeping the orchestration overhead negligible through parallel handling (X-070 lab-chemos)
- What it is: "due to parallelization techniques, the negligible computing overhead rising from function queries, database
  requests and data parsing ensures a maximized experimentation throughput" (lines 530 to 532); multiple procedures at
  once "at negligible computational overhead" (lines 249 to 251); databases at "negligible computational overhead" (lines
  211 to 212).
- Law: none stated.
- Sizes: none in this text; each claim points to the S1 File.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P13-15, P13-16.
- Place: lines 211 to 212, 249 to 251, 530 to 532.

---

# X-080. O'Connell and others, Accelerating genomic workflows using NVIDIA Parabricks, BMC Bioinformatics 24:221, 2023, archive page PMC10230726 (key `parabricks-pmc10230726`)

The text: the archive page's navigation and author list (lines 1 to 107), abstract (108 to 117), Background (118 to 123),
Results with Table 1 (124 to 582), Discussion (583 to 599), Conclusions (600 to 601), Materials and methods (602 to 615),
supplementary, declarations, references and page furniture (616 to 732). The existing account holds this paper as C10
("One analysis moved onto graphics processors: where width pays and where it does not"), read from
`parabricks-bmc-2023/text-from-xml.txt`, where "the table ... came through with its columns mixed, and only figures restated
in the text are taken". In this copy Table 1 comes through one cell per line (lines 127 to 563) and can be read whole.
The entries below keep C10's name and add only what C10 lacks or has differently; places are lines of this copy.

## P13-24. C10, more exact: the whole width-against-time table, caller by caller (X-080 parabricks-pmc10230726)
- What it is: Table 1 gives, for each of six callers on three platforms, the processor-only run and the runs on 2, 4 and 8
  graphics processors: minutes, hours, cost in dollars, "Fold acceleration" and "% cost-savings" (header lines 127 to 137).
  The table's note: "AWS results presented here are for the p3 family with the NVIDIA Tesla V100 GPU, results for the p4
  family with the A100 GPU are shown in Additional file 1: Table S1" (line 565). The on-site rows (DGX) have time only.
- Law: fold acceleration = processor-only time over accelerated time (the column's values agree with this, for example
  2175.9 / 41.51 = 52.42 for one row; the text does not write the formula). Percent saving is cost saved against the
  processor-only run, negative where the accelerated run cost more (lines 294, 300, 306 and others).
- Sizes (minutes; fold in brackets; percent saving after the slash; cloud one = AWS V100, cloud two = GCP A100, on-site =
  DGX A100):

  | caller (lines) | platform | processors only | 2 GPUs | 4 GPUs | 8 GPUs |
  |---|---|---|---|---|---|
  | DeepVariant (138 to 208) | AWS | 1317.3, $29.9 | 145.16 (9.07) / 0.83 % | 97.07 (13.57) / 33.68 % | 42.19 (31.22) / 26.49 % |
  | | GCP | 1128, $32.9 | 156 (7.2) / 41.03 % | 72 (15.7) / 44.38 % | 42.6 (26.5) / 36.47 % |
  | | DGX | | 87.9 | 49.1 | 27.05 |
  | HaplotypeCaller (209 to 279) | AWS | 2175.9, $49.32 | 131.99 (16.49) / 45.41 % | 88.27 (24.65) / 63.49 % | 41.51 (52.42) / 56.21 % |
  | | GCP | 2328, $67.9 | 118.8 (19.6) / 80.12 % | 57.6 (40) / 79.23 % | 35.4 (65.8) / 74.23 % |
  | | DGX | | 64.6 | 39 | 24.4 |
  | LoFreq (280 to 350) | AWS | 180.2, $4.1 | 145.14 (1.24) / -625.07 % | 109.23 (1.65) / -445.68 % | 57.18 (3.15) / -628.55 % |
  | | GCP | 277.8, $8.1 | 155.2 (1.8) / -134.5 % | 110.9 (2.5) / -235 % | 61.4 (4.5) / -271 % |
  | | DGX | | 113.71 | 70.41 | 49.5 |
  | Muse (351 to 421) | AWS | 425.1, $9.6 | 65.17 (6.52) / -37.97 % | 61.35 (6.93) / -29.88 % | 22.27 (19.09) / -20.23 % |
  | | GCP | 621.8, $18.1 | 44.2 (14.1) / 70.1 % | 32.4 (19.2) / 56.2 % | 28.5 (21.8) / 22.9 % |
  | | DGX | | 36 | 23.84 | 22.7 |
  | Mutect2 (422 to 492) | AWS | 414.51, $9.40 | 28.4 (14.60) / 38.34 % | 21.54 (19.24) / 53.23 % | 28.6 (14.50) / -58.36 % |
  | | GCP | 487.7, $14.2 | 32.9 (14.8) / 71.63 % | 16.7 (29.3) / 71.29 % | 31 (15.7) / -7.06 % |
  | | DGX | | 19.17 | 17.2 | 23.4 |
  | SomaticSniper (493 to 563) | AWS | 391.9, $8.88 | 83.7 (4.68) / -92.28 % | 134.12 (2.92) / -208.11 % | 144.48 (2.71) / -746.54 % |
  | | GCP | 482.8, $14.1 | 84.8 (5.7) / 26.18 % | 69.1 (7) / -20.33 % | 100.5 (4.8) / -250.2 % |
  | | DGX | | 77.54 | 65 | 63.5 |

  Costs of the accelerated runs, in dollars, are at the same lines (for example SomaticSniper AWS 8 GPUs $75.17, line 517).
- Conditions: the text and the table differ in places, as printed. The text says somatic callers "ran faster with 4 versus 8
  GPUs for Muse on AWS (but not GCP), and for Mutect2 and SomaticSniper on both platforms" (line 570); in Table 1 (AWS =
  V100) Muse on AWS is fastest at 8 (22.27 against 61.35), and SomaticSniper on AWS is fastest at 2 and slows at 4 and 8
  (83.7, 134.12, 144.48). The Discussion says 4 faster than 8 "for Mutect2 (on all platforms) and SomaticSniper (on GCP)"
  (line 590), which the table rows show. The text's own headline figures (65.1x for HaplotypeCaller on AWS, 56.8x for
  Mutect2, 3.7x for LoFreq, line 570; 63 % with 4 GPUs on the p4, line 574) are from the A100 results of Table S1, which
  is not in this text. The LoFreq AWS 2-GPU cell (145.14 min, 2.42 h, $29.61) nearly repeats the DeepVariant AWS 2-GPU
  cell (145.16, 2.42, $29.61) (lines 148 to 150, 290 to 292); the text gives no comment. On-site, "the 8 GPU runs were
  the fastest for all algorithms except Mutect2" (line 581). Germline: "8-GPU runtimes were below 43 min for
  HaplotypeCaller and DeepVariant across both cloud platforms" (line 570).
- Cannot do: the somatic data are synthetic and "some of our findings could be artifacts of our somatic variant sampling
  design" (line 590; also in C10).
- Depends on: P13-26 (what the processor count was in each row), P13-28 (how each figure was recorded).
- Place: Table 1, lines 127 to 565; "GPU performance across cloud platforms", line 570; "GPU performance on the DGX", line 581.

## P13-25. C10, more exact: the value of a width, two definitions of the cost ratio, and the hourly prices behind it (X-080 parabricks-pmc10230726)
- What it is: cost per run is a machine's hourly price times the run's time, so a wider machine pays only if the run
  shortens more than the price rises: "Although GPU machines are much more expensive on a per hourly basis than CPU
  machines, the accelerated runtimes resulted in cost savings for most algorithms" (line 574); for the poorly fitted callers
  "the difference in runtimes was not sufficient to offset the extra GPU cost" (line 578). The best width is not one value:
  "results varied between variant callers on which numbers of GPUs were the fastest (ranging from 2 to 8); subsequently
  cost savings reflect a balance between speed and cost of a particular machine type that is not consistent between
  algorithms or cloud providers" (line 579). "Adding additional GPUs to the somatic runs resulted in minor improvements in
  runtimes (if any), but substantial increases in costs/hour" (line 579).
- Law: two wordings of the ratio in the text. In the Discussion: "we calculated a cost ratio metric by dividing the cost of
  the workflow by the xSpeedup for a GPU run when compared to the CPU run for that workflow. Thus, a lower cost ratio
  indicates a better value" (line 590). In the caption of Fig. 4: "Cost ratio is the ratio between cost per hour and fold
  speed-up" (line 593). (C10 gives the first only.)
- Sizes: hourly prices "for the northern Virginia region ... (at the time of writing)": the 8-GPU A100 machine on AWS
  "$32.8/h", the A100 machine type "from $12.24/h for a 4 GPU machine, to $24.5/h for an 8 GPU machine"; on GCP "from
  $7.4/h (2 GPUs) to $29.4.00/h (8 GPUs)"; processor-only "$1.36/h" on AWS against "$1.75" on GCP (line 579); the
  pre-installed image "at a cost of $0.30/h" (line 613). Savings on GCP: "up to 80% for HaplotypeCaller with 2 GPUs, 44% for
  DeepVariant with 4 GPUs, 72% for Mutect2 with 4 GPUs, 26% for SomaticSniper with 2 GPUs, and up to 70.1% for Muse with 2
  GPUs" (line 578); on AWS V100 "up to 63% for HaplotypeCaller with 8 GPUs and up to 21% for DeepVariant with 8 GPUs"
  (line 574). Best ratio: 8 GPUs for germline, "usually 2-4 GPUs" for somatic (line 590).
- Conditions: "As time goes on, these machine types will likely become less expensive" (line 579). For LoFreq and
  SomaticSniper "their high cost ratio suggests that it is not worth the extra cost to run these workflows using GPUs with
  the version of Parabricks we tested" (line 590).
- Cannot do: prices are one region at one time (line 579).
- Depends on: P13-24.
- Place: lines 574 to 579, 590, 593, 613.

## P13-26. C10, more exact: host processors per accelerator, fixed on the clouds, varied on site, and the uncontrolled count on one machine (X-080 parabricks-pmc10230726)
- What it is: each accelerator run also uses host processors, and their number changes the result. "On AWS and GCP the GPU
  machine types are preconfigured (and thus unalterable) with 12 CPUs/1 GPU, but on the DGX we were able to modify the
  number of CPUs for each run. We found that adding CPUs does decrease runtimes (increase performance), but that reduction
  of runtimes plateaued after 48 CPUs" (line 582). On the AWS A100 machine the count could not be held: "we ran the 8 GPU
  machine, but specified the number of GPUs to use in our Parabricks commands for the smaller numbers of GPU runs ... most
  analysis did not allow us to control the number of CPUs. For example, we ran HaplotypeCaller with 2 GPUs, but 96 CPUs,
  compared with on GCP where the machine had 2 GPUs and 24 CPUs" (line 612). Effect stated: "execution time differences
  between the two cloud platforms were biased towards AWS for some algorithms (DeepVariant and LoFreq with 2 GPUs) that
  were able to take advantage of the additional CPUs and memory of the larger GPU machine" (line 570).
- Law: 12 host processors per accelerator on the clouds (line 582); plateau after 48 (line 582).
- Sizes: GCP machines: 2 A100 with 24 vCPUs and 170 GB, 4 with 48 vCPUs and 340 GB, 8 with 96 vCPUs and 680 GB (line 609);
  on-site test for HaplotypeCaller at 8 GPUs "using 24, 48, 96, and 124 CPUs" (line 615); AWS V100 machines: 4 GPUs with 32
  host processors, 8 GPUs with 96 (line 613), which "allowed us to directly compare 4 and 8 GPU machines with equal CPU
  numbers between AWS and GCP" (line 613). A100 against V100 on AWS at 8 GPUs: "less than a minute for DeepVariant and 8 min
  for HaplotypeCaller", and "The 8 GPU p3 machine also uses newer Intel CPU processors, which may explain some of this
  difference" (line 594).
- Conditions: "comparisons between the 2 and 4 A100 GPU machines on GCP/AWS were not precise" because "2 and 4 GPU machines
  were not available" on AWS (line 570). Future work named: "quantify CPU plateaus of each variant caller" (line 588);
  "investigate the relative impact of the GPUs versus CPUs" (line 594).
- Cannot do: the plateau is measured for one caller only (line 615).
- Depends on: P13-24.
- Place: lines 570, 582, 588, 594, 609 to 615.

## P13-27. How the processor-only baseline was built: the same workflow steps, each tool at its own thread setting (X-080 parabricks-pmc10230726)
- What it is: the comparison run is a custom workflow "following best practices for each tool and exactly matching the
  workflows used by Parabricks" (line 604), and each "Parabricks tool was compared to a compatible CPU command as listed in
  the Parabricks 3.7 documentation" (line 606). The baseline's own parallel width differs by tool: some steps run with
  threads set to the machine's processor count ("'threads' flag = $CPUs", "-native-pair-hmm-threads = $CPUs",
  "-num_shards = $CPUs", lines 604 to 605), while "SomaticSniper ... was run ... with single threading" and "Muse v.2.0 was
  run with two steps ... with single threading" (line 605); for MuSE "we ... set the number of threads to 1 to replicate MuSE
  v1.0 lack of parallel computing because of version conflicts" (line 606).
- Law: "we defined algorithms that are well optimized for GPUs as those that resulted in both time and cost savings when run
  with GPUs compared with CPU-only runs" (line 604; in C10).
- Sizes: processor-only machines of 32 vCPUs, two vCPUs per physical core on both clouds (lines 608, 611); 128 GB (GCP) and
  64 GiB (AWS) of memory; 1 TB and 800 GB of attached storage (lines 608, 611). Environment set-up: "we created a conda
  environment before running each workflow because we found that using the '-with conda' flag in Snakemake dramatically
  increased run times" (line 606). Runtimes "were concatenated from each Snakemake rule using a custom script" (line 608).
- Conditions: processor generation differs between the clouds' baselines (third against second generation), which "most
  likely explains the differences in runtime we observed between cloud platforms, unless unaccounted-for factors are also
  influencing observed variation" (line 587); processor-only times differ by platform (DeepVariant 18.8 h GCP against 22 h
  AWS; HaplotypeCaller 36.2 h AWS against 38.8 h GCP; Mutect2 8.1 h GCP against 16.9 h AWS, line 126).
- Cannot do: an older processor family was tried and "found the run times to be much slower and thus only present the
  results for N2" (line 608); ARM machines were not benchmarked because of install trouble (lines 588, 611).
- Depends on: P13-24 (the fold figures are against this baseline).
- Place: Results "CPU baseline across cloud platforms", line 126; Discussion line 587 to 588; Materials and methods lines
  604 to 611.

## P13-28. How each figure was recorded: explore first, then time the final run; repeats on site (X-080 parabricks-pmc10230726)
- What it is: "After initial algorithmic exploration we recorded the time of our final workflow run. We observed very minor
  variation in run times for serially run GPU workflows" (line 606). On site, "For all other algorithms, we ran at least
  three iterations of each run to ensure consistency of results, and present the time of the final run" (line 615).
- Law: none stated.
- Sizes: one recorded run per configuration on the clouds; at least three on site, the last presented (lines 606, 615).
- Conditions: the variation figure is not given ("very minor", line 606).
- Cannot do: none stated beyond the above.
- Depends on: none.
- Place: lines 606, 615.

## P13-29. C10, more exact: one system's width as the ceiling, a job scheduler on site, and the interconnect as the stated cause of the on-site lead (X-080 parabricks-pmc10230726)
- What it is: on site, jobs "were launched using a Kubernetes-based scheduler, allocating a max memory of 300 GB, and matching
  the GPU and CPU configurations of the GCP/AWS runs" (line 615). The suite "is only able to run on a single DGX A100 system,
  thus limiting any Parabricks analyses to 8 GPUs" (line 615). On-site germline runs were faster, "reducing runtimes for
  HaplotypeCaller by 8 min and DeepVariant by 15 min, differences that could be significant at large enough scales. We
  attribute these differences to the network communication between GPUs and CPUs on the machines, which is better optimized
  on the DGX compared with cloud-based instances, where GPUs may not be located in as close of proximity" (line 599).
  Somatic callers "were not faster in most cases than the cloud platforms, and in one case, ran slower than on the cloud"
  (line 581).
- Law: none stated.
- Sizes: the cluster is described as "six DGX A100s, each of which contains eight NVIDIA A100 GPUs and 64 core AMD Rome CPUs
  with 1 TB RAM", and in the next sentence as "composed of four DGX A100 components, resulting in a total of 48 A100 GPUs
  available" (line 615; the two counts differ as printed); germline at 8 GPUs on site: HaplotypeCaller 24.4 min,
  DeepVariant 27.1 min (line 581).
- Conditions: the two untested guesses for 4 beating 8 ("hard coded to only use up to 4 GPUs" or "the MPI used is
  overloaded by adding additional GPUs", line 590) are in C10.
- Cannot do: Parabricks across more than one system (line 615).
- Depends on: P13-24, P13-26.
- Place: lines 581, 590, 599, 615.

## P13-30. C10, more exact: what the speed is spent on: several callers for the price of one, more samples per budget, decisions near real time (X-080 parabricks-pmc10230726)
- What it is: "GPU-acceleration enables researchers to rapidly run multiple algorithms for the cost of running a single CPU
  run. Different variant callers exhibit biases leading to slightly different variant calls. Combining calls across
  algorithms can improve accuracy, albeit with a slightly higher type I error" (line 584). Further uses: "process more
  samples on a fixed budget" and "near-real-time decision making" (line 584).
- Law: the two combination rules named for future comparison: "majority rule versus consensus site calls", to be judged by
  "comparing false positive and negative rates" (line 584).
- Sizes: none stated.
- Conditions: the combination trade-off is named as not yet understood: "Future studies could help better understand this
  trade off" (line 584).
- Cannot do: none stated.
- Depends on: P13-24, P13-25.
- Place: Discussion, line 584.

## P13-31. Agreement of the accelerated and the original programs, as reported from earlier studies (X-080 parabricks-pmc10230726)
- What it is: the Background reports that two earlier benchmarks "inferred high concordance of SNP calls (~ 99.5%) between
  the CPU and GPU algorithms suggesting no to low loss of accuracy with the GPU-configured algorithms, for both germline and
  somatic variant callers", a finding "also corroborated" by a vendor benchmark (line 121). This study itself measures time
  and cost, not agreement (lines 604 to 606).
- Law: none stated.
- Sizes: earlier speed-ups "8 x and 21 x" on on-site clusters (line 121); a vendor benchmark of "28 min for a 30 x genome with
  eight A100 NVIDIA GPUs" and somatic speed-ups "ranging from 4x to 42x with a 50 x human genome" (line 122); this study at
  30-fold coverage (line 604).
- Conditions: the earlier comparison was on different machines and depth; "making it difficult to directly compare run
  times" (line 590).
- Cannot do: this text gives no agreement figure of its own.
- Depends on: none.
- Place: Background, lines 119 to 123.

---

# X-063. Genheden and others, AiZynthFinder: a fast, robust and flexible open-source software for retrosynthetic planning, J Cheminform 12:70, 2020 (key `plan-aizynthfinder`)

The text: abstract (lines 13 to 24), Introduction (26 to 86), Implementation (88 to 159), Results and discussion with the
GUI example and the comparison with ASKCOS (161 to 285), Table 1 (251 to 281), Future developments (265 to 301),
Conclusions (303 to 324), availability, declarations and references (291 to 418). Two columns are interleaved line by line
throughout; places below give the lines where each column's words fall. Figures 1 to 4 survive as captions only. The
existing account names this text only as "an open tool of the B1 kind" not read (line 181); B1 is the Segler, Preuss and
Waller system it builds on. Entries below are new.

## P13-32. Tree search that breaks a target down to purchasable parts, guided by a learned policy, stopped by a budget (X-063 plan-aizynthfinder)
- What it is: "a Monte Carlo tree search that recursively breaks down a molecule to purchasable precursors. The tree search
  is guided by an artificial neural network policy that suggests possible precursors by utilizing a library of known
  reaction templates" (lines 16 to 18). "each node in the tree corresponds to a set of molecules that can or cannot be broken
  down further. At each iteration a leaf node is selected that is deemed to be the most promising to exploit further using
  upper confidence bound statistics. A neural network policy is then used to shortlist reaction templates and prioritize
  which child to create by applying a reaction template to create the new precursors. This procedure is repeated until a
  terminal state has been reached, i.e., a precursor that is purchasable has been found, or the tree has reached a maximum
  depth. At this point the score of the leaf node is backpropagated up to the root of the tree (the input molecule), and the
  next iteration commences" (lines 100 to 111, 58 to 59). Output: "a list of precursors that can be purchased or molecules
  that cannot be broken down by the algorithm" (lines 97 to 100).
- Law: selection by "upper confidence bound statistics" (lines 104 to 105); stop rule: "The tree search is terminated either
  after a fixed number of iterations or a time-limit has passed" (lines 60 to 61). Differences from B1 stated by the text:
  "the algorithm in AiZynthFinder does not include a filter to quickly remove unfeasible reactions nor does it utilize
  different policies for the expansion and rollout phases" (lines 62 to 65).
- Sizes: "can typically find a solution in less than 10 s and perform a complete search in less than 1 min" (lines 18 to
  19); on 100 test compounds, average search time 38.7 s and average time to the first solution 7.1 s (Table 1, lines 263
  to 264).
- Conditions: benchmark hardware "a single CPU (Intel Xeon 4.00 GHz) and a single GPU (Nvidia GeForce RTX 2080 Ti) on a
  Linux machine with 64 GB memory" (lines 146 to 149).
- Cannot do: "it does not yet provide a fully integrated solution" (lines 274 to 275); named as in progress: "a scoring
  framework" to improve "the accuracy of the predicted routes", "an information retrieval system for the used templates",
  and a further recommendation policy (lines 275 to 291); "Although it does not provide a complete and integrated solution
  for synthesis planning" (lines 311 to 312).
- Depends on: P13-33 (policy), P13-34 (stock), P13-38 (score).
- Place: abstract lines 15 to 19; Implementation lines 94 to 111, 58 to 65.

## P13-33. The policy as a ranked recommender: a sorted list of candidate steps with probabilities, retrainable on one's own records (X-063 plan-aizynthfinder)
- What it is: "The Policy class encapsulates a recommendation engine based on a trained neural network. Given a molecule
  object, it will return a sorted list of reaction templates and the probability of each template. The templates are sorted
  on the probability as given by the neural network" (lines 106 to 111). The search uses it "to shortlist reaction
  templates and prioritize which child to create" (lines 106 to 107). A policy shipped for public use is trained on public
  patent data; "We also provide tools to train the neural network, in case someone has their own or in-licensed reaction
  database" (lines 111 to 124). The policy files are "(1) the saved neural network model and, (2) a list of reaction
  templates" (lines 178 to 180).
- Law: none stated beyond sorting by probability.
- Sizes: none stated for the policy (its comparison is in ref. 24, line 112).
- Conditions: which policy is used changes what is found: with a policy trained on a larger commercial database, "we find
  routes for 56 compounds, although there is not a complete overlap with the USPTO results" (lines 211 to 214); policies on
  other datasets "we cannot release ... due to licensing agreements" (lines 214 to 217). Template-based methods are one of
  two families; "Template-free approaches ... do not rely on such templates" (lines 26 to 42).
- Cannot do: none stated.
- Depends on: none in the text.
- Place: lines 26 to 42, 106 to 124, 178 to 180, 208 to 217.

## P13-34. The stop set as an abstraction: any collection that can answer "in stock?", held in memory, in a database, or as a rule (X-063 plan-aizynthfinder)
- What it is: "The Stock class is an abstraction around a collection of compounds that serves as stop-conditions for the tree
  search. This is a list of purchasable compounds, but could also be an abstract collection based on some rules, e.g.
  compounds with less than seven carbon atoms are considered purchasable. To support different kinds of collections, the
  Stock class uses one or more instances of query classes that given a molecule object returns whether that compound is 'in
  stock'" (lines 126 to 132, 120 to 122). Two query classes ship: "one that holds a set of InChI keys in the computer memory
  and one that holds a connection to a Mongo database with InChI keys", with examples for "a rule-based query class" (lines
  122 to 126). A tool makes a stock "from files containing SMILES strings" (lines 131 to 136).
- Law: a node is terminal when its precursor answers "in stock" (lines 109 to 111, 126 to 128).
- Sizes: the example stock from a public database's subset, "resulting in 17,422,831 compounds" (lines 166 to 172); the other
  tool's public server uses "a commercial database consisting of 107,000 compounds" (lines 205 to 208); adding one more
  supplier's building blocks found "routes for an additional 10 compounds" of 100 (lines 202 to 204).
- Conditions: "route finding capability depends on the stock that is used as stop criteria in both tools"; the example stock
  "is for instance much less extensive than some of the commercial stocks we typically use" (lines 197 to 202). The stop set
  as a stop criterion is often commercial, which "limits the way a free and open source software can use them" (lines 63
  to 68).
- Cannot do: none stated.
- Depends on: P13-32.
- Place: lines 63 to 68, 120 to 136, 166 to 172, 197 to 208.

## P13-35. Components as classes owned by one configuration; several stops and policies selectable; defaults filled in (X-063 plan-aizynthfinder)
- What it is: "each component is implemented as a class" (lines 90 to 92). "The AiZynthFinder class loads a user
  configuration from file as a Configuration object, which includes the creation of a Policy and a Stock object. This
  configuration is used to control the tree search. The actual tree search is then carried out by the TreeSearch class that
  creates a Node object ... The molecules on each Node are represented by a State object that holds a list of TreeMolecule
  objects. A Reaction class encapsulates a chemical reaction on TreeMolecule objects and is used to apply the reaction
  templates" (lines 94 to 104). The package is split into sub-packages: the search (`mcts`), the interfaces, training of the
  policy, and other tools (lines 67 to 88). The configuration file "needs to be created in YAML-format" and "must contain the
  path to files for the policy and instructions how to setup the stock"; "Multiple stocks and policy networks can be
  specified in the configuration and selected in the GUI before running"; search properties "For the GUI ... serve as default
  values whereas for the CLI they are used in the search algorithm. If not provided in the configuration file, default
  recommended settings are automatically applied" (lines 175 to 187).
- Law: none stated. Fig. 1b uses UML "owns" and "uses" relations (lines 116 to 118).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P13-32 to P13-34.
- Place: lines 67 to 104, 116 to 118, 175 to 187.

## P13-36. Two interfaces: a batch command line that writes full results to disc, and a notebook interface for inspection (X-063 plan-aizynthfinder)
- What it is: "one command-line interface (CLI) and one graphical user interface (GUI) that is intended to be used in a Jupyter
  notebook" (lines 71 to 74). The command line "allows compounds to be processed in batch, i.e. the user can submit hundreds
  or thousands of compounds with one command. Secondly, detailed results are stored to disc that later can be processed or
  viewed. For instance, one can calculate statistics on the search trees, or one can produce images of the top-ranked
  routes. Lastly, the CLI allows a finer detail of debugging information" (lines 76 to 85). The notebook interface needs
  "at minimum two lines of python code" and, "Because a Jupyter notebook provides the full Python environment, one can easily
  customize the setup of the algorithm and fully inspect the predicted routes" (lines 189 to 190, then
  135 to 144). Output view: whether each route is solved, its score, which precursors to procure, and the route with
  in-stock and not-in-stock precursors marked (lines 156 to 176).
- Law: none stated.
- Sizes: "hundreds or thousands of compounds with one command" (lines 78 to 80).
- Conditions: "The GUI allows browsing through the top-ranked routes, but using Python scripting, all routes can be extracted
  and displayed" (lines 157 to 159).
- Cannot do: the GUI lacks the batch, storage and debugging features (lines 76 to 78).
- Depends on: P13-35.
- Place: lines 71 to 88, 135 to 159, 161 to 180, 189 to 190.

## P13-37. Profiled, not parallelised: the costly calls named, one target run serially, many targets run side by side (X-063 plan-aizynthfinder)
- What it is: "The main MCTS implementation has been extensively profiled and optimized--the bottlenecks are calls to the
  neural network and to RDChiral for resolving reaction templates, routines that rely on optimized C or C++ code. We have not
  attempted to parallelize the code, as the serial execution time is sufficient for our purposes (see below). For the
  prediction of multiple compounds at the same time, the code can of course be embarrassingly parallelized" (lines 138 to
  146).
- Law: none stated as a formula.
- Sizes: one processor and one graphics card for all benchmark figures (lines 146 to 149); see P13-32 for times.
- Conditions: "sufficient for our purposes" (line 143) is the stated condition for not parallelising one search.
- Cannot do: no parallel search within one target (lines 142 to 143).
- Depends on: P13-32, P13-36 (batch).
- Place: Implementation, lines 138 to 149.

## P13-38. The route score serves the search, not the judgment of quality (X-063 plan-aizynthfinder)
- What it is: each route carries a score; "The score reflects the fraction of solved precursors and the number of reactions
  required to synthesize the target compound" (lines 162 to 165). The authors limit its use: "the score was designed to support
  the tree search and is rather indiscriminate with regard to the quality of the route (i.e. if it's a good route or not) and
  should be interpreted with care" (lines 167 to 170).
- Law: the inputs, fraction of solved precursors and number of reactions (lines 163 to 165); no formula in this text.
- Sizes: "The score for a solved compound is close to 1.0, whereas the score for an unsolved compound is typically less than
  0.8" (lines 165 to 167).
- Conditions: none stated.
- Cannot do: does not measure route quality (lines 168 to 170); a "scoring framework" for accuracy is future work (lines 275
  to 277).
- Depends on: P13-32.
- Place: lines 161 to 170, 275 to 277.

## P13-39. What decides whether a route is found: the stop set, the step library, the target's difficulty (X-063 plan-aizynthfinder)
- What it is: three named factors. The stop set (P13-34; lines 197 to 204). "The other factor that determines if a solution is
  found is the template library" (lines 208 to 210; P13-33). And difficulty: "the capability to find a route for both tools is
  closely related to the complexity of the synthesis ... for both AiZynthFinder and ASKCOS, the SA score is generally lower
  for compounds that the tools were able to find a solution for" (lines 218 to 224); "It seems that ASKCOS is somewhat better
  at finding solutions with a mid-range SA score, but this might be due to the lack of some scaffolds in the ZINC stock"
  (lines 230 to 233).
- Law: none stated; the difficulty measure is the synthetic accessibility score of ref. 40 (lines 220 to 221).
- Sizes: see P13-34 (stock) and P13-40 (counts).
- Conditions: on a small set: "it is unclear if the difference is significant given the rather small test set" (lines 236 to
  237).
- Cannot do: none stated.
- Depends on: P13-33, P13-34.
- Place: lines 197 to 237; Fig. 4 caption lines 287 to 288.

## P13-40. A rough side-by-side run against another open tool, with its limits stated (X-063 plan-aizynthfinder)
- What it is: "To make a rough baseline comparison between ASKCOS and AiZynthFinder we selected 100 random compounds from the
  ChEMBL database and submitted them to the Tree builder module of the public ASKCOS web server"; and to this tool's command
  line with its example stock and public policy (lines 202 to 213). The other tool's search "is similar to the algorithm of
  AiZynthFinder, although different expansion policies are used, and the search tree constructed differently" (lines 187 to
  196).
- Law: none stated.
- Sizes: settings for the other tool: "a max depth of 6, an expansion time of 120 s and used a fast filter; otherwise default
  values were applied" (lines 208 to 210). Routes found: "55 and 62 compounds respectively. There were 47 compounds for which
  both tools found a route, 15 compounds where ASKCOS found a solution and AiZynthFinder did not, and 8 compounds where
  AiZynthFinder found a solution and ASKCOS did not. There were 30 compounds that neither tool found a solution for" (lines
  222 to 225, 195 to 197). Table 1 (lines 251 to 281; its second column comes through shifted down, read in order and
  consistent with the text's 55 and 62): average search time 38.7 s against 151.0 s; average time to first solution 7.1 s
  against 14.3 s; solved routes 55 against 62; average steps 2.4 against 3.3; average precursors 2.7 against 3.2.
  "AiZynthFinder predicts slightly shorter reaction routes, with fewer purchasable precursors" (lines 233 to 235).
- Conditions: "these 100 compounds are not necessarily a representative part of the chemical space ... the test set should be
  viewed as an illustration of the capacity of the software rather than a go-to benchmarking set" (lines 215 to 220); the
  speed difference "could be partially attributed to the environment in which the test was executed, a local Linux computer
  ... and a webserver" (lines 241 to 245); the public server "might not represent the latest version of the codebase" (lines
  206 to 207).
- Cannot do: "We have not discussed the quality of the predicted routes, which is in our opinion is an ill-defined metric";
  "The only fair way to find out is to synthesize the compounds according to the proposed the route, but even then the
  successful application of the suggested route is conditioned on finding the optimal conditions"; "a comprehensive comparison
  of tools is out of scope" (lines 252 to 263); "it is not entirely clear how to make a good comparison" (lines 251 to 252);
  "it is difficult to compare the software on equal footing" (lines 283 to 284).
- Depends on: P13-32 to P13-34.
- Place: "Comparison with the ASKCOS tool", lines 182 to 263, 283 to 285; Table 1 and notes, lines 251 to 281.

## P13-41. Code measured for maintainability: statement counts, branching complexity, Halstead effort (X-063 plan-aizynthfinder)
- What it is: the authors measure the code base to support the claim that it is easy to extend: "the average complexity, which
  quantifies the number of independent branching points, and Halstead effort, which is the product of a volumetric measure and
  the difficulty to understand the code. The number of lines, the code complexity and code effort is among the metrics
  typically used to determine if a codebase is maintainable, and they indicate that the AiZynthFinder code is less complex
  and require less effort to extend" (lines 237 to 245). "All such extensions should be possible to implement easily in the
  current codebase because it has low complexity and Halstead effort" (lines 292 to 294).
- Law: Halstead effort = "the product of a volumetric measure and the difficulty to understand the code" (lines 239 to 241);
  complexity is "the average cyclomatic complexity over all functions used by" each tool's search entry point (note c, lines
  276 to 277).
- Sizes: core statements 1095 against 2336; total statements 1495 against 9987; average complexity 2.2 against 3.4; average
  Halstead effort 22.0 against 116.8 (Table 1, lines 256 to 259); "less than half the number of Python statements in the core
  modules" (lines 246 to 249).
- Conditions: the total difference "can be attributed to the fact that ASKCOS has a lot more features"; the core difference
  "could be because we re-engineered the AiZynthFinder package" (lines 230 to 236).
- Cannot do: none stated.
- Depends on: P13-35.
- Place: lines 230 to 249, 256 to 259, 272 to 279, 292 to 294.

## P13-42. Engineering checks on every commit, and the release rhythm (X-063 plan-aizynthfinder)
- What it is: "More than 85% of the code is covered by automatic unit and integration tests, which we execute on each commit.
  Furthermore, the code is pep8 compliant, autoformatted and code complexity is monitored automatically on each commit. All of
  this contributes to the robustness and maintainability of the code base and provides the basis for continuous integration
  and deployment. Extensive API documentation is autogenerated from docstrings and is complemented by hand-written tutorials"
  (lines 151 to 159). The code base was "re-engineered to make it more flexible, robust and maintainable" from an earlier
  version (lines 74 to 78).
- Law: none stated.
- Sizes: more than 85 % coverage (line 151); "minor releases with new features to happen several times a year, whereas patch
  releases fixing bugs and trivial code updates will be released continuously" (lines 298 to 301).
- Conditions: features are released "If the features do not depend on internal AstraZeneca infrastructure or data, and are
  relevant to the larger community" (lines 294 to 298).
- Cannot do: none stated.
- Depends on: P13-41.
- Place: lines 74 to 78, 151 to 159, 294 to 301.

