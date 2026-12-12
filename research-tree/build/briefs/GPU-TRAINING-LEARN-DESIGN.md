# Brief: learn GPU training from teaching material, then redesign the use of the three rented cards (2 Dec 2026)

Kind analyse, model Opus. You are the designer: you read the material yourself, in full, and you make the design
choices. Nobody summarises it for you and nobody re-decides your choices after you. The session that briefs you only
coordinates (its window was full after orientation) and builds his page from your notes.

token limit 8 M (expected about 6 M, basis r58-0065)

## The owner's words, verbatim; they outrank this brief (2 Dec 2026, on the comparison plan's card use)

> Also, I disagree with your plan around utilizing the three cards. Like the 0.6 billion reader trains on the same
> example that card one small reader. Okay. Um, if I'm not wrong, the card has a shit ton of resource. A shit ton of
> resource. It's a very good card. And you're training a 0.6 billion reader on the whole card. Where the fuck is the
> rest of the resource going? I need you to, like, when you start another session specifically, and they need a session
> for this where you actually learn graphics card utilization, optimization, parallel processing on it, and pooling
> VRAM, all of that shit that goes on in training. There's a whole, I'm pretty sure it's documented very well, and
> there is a lot of learning material specifically on it. Like, actually learn it, becomes an expert on it, then start
> to design how we're going to utilize and work on it. Okay.

His earlier words on the rental and the models (three RTX PRO 6000 for eight hours, more hours only if results are
expected to improve, "maximum of all 3 cards", VRAM and RAM): `research-tree/build/DATA-CONTRACT-STATE.md`, all
sections headed "The owner's ... words". Read them.

## What exists

- The plan: `docs/program/hypotheses/one-model/COMPARISON-PLAN-HYPOTHESIS-2026-12-02.md`, decisions M1 to M8. Its card
  use (M2 to M4: one main job per card, the 0.6 B reader alone on a 96 GB card) is what he rejects. M1 (forms), M5
  (before renting), M7 (measures), M8 (more hours) stand unless your redesign changes them.
- Its state, with RunPod's figures (96 GB card memory; 188 GB RAM and 16 vCPUs listed per card, per card or per pod
  not confirmed), the measured rates on the 12 GB card (an RTX 5070) and the traps of the form:
  `research-tree/build/COMPARISON-PLAN-STATE.md`. Card facts so far: `docs/program/hypotheses/one-model/facts/teacher-cards.md`.

## 1. Learn (CLAUDE.md rule 9; `docs/program/RESEARCH-METHOD-RULES-2026-11-25.md` rules 1, 2, 8)

Scope to cover: how a GPU executes training (streaming multiprocessors, tensor cores, the memory hierarchy and
bandwidth, occupancy, arithmetic intensity and the roofline, kernel launch overhead); mixed precision; the memory of
training (weights, gradients, optimizer states, activations, checkpointing, offload); batching and sequence packing;
data loading so the card never waits; profiling and what a utilisation figure means; several jobs on one card
(streams, MPS, MIG, time slicing); training across cards (data parallel, sharded data parallel with ZeRO and FSDP,
tensor and pipeline parallel, NCCL, the link between the cards). Courses, official documentation and textbook chapters
first, papers after. Starting points (choose others of equal or greater scope if better; say why):

- Hugging Face, The Ultra-Scale Playbook (2025): https://huggingface.co/spaces/nanotron/ultrascale-playbook (its static
  page holds the text).
- NVIDIA Deep Learning Performance: GPU Performance Background
  https://docs.nvidia.com/deeplearning/performance/dl-performance-gpu-background/index.html and Matrix Multiplication
  Background https://docs.nvidia.com/deeplearning/performance/dl-performance-matrix-multiplication/index.html
- NVIDIA Multi-Process Service https://docs.nvidia.com/deploy/mps/index.html; NVIDIA MIG User Guide
  https://docs.nvidia.com/datacenter/tesla/mig-user-guide/index.html; DCGM profiling metrics
  https://docs.nvidia.com/datacenter/dcgm/latest/user-guide/feature-overview.html
- PyTorch: CUDA semantics https://docs.pytorch.org/docs/stable/notes/cuda.html; Performance Tuning Guide
  https://docs.pytorch.org/tutorials/recipes/recipes/tuning_guide.html; DDP note
  https://docs.pytorch.org/docs/stable/notes/ddp.html; data loading https://docs.pytorch.org/docs/stable/data.html
