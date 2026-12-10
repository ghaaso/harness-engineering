# Step 1: the price of step 2, the reading (J1, 10 December 2026)

**Low 85.4 M, high 248.8 M tokens; 60 packets for the high figure.** Opus readers, effort high (the state file, step 2). The low figure reads the unread texts and the structure of code whole; the high figure also reads every partly read text whole. Archives and texts with no extracted text are priced per text.

## What a reader costs, from the round that produced v3 (`KIT-REDO-STATE.md`)

- Log lines 230-232 (7 December): tokens spent per token taken into the window were 32 to 39 on Opus, windows from about 100 K to 242 K and 274 K; 1.36 M and 1.51 M per text read.
- Log lines 313-316, 321-326, 353-358, 362-367, 369-373 (8 December, Opus readers of the coordinator, kit-tokens once per message id): kit reader 6.23 M to a window of about 260 K; fields reader 3.98 M, 238 K; tree reader 5.92 M, about 255 K; fields reader 3.75 M, about 200 K; kit reader 5.76 M, about 275 K. With a start window of about 100 K (lines 231-232) these are 39, 29, 38, 37 and 33 tokens per token taken in.
- So: **low 29, high 39 tokens spent per token of text taken in.** The rate counts everything after the start: the text read and the account written. A packet of 120 K tokens of text then puts a reader near 220 K of window, under the window-ceiling hook's line for a helper (about 263 to 277 K, log line 322).
- Per archive and per text with no extracted text: low 0.94 M (fields reader of 8 December, four archives read in part for 3.75 M, log lines 362-366), high 1.51 M (line 232).
- Cross-check by the per-text figure (1.36 to 1.51 M a text, line 232): the 109 unread texts in packets give 148.2 M, all 191 texts 288.4 M. The per-text figure was measured on papers of a few tens of thousands of tokens; many texts here are short lecture pages, so the token rate is the basis.

## Packets

One field or part of a field each, at most about 120 K tokens of text; a text over 120 K is cut into consecutive parts of its own. Low counts a packet's unread texts (and, for the structure of code, every text); high counts all its texts.