- Google Research, Deep Learning Tuning Playbook (choosing the batch size)
  https://raw.githubusercontent.com/google-research/tuning_playbook/main/README.md
- Facts, quoted with their source line: RTX PRO 6000 Blackwell (Server and Workstation editions; NVIDIA datasheets or
  the RTX Blackwell architecture whitepaper): SM count, dense tensor throughput for BF16/FP16 with FP32 accumulate and
  for FP8, memory bandwidth, L2, PCIe generation, NVLink or not, MIG instances; the same figures for the GeForce RTX
  5070; RunPod's documentation on MPS or MIG inside a pod (if it says nothing, that is a count first at the connection).

How: downloads with `curl --ssl-no-revoke`, each source in its own new folder under
`research-tree/build/teaching/gpu-training/<source>/` (raw file and a `.txt` beside it, as `teaching/context-tree/` does);
the HTML-to-text script in your scratchpad, never inside a download folder; node only (no Python on this PC); nothing
installed; no project name, path or identifier in any outside request. Rule 8 needs no yes for this material: write
each source, its size and why its scope fits into `research-tree/build/GPU-TRAINING-STATE.md` (new; your state file).

Read each text yourself, in full. A reference manual (the MIG guide, the DCGM guide) is read in full in its teaching
chapters (concepts, profiles, limits, metrics), not its command listings; say in the state file what was read in full
and what was skipped and why (for example: tensor, context, pipeline and expert parallel chapters apply to models that
do not fit one card; read them if your window allows, and say if not). Your window has a line (about 250 K to 270 K
tokens): write the learning file source by source as you go, so nothing depends on your context surviving.

Write `docs/program/learning/MECHANISMS-GPU-TRAINING.md` in the form of `MECHANISMS-NEURAL.md`: a header with the
sources and short names; numbered sections; entries `**x.y Title.**` saying what the mechanism can and cannot do,
with the counterexample that shows the limit, quotes with their location; formulas and figures where the material
gives them (memory per parameter, activation memory, ring all-reduce traffic, the ops-to-bytes ratio). No leaderboard
figures, no "X beat Y", no opinion about our work (that goes in the plan).

## 2. Redesign the card use (the plan's affected decisions, in the same hypothesis form)

From your learning entries and the measured rates, nothing run: which jobs share a card and how (one process with
streams, several processes under MPS, MIG slices, time slicing, or one job filling the card with a larger batch),
which jobs span cards and how (DDP over the PCIe link, or not), at what batch and precision, what each card's compute
and memory do hour by hour, and what the first 20 minutes measure (which utilisation figures, read how). Answer his
question head on: where each card's compute and memory go, and why a figure left idle is idle.

Before editing the plan, read `docs/program/learning/MECHANISMS-NEURAL.md` and `MECHANISMS-DATA.md` in full yourself
(the Read tool, no offset or limit), then `research-tree/build/COMPARISON-PLAN-STATE.md` and the plan. Revise M2, M3,
M4 and M6 at least, and any other decision your redesign changes (say "changed" in it); keep the seven labels and the
traps in the state file's "Traps for writing the hypothesis file". Cite your new entries as `G 3.2` in the text and put
`record: docs/program/learning/MECHANISMS-GPU-TRAINING.md` in each Rests on that uses them (the gate checks only N and
D entries; never write a capital N or D followed by a space and a digit unless it is a real entry). Update the plan's
answer-in-short, shortfalls, machine, consistency and "needs the owner's word" sections to match. Then run
`node tools/check-hypothesis.mjs docs/program/hypotheses/one-model/COMPARISON-PLAN-HYPOTHESIS-2026-12-02.md` and fix
what it lists.

## 3. Notes for his page (the coordinator builds it from these)

In your state file, a section "Page notes": for each of the three cards, the lanes over the eight hours (slots with
start and end), what shares the card in each slot and how (one or two words), how full its compute and its memory are
expected to be (a rough share, marked estimate), what spans cards; what the first 20 minutes measure; what is not known
yet. Plain words, no file paths or record ids.

## Rules

Nothing installed, rented or run (teaching downloads and the text conversion only); no questions to the owner; no
review; commit nothing. Done: the learning file, the revised plan passing the check, the page notes. Return a report
of at most 250 words: the files written, the check's result, the redesign in five lines, what is unknown.