| packet | field | account the reader writes into | texts (state) | text tokens | of them unread | expected low | expected high |
|---|---|---|---|---|---|---|---|
| P01 | genetics | FIELD-GENETICS.md | X-016 arxiv-2305.05656-dna-st… (u); X-001 courtot2018-dormant-ori… (p); X-006 arxiv-2501.12274-dna-st… (p); X-008 arxiv-1504.02494-proofr… (p); X-002 ora-germinal-centre-A (p) | 116,892 | 37,884 | 1.1 M | 4.6 M |
| P02 | genetics | FIELD-GENETICS.md | X-009 cellres2008-fidelity (p); X-007 arxiv-1004.5587-coverag… (p); X-005 immune-kaiser-t4 (u) | 20,075 | 4,514 | 0.1 M | 0.8 M |
| P03 | chemistry | FIELD-CHEMISTRY.md | X-029 catalyst-deactivation-r… (p); X-037 merrifield-nobel (u); X-044 11-01.txt (p) | 119,936 | 17,765 | 0.5 M | 4.7 M |
| P04 | chemistry | FIELD-CHEMISTRY.md | X-025 icheme-xviii-23-pfd (p); X-038 mdpi-parallel-flow-dist… (p); X-046 11-03.txt (p); X-024 c5-wsc2016-dow-debottle… (p); X-045 11-02.txt (p); X-030 lovei-multistep-flow-de… (p) | 57,422 | 0 | 0.0 M | 2.2 M |
| P05 | published systems | FIELD-PUBLISHED-SYSTEMS.md | X-067 ai-el-agente [part 1 of 2] (u) | 67,817 | 67,817 | 2.0 M | 2.6 M |
| P06 | published systems | FIELD-PUBLISHED-SYSTEMS.md | X-067 ai-el-agente [part 2 of 2] (u) | 67,817 | 67,817 | 2.0 M | 2.6 M |
| P07 | published systems | FIELD-PUBLISHED-SYSTEMS.md | X-056 ai-co-scientist (p); X-066 ai-coscientist-2023 (u) | 119,558 | 26,196 | 0.8 M | 4.7 M |
| P08 | published systems | FIELD-PUBLISHED-SYSTEMS.md | X-075 nothaft-thesis-2017 (p); X-074 adam-avocado-2015 (u) | 116,005 | 32,243 | 0.9 M | 4.5 M |
| P09 | published systems | FIELD-PUBLISHED-SYSTEMS.md | X-057 ai-kosmos (p); X-059 ai-biodiscoveryagent (p); X-065 ai-chemcrow (u) | 119,743 | 27,529 | 0.8 M | 4.7 M |
| P10 | published systems | FIELD-PUBLISHED-SYSTEMS.md | X-062 plan-askcos (p); X-061 plan-retro-star (p); X-088 aiida-2020 (u) | 111,267 | 36,419 | 1.1 M | 4.3 M |
| P11 | published systems | FIELD-PUBLISHED-SYSTEMS.md | X-058 ai-robin (p); X-073 nothaft-sigmod-2015 (p); X-069 ai-paperqa2 (u); X-064 ai-crispr-gpt (u) | 113,649 | 53,515 | 1.6 M | 4.4 M |
| P12 | published systems | FIELD-PUBLISHED-SYSTEMS.md | X-068 ai-aviary (u); X-087 aiida-2015 (u); X-110 P5 (u); X-055 virtualflow-2020 (p); X-060 plan-segler-mcts (p) | 112,523 | 70,865 | 2.1 M | 4.4 M |
| P13 | published systems | FIELD-PUBLISHED-SYSTEMS.md | X-071 lab-a-lab (u); X-070 lab-chemos (u); X-080 parabricks-pmc10230726 (u); X-063 plan-aizynthfinder (u) | 62,336 | 62,336 | 1.8 M | 2.4 M |
| P14 | tree: Barnes-Hut | FIELD-TREE-barnes-hut.md | X-121 salmon1991-thesis [part 1 of 2] (u) | 60,406 | 60,406 | 1.8 M | 2.4 M |
| P15 | tree: Barnes-Hut | FIELD-TREE-barnes-hut.md | X-121 salmon1991-thesis [part 2 of 2] (u) | 60,406 | 60,406 | 1.8 M | 2.4 M |
| P16 | tree: Barnes-Hut | FIELD-TREE-barnes-hut.md | X-119 gadget2-springel2005 (p); X-112 barnes2026-treecode2 (u); X-117 dehnen2014 (u); X-111 barnes-treecode-guide (p); X-116 dehnen2002 (u) | 119,151 | 60,573 | 1.8 M | 4.6 M |
| P17 | tree: Barnes-Hut | FIELD-TREE-barnes-hut.md | X-113 beatson-greengard-fmm-s… (u); X-120 makino-etal2006-blockti… (u); X-122 trenti-hut2008-nbody-re… (u); X-118 fmm-encyclopedia-2012 (u); X-123 umd-astr415-class21-tre… (u); X-114 bindel-cs5220-f11-lec23 (u); X-115 bindel-cs5220-s10-lec21 (u) | 52,296 | 52,296 | 1.5 M | 2.0 M |
| P18 | tree: chromatin | FIELD-TREE-chromatin.md | X-124 dekker-mirny-2024 (p); X-127 mirny-dekker-2021 (p); X-128 mirny-imakaev-abdennur-… (u); X-126 libretexts-jakubowski-2… (u); X-129 mit-6047-compiled (u); X-130 saarland-hic-v7 (u); X-125 libretexts-bergtrom-8.0… (u) | 117,160 | 49,360 | 1.4 M | 4.6 M |
| P19 | tree: database | FIELD-TREE-database.md (part 2) | X-148 oneil1996-lsm-tree (u); X-133 arge1996-buffer-tree-br… (u); X-146 megiddo-modha2003-arc (p); X-138 comer1979-ubiquitous-bt… (u); X-147 oneil1993-lruk (p); X-140 denning1968-working-set (p); X-144 guttman1984-rtrees (u); X-142 duke-cps216-index-notes… (u) | 119,861 | 73,320 | 2.1 M | 4.7 M |
| P20 | tree: database | FIELD-TREE-database.md (part 2) | X-143 freiburg-infosys-multid… (u); X-193 dgca3-cmu15445-f26-note… (u); X-145 itu-blg341-lecture14-sp… (u); X-131 arge-buffer-tree-au-sli… (u); X-139 cornell-cs432-2006-spat… (u); X-132 arge-buffer-tree-dartmo… (u) | 20,586 | 20,586 | 0.6 M | 0.8 M |
| P21 | tree: dentate gyrus and CA3 | FIELD-TREE-dentate-ca3.md | X-149 krotov-hopfield-2016 (p); X-151 scholarpedia-hopfield (p) | 25,449 | 0 | 0.0 M | 1.0 M |
| P22 | tree: grid cells | FIELD-TREE-grid-cells.md | X-152 burak-fiete-2009 (u); X-153 moser-2015 (u); X-154 moser-moser-2014-networ… (u); X-155 rns-rome-lecture6-2023 (u); X-157 touretzky-cmu15883-hc-g… (u) | 66,310 | 66,310 | 1.9 M | 2.6 M |
| P23 | tree: hippocampus and cortex | FIELD-TREE-hippocampus-cortex.md | X-163 sutton-barto-cmu [part 1 of 4] (p) | 108,912 | 0 | 0.0 M | 4.2 M |
| P24 | tree: hippocampus and cortex | FIELD-TREE-hippocampus-cortex.md | X-163 sutton-barto-cmu [part 2 of 4] (p) | 108,912 | 0 | 0.0 M | 4.2 M |
| P25 | tree: hippocampus and cortex | FIELD-TREE-hippocampus-cortex.md | X-163 sutton-barto-cmu [part 3 of 4] (p) | 108,912 | 0 | 0.0 M | 4.2 M |
| P26 | tree: hippocampus and cortex | FIELD-TREE-hippocampus-cortex.md | X-163 sutton-barto-cmu [part 4 of 4] (p) | 108,912 | 0 | 0.0 M | 4.2 M |
| P27 | tree: hippocampus and cortex | FIELD-TREE-hippocampus-cortex.md | X-161 rasch-born-2013 [part 1 of 2] (p) | 73,103 | 0 | 0.0 M | 2.9 M |
| P28 | tree: hippocampus and cortex | FIELD-TREE-hippocampus-cortex.md | X-161 rasch-born-2013 [part 2 of 2] (p) | 73,103 | 0 | 0.0 M | 2.9 M |
| P29 | tree: hippocampus and cortex | FIELD-TREE-hippocampus-cortex.md | X-162 squire-2015-memory-cons… (u); X-158 olafsdottir-2018 (p); X-160 pmc4721959 (u); X-159 pmc10710481 (u) | 89,921 | 67,451 | 2.0 M | 3.5 M |
| P30 | tree: immune | FIELD-TREE-immune.md | X-165 frank2002-book [part 1 of 2] (p) | 107,843 | 0 | 0.0 M | 4.2 M |
| P31 | tree: immune | FIELD-TREE-immune.md | X-165 frank2002-book [part 2 of 2] (p) | 107,843 | 0 | 0.0 M | 4.2 M |
| P32 | tree: immune | FIELD-TREE-immune.md | X-164 arxiv-1910.13357-antibo… (u); X-168 mayer2015-arxiv (p); X-169 mayer2019-pnas (p); X-167 immunodominance-cd8-2021 (u); X-175 mit-hst176-memorydeath (u); X-166 immunodominance-cd4-2015 (u); X-174 mit-hst176-mem_death_im… (u) | 117,438 | 77,850 | 2.3 M | 4.6 M |
| P33 | tree: immune | FIELD-TREE-immune.md | X-171 mit-hst176-b_lymphocytes (u); X-173 mit-hst176-hdt_lymph_act (u); X-176 mit-hst176-t_lymphocytes (u); X-172 mit-hst176-hdt_b_lympho (u); X-170 mit-hst176-apoptosis (u) | 23,134 | 23,134 | 0.7 M | 0.9 M |
| P34 | tree: mushroom body | FIELD-TREE-mushroom-body.md | X-180 parnas-2024-learn-mem (u) | 24,675 | 24,675 | 0.7 M | 1.0 M |
| P35 | tree: blood vessels | FIELD-TREE-vessels.md (new; no account exists) | X-189 secomb-hemodynamics-2016 (u); X-181 capillary-pruning-2020 (u); X-188 savage-deeds-fontana-20… (u); X-186 pries-secomb-physiology (u) | 119,233 | 119,233 | 3.5 M | 4.7 M |
| P36 | tree: blood vessels | FIELD-TREE-vessels.md (new; no account exists) | X-190 umd-fisher-lecture6 (u); X-191 vessel-pruning-remodeli… (u); X-184 keelan-hague-2020 (u); X-187 pries-secomb-shear-adap… (u); X-183 huo-kassab-2011 (u); X-182 duke-cv-notes (u) | 82,448 | 82,448 | 2.4 M | 3.2 M |
| P37 | laboratory scheduling | FIELD-KIT-labsched.md | X-257 A25 (WDL spec) (u); X-254 A23 (evolution 2019) (u); X-244 A17 (u) | 119,992 | 119,992 | 3.5 M | 4.7 M |
| P38 | laboratory scheduling | FIELD-KIT-labsched.md | X-261 A26 (configuration) (u); X-253 A23 (u); X-243 A16 (u) | 119,055 | 119,055 | 3.5 M | 4.6 M |
| P39 | laboratory scheduling | FIELD-KIT-labsched.md | X-246 A19 (p); X-248 A21 (p); X-245 A18 (u); X-241 A14 (p) | 119,853 | 29,157 | 0.8 M | 4.7 M |
| P40 | laboratory scheduling | FIELD-KIT-labsched.md | X-247 A20 (p); X-250 A22 (bux-leser-survey) (u); X-237 A10 (p); X-256 A25 (CWL) (u); X-259 A25 (Galaxy 2018) (u) | 118,137 | 62,238 | 1.8 M | 4.6 M |
| P41 | laboratory scheduling | FIELD-KIT-labsched.md | X-249 A22 (wms-characterizati… (u); X-238 A11 (u); X-252 A22 (community-roadmap) (u); X-239 A12 (u); X-251 A22 (common-components) (u); X-260 A25 (Galaxy 2022) (u); X-258 A25 (Toil) (u); X-262 A26 (job scheduling) (u) | 101,073 | 101,073 | 2.9 M | 3.9 M |
| P42 | agent systems | FIELD-KIT-agents.md | X-297 B16 [part 1 of 2] (u) | 65,997 | 65,997 | 1.9 M | 2.6 M |
| P43 | agent systems | FIELD-KIT-agents.md | X-297 B16 [part 2 of 2] (u) | 65,997 | 65,997 | 1.9 M | 2.6 M |
| P44 | agent systems | FIELD-KIT-agents.md | X-288 B15 (hooks.md) (p); X-289 B15 (agent-view.md) (p); X-296 B15 (scheduled-tasks.md) (p) | 117,206 | 0 | 0.0 M | 4.6 M |
| P45 | agent systems | FIELD-KIT-agents.md | X-278 B10 (u); X-274 B6 (u); X-290 B15 (claude-projects.md) (p) | 119,365 | 102,482 | 3.0 M | 4.7 M |
| P46 | agent systems | FIELD-KIT-agents.md | X-273 B5 (p); X-276 B8 (u); X-279 B11 (p); X-309 B18 (PASTE) (u) | 119,216 | 57,218 | 1.7 M | 4.6 M |
| P47 | agent systems | FIELD-KIT-agents.md | X-285 B15 (sub-agents.md) (p); X-275 B7 / llmcompiler (p); X-270 B2 (p); X-308 B18 (speculative action… (u); X-269 B1 (p); X-287 B15 (how-claude-code-wo… (p) | 117,062 | 21,735 | 0.6 M | 4.6 M |
| P48 | agent systems | FIELD-KIT-agents.md | X-291 B15 (costs.md) (p); X-293 B15 (worktrees.md) (p); X-286 B15 (api.md) (p); X-292 B15 (headless.md) (p); X-295 B15 (events.md) (p); X-294 B15 (cross-session-mess… (p); X-280 B12 (u); X-283 B14 (subagents) (u); X-284 B14 (handoffs) (u); X-281 B13 (u) | 88,567 | 26,241 | 0.8 M | 3.5 M |
| P49 | structure of code | FIELD-KIT-codestruct.md (holds no entry yet) | X-317 C8 (p); X-313 C4 / bsac (p); X-310 C1 / crystal (p); X-325 C11 / t1-cs243 (p); X-328 t3-salsa-a (u); X-329 t3-salsa-b (u) | 119,307 | 1,077 | 3.5 M | 4.7 M |
| P50 | structure of code | FIELD-KIT-codestruct.md (holds no entry yet) | X-318 C9a (u); X-314 C5 / codeplan (p); X-315 C6 / agentless (p); X-337 LANE-C.md (p) | 119,613 | 38,298 | 3.5 M | 4.7 M |
| P51 | structure of code | FIELD-KIT-codestruct.md (holds no entry yet) | X-311 C2 / zimmermann (p); X-319 C9b (p); X-316 C7 / heartbeat (p); X-312 C3 / llmmodulo (p); X-327 t3-skyframe (p); X-333 t4-swegoogle (p); X-336 t5-stackgraphs (u); X-331 t4-york (u) | 119,741 | 6,397 | 3.5 M | 4.7 M |
| P52 | structure of code | FIELD-KIT-codestruct.md (holds no entry yet) | X-332 t4-impact (p); X-338 AUDIT-C.md (p); X-326 C11 / t1-mit6189 (p); X-330 t3-rustanalyzer (u); X-320 C10 (u); X-324 C11 / t2-cmu210 (p); X-334 t5-aider (docs) (u) | 51,358 | 17,507 | 1.5 M | 2.0 M |
| P53 | learning bank | FIELD-KIT-learning.md | X-348 D10 [part 1 of 4] (p) | 117,919 | 0 | 0.0 M | 4.6 M |
| P54 | learning bank | FIELD-KIT-learning.md | X-348 D10 [part 2 of 4] (p) | 117,919 | 0 | 0.0 M | 4.6 M |
| P55 | learning bank | FIELD-KIT-learning.md | X-348 D10 [part 3 of 4] (p) | 117,919 | 0 | 0.0 M | 4.6 M |
| P56 | learning bank | FIELD-KIT-learning.md | X-348 D10 [part 4 of 4] (p) | 117,919 | 0 | 0.0 M | 4.6 M |
| P57 | learning bank | FIELD-KIT-learning.md | X-340 D1, D2 (Zukerman) [part 1 of 2] (p) | 98,904 | 0 | 0.0 M | 3.9 M |
| P58 | learning bank | FIELD-KIT-learning.md | X-340 D1, D2 (Zukerman) [part 2 of 2] (p) | 98,904 | 0 | 0.0 M | 3.9 M |
| P59 | learning bank | FIELD-KIT-learning.md | X-345 D7 (p) | 113,883 | 0 | 0.0 M | 4.4 M |
| P60 | learning bank | FIELD-KIT-learning.md | X-339 D1, D2 (Gallager) (p) | 39,637 | 0 | 0.0 M | 1.5 M |

Packets in the low figure: 41 (those holding an unread text or a code-structure text). Text tokens: unread 2,177,412; code-structure texts already read in part 346,740; all 5,605,597. (u unread, p read in part, f read in full.)

## Archives (priced per archive, never unpacked here)

| id | archive | state | members | low | high |
|---|---|---|---|---|---|
| X-089 | fireworks | read in part | 630 | 0 | 1.51 M |
| X-090 | toil | read in part | 714 | 0 | 1.51 M |
| X-091 | VFVS | read in part | 157 | 0 | 1.51 M |
| X-092 | fah-client-bastet | read in part | 219 | 0 | 1.51 M |
| X-093 | adam | unread | 721 | 0.94 M | 1.51 M |
| X-094 | halvade | unread | 187 | 0.94 M | 1.51 M |
| X-095 | aiida-core | unread | 2248 | 0.94 M | 1.51 M |
| X-096 | Biomni | unread | 258 | 0.94 M | 1.51 M |
| X-097 | BioDiscoveryAgent | unread | 50 | 0.94 M | 1.51 M |
| X-098 | virtual-lab | unread | 2154 | 0.94 M | 1.51 M |
| X-099 | chemcrow-public | unread | 65 | 0.94 M | 1.51 M |
| X-100 | coscientist | unread | 22 | 0.94 M | 1.51 M |
| X-101 | paper-qa | unread | 218 | 0.94 M | 1.51 M |
| X-102 | aviary | unread | 163 | 0.94 M | 1.51 M |
| X-103 | robin | unread | 966 | 0.94 M | 1.51 M |
| X-104 | aizynthfinder | unread | 212 | 0.94 M | 1.51 M |

A reader of an archive reads where its architecture lives, not its bundled third-party files, tests or data (the 8 December fields reader did so, log lines 362-364).

## Texts with no extracted text (priced per text)

| id | key | field | state | why no size |
|---|---|---|---|---|
| X-196 | dgca3-rolls-textbook-2023 | tree: hippocampus and cortex | read in part | earlier-round folder, no plain copy |
| X-277 | B9 | agent systems | unread | earlier-round folder, no plain copy |
| X-346 | D8 | learning bank | read in part | earlier-round folder, no plain copy |
| X-358 | D18 | learning bank | read in part | earlier-round folder, no plain copy |

## Left out of the reading, each with the fact

| id | key | field | state | the fact |
|---|---|---|---|---|
| X-017 | assembly page (G5) | genetics | unread | no path in the indexes (U1 row: file "not given") |
| X-036 | c3-skogestad-2004-chapter | chemistry | unread | scan with no text layer: 9 characters of text from an 899,667-byte PDF (DISK; INDEX-CHECK line 74) |
| X-141 | denning1980-working-sets-past-present | tree: database | unread | scan with no text layer: 21 characters of text (DISK); manifest flags it a scan |
| X-177 | perelson-weisbuch-sfi-wp | tree: immune | unread | scan: text.txt holds the title page only, 1,241 characters (SOURCES-INDEX-TREE line 1474, as U2 quotes it) |
| X-192 | cmu15445-*, ostep-*, deepdive-*, tinykv… | tree: database | read in part | a group row of the earlier round (patterns cmu15445-*, ostep-*, ...), no single path or size |
| X-194 | buffer-pool slides (name not given) | tree: database | unread | no name or path given (U2 row) |
| X-195 | gridcells-*, hippocampus-*, dgca3-*, mu… | tree: several fields | unread | a group row of patterns, no single path or size |
| X-197 | Wei 2015 (gridcells-*, key not given) | tree: grid cells | read in part | key and path not given (pattern only) |
| X-198 | Litwin-Kumar 2017 (mushroombody-*, key … | tree: mushroom body | read in part | key and path not given (pattern only) |
| X-199 | Altan-Bonnet, Mora, Walczak (immune-*, … | tree: immune | read in part | key and path not given (pattern only) |
| X-200 | Kumaran 2016 (dgca3-*, key not given) | tree: dentate gyrus and CA3 | read in part | key and path not given (pattern only) |
| X-201 | Warren and Salmon 1993 (barneshut-*, ke… | tree: Barnes-Hut | read in part | key and path not given (pattern only) |
| X-255 | A24 | laboratory scheduling | unread | a double: kit/A-labsched/fireworks2015/paper.pdf has the same bytes as published-systems/fireworks-2015/fireworks.pdf, which is read in full (X-086) |
| X-335 | t5-aider (post) | structure of code | unread | a double in the count: the stat of t5-aider sums both pages in X-334 |
| X-341 | D3 | learning bank | unread | PostScript of front pages v to x only; the book is not had (U4 row); no text layer counted |

Not in the price either: the texts not had (listed in `STEP1-READING-LIST.md`; no fetch is proposed). Reference lists are not cut out here: the sizes are whole texts; where an index row says the read part ends at the references, the remainder of that text is mostly references.

## Totals

| | text tokens | expected |
|---|---|---|
| low: unread texts and the structure of code, at 29 | 2,524,152 | 73.2 M |
| low: 12 unread archives and 1 unread text with no size, at 0.94 M | | 12.2 M |
| **low** | | **85.4 M** |
| high: every unread and partly read text, at 39 | 5,605,597 | 218.6 M |
| high: 16 archives and 4 texts with no size, at 1.51 M | | 30.2 M |
| **high** | | **248.8 M** |

Where the high figure goes: 14 packets are parts of 5 partly read long texts (X-163 sutton-barto-cmu; X-161 rasch-born-2013; X-165 frank2002-book; X-348 D10; X-340 D1, D2 (Zukerman)); they hold 1,467,024 tokens, 57.2 M at the high rate. Their read parts are in the accounts already.

Not counted in either figure: writing the two missing accounts beyond the reading (blood vessels; part 2 of the database account) and any coordinating session.
