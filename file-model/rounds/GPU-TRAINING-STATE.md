# GPU training: learn, then redesign the use of the three rented cards (state)

Started 2026-12-02 by the session briefed with `research-tree/build/briefs/GPU-TRAINING-LEARN-DESIGN.md` (kind analyse,
Opus; cap 8 M). The owner's words of 2 Dec 2026 are quoted in full in that brief and outrank this file.

Deliverables: `docs/program/learning/MECHANISMS-GPU-TRAINING.md` (the learning, entries `G x.y`) and the revised
`docs/program/hypotheses/one-model/COMPARISON-PLAN-HYPOTHESIS-2026-12-02.md` (decisions M2, M3, M4, M6 and any other the
redesign changes). Page notes for the coordinator at the end of this file.

## Sources (teaching material; rule 8 of the research-method rules: no yes needed, scope written here)

All under `research-tree/build/teaching/gpu-training/<folder>/`, raw file and a `.txt` beside it (HTML converted by a
node script in the session's scratchpad, PDFs by pdftotext). Downloaded 2026-12-02 with curl, a generic browser
user agent, nothing of this project in any request. Sizes: raw bytes, then text characters.

| folder | what | raw | text | why its scope fits |
|---|---|---|---|---|
| hf-ultrascale-playbook | Hugging Face, The Ultra-Scale Playbook (2025), static page | 789,237 | 197,377 | A course-length text on training from one card to thousands: memory of training, recomputation, accumulation, profiling, data parallel, ZeRO and FSDP, tensor/context/pipeline/expert parallel, finding a configuration, the GPU primer, kernels, fusion, FlashAttention, mixed precision and FP8, collectives and overlap math. Wider than the task on training; it does not cover several jobs on one card or data loaders, which the official manuals below cover. |
| nvidia-dl-perf-gpu-background | NVIDIA Deep Learning Performance: GPU Performance Background | 322,628 | 25,523 | The maker's teaching chapter on how a GPU executes a layer: SMs, tensor cores, math, memory and latency limits, the ops-to-bytes ratio. |
| nvidia-dl-perf-matmul | Same guide: Matrix Multiplication Background | 329,086 | 26,309 | Tiles, waves, tile and wave quantization, tensor-core sizes: why a small matrix cannot fill the card. |
| nvidia-mps | NVIDIA MPS manual: index, When to use MPS, Architecture, MPS v3 memory partitioning, Appendix environment variables | 247,223 (5 pages) | 79,345 | The defining documentation of one of the ways to share a card between processes; covers every limit and mode. |
| nvidia-mig-user-guide | NVIDIA MIG User Guide: index, Introduction, Concepts, Supported GPUs, Supported MIG profiles, Deployment considerations, Supported configurations | 225,805 (7 pages) | 40,922 | The defining documentation of hardware partitioning, with the RTX PRO 6000 profile table. Command chapters not fetched (commands, not mechanisms). |
| nvidia-dcgm-feature-overview | NVIDIA DCGM user guide, Feature overview | 202,608 | 82,885 | The defining list of profiling metrics (SM active, SM occupancy, tensor active, DRAM active, PCIe bytes): what a utilisation figure means. |
| nvidia-nccl-troubleshooting | NCCL user guide: Troubleshooting index and GPU troubleshooting | 177,379 (2 pages) | 8,242 | The library that carries all-reduce between the cards: PCIe peer-to-peer, ACS, IOMMU, topology in a VM or container. |
| pytorch-cuda-semantics | PyTorch 2.15 notes: CUDA semantics | 470,414 | 73,926 | Streams, asynchronous execution, the caching allocator, TF32 and reduced-precision reductions, pinned memory, CUDA Graphs. |
| pytorch-tuning-guide | PyTorch Performance Tuning Guide | 203,824 | 22,002 | The framework's list of the mechanisms that keep the card busy. |
| pytorch-ddp-note | PyTorch 2.15 notes: Distributed Data Parallel | 197,332 | 10,161 | How DDP buckets gradients and overlaps all-reduce with backward. |
| pytorch-data | PyTorch 2.15 torch.utils.data | 869,649 | 46,593 | Loader processes, batching, collate, pinning, the multi-process memory traps. |
| google-tuning-playbook | Google Research, Deep Learning Tuning Playbook, README | 119,966 | (markdown) | Choosing the batch size against hardware and steps; how long to train when compute-bound; input pipeline and evaluation cadence. |
| nvidia-rtx-pro-6000-workstation | Maker page and datasheet (PDF) | 314,582 + 311,997 | 18,628 + 9,552 | Card facts. |
| nvidia-rtx-pro-6000-server | Maker page with its spec table | 589,681 | 18,525 | Card facts. |
| nvidia-rtx-blackwell-whitepaper | NVIDIA RTX Blackwell GPU Architecture whitepaper (PDF) | 8,283,392 | 121,032 | Card facts (GB202 section, RTX 5070 table 6); searched, not read as teaching. |
| runpod-docs | RunPod documentation, llms-full.txt | 2,790,585 | (text) | Searched for MIG, MPS, shared memory, NVLink, PCIe, multi-GPU; not read as teaching. |

## What was read in full and what was skipped (so far)

- NG: sections 1 to 6 in full (the site's navigation and legal notices skipped). NM: sections 1 to 3 in full.
- UP, by line of `hf-ultrascale-playbook/index.txt`: read 40-594 (overview; training on one GPU; data parallel; ZeRO),
  1202-1751 (finding a configuration; GPU primer, kernels, fusion, FlashAttention, mixed precision, FP8), 2229-2528
  (ring all-reduce, barrier, NCCL; A1 profiling; A2 scales; A3 overlap math for DP and ZeRO-3). Skipped: 594-1202
  (tensor, sequence, context, pipeline, expert parallel, 5D summary: they split a model that does not fit one card; the
  window did not allow), 1751-1989 (conclusion, references), 1991-2229 (A0 code examples of each primitive; the
  definitions are restated under Ring AllReduce), 2528-end (TP and PP communication analysis).
- Card facts: DS-W specification page in full; DS-S spec table; WP GB202 lines and table 6 rows; MIG Supported GPUs row;
  RP searched by term.
- NOT YET READ (the hand-over below): MPS, MIG (except the GPU row), DCGM, NCCL, PC, PT, PD, PL, GT.

## Hand-over (2026-12-02, this helper stopped at its window line: 223 K of a 274 K hard line)

**Why it stopped early.** The two NVIDIA texts carried about 13 K tokens of site navigation and legal text each (the
converter keeps them; read by line range next time), the two learning files cost 20 K, and a failed Edit call (this
helper kind has no Edit tool) duplicated a 10 K chunk. Read and Write and Bash are the tools; the learning file is
appended by writing a chunk file to the scratchpad and replacing a unique marker in the file with it (a ten-line node
script; rewrite it in the new scratchpad).

**Done.** Sources downloaded and converted (table above). Learning file `docs/program/learning/MECHANISMS-GPU-TRAINING.md`
holds: header with sources; 1.1-1.7 (GPU execution: SMs, waves and tail, math/memory/latency limits, ops-to-bytes,
operation kinds, GEMM intensity, tiles, tile and wave quantization); 2.1-2.4 and 2.6 (card facts with quotes; computed
188 SMs, dense BF16 about 480-504 TFLOPS or half, ops:byte about 281-301; RTX 5070 figures; RunPod's silence on MPS,
MIG-in-pod, NVLink; /dev/shm default 64 MB); 3.1-3.3 (precision); 4.1-4.6 (memory per parameter, activation formula,
recomputation, accumulation, ZeRO/FSDP); 5.1-5.2 (batch); 9.1-9.4 (data parallel, collectives and ring traffic,
overlap ratio, other parallel forms not read); 10.1-10.2 (configuration steps, kernels, fusion, FlashAttention).

**Left, in order (two fresh helpers would fit; one helper risks the same line).**
1. Learning, second half (about 55 K tokens of reading). Read by line range in the `.txt` files: MPS `when-to-use-mps.txt`
   (all), `architecture.txt` (all), `index.txt` (all), `mpsv3-memory-partitioning.txt` (concept part), and the entries
   CUDA_MPS_ACTIVE_THREAD_PERCENTAGE and CUDA_MPS_PINNED_DEVICE_MEM_LIMIT in `appendix-environment-variables.txt`;
   MIG `introduction.txt`, `concepts.txt`, `deployment-considerations.txt`, `supported-mig-profiles.txt` lines 1335-1500
   (the RTX PRO 6000 table: 1g.24gb, 2g.48gb, 4g.96gb and the +gfx/+me forms); DCGM `feature-overview.txt` lines
   2425-2665 and 2735-2968; NCCL `gpu.txt` (all); PC `cuda.txt` lines 81-310 (TF32, reduced-precision reductions),
   309-560 (asynchronous execution, streams, memory management), 1140-1450 (best practices, pinned memory, CUDA Graphs);
   PT `tuning_guide.txt` (content lines only); PD `ddp.txt` (content); PL `data.txt` lines 105-410; GT `README.md` lines
   187-390, 1149-1368, 1368-1510. Then fill the markers in the learning file: `<!-- batch entries from GT go here -->`
   (5.3 on), `<!-- sections 6 to 8 go here -->` (6 keeping the card fed: asynchronous launch, launch overhead, CUDA
   Graphs, loaders, pinned memory; 7 profiling and what a utilisation figure means; 8 several jobs on one card:
   streams, MPS, MIG, time slicing), `<!-- across-card entries from PD and NCCL go here -->` (DDP buckets; NCCL over
   PCIe in a container), entry 2.5 (MIG table), and the header's reading list; remove `<!-- append point -->`.
2. Design: read `MECHANISMS-NEURAL.md` and `MECHANISMS-DATA.md` in full (the gate wants it in the same window as the
   edit), then this file, `COMPARISON-PLAN-STATE.md`, the plan, and the learning file; revise M2, M3, M4, M6 and what
   else changes; run `node tools/check-hypothesis.mjs` on the plan; write the page notes below.

**Design reasoning already worked out (from entries written; to be checked against the plan's real job sizes).**
- Why one small job leaves a 96 GB, 188-SM card idle: its state is 16-20 bytes per parameter (G 4.2), about 10-12 GB
  for 0.6 B; the card fills only when each matrix product has at least 188 output tiles (G 1.7): with 256x128 tiles
  and hidden size h, a projection needs at least 188 x 32,768 / h tokens per micro-batch for one wave (about 6,000 at
  h = 1024) and about four times that to make the tail small (G 1.2); element-wise and normalisation work stays memory
  bound and gains only the bandwidth ratio (G 1.4, G 2.4). Levers: a larger micro-batch up to the global batch the
  optimiser wants (G 5.1, G 5.2; GT still to read); several jobs on one card to use idle SMs and memory (MIG: up to
  4 x 24 GB, each a quarter of the SMs; MPS: concurrent kernels of several processes; to be read); data parallel across
  the three cards for the largest job when each card computes enough tokens per step to hide the all-reduce over PCIe:
  ratio (b / (2T)) x ((DP-1)/DP) x (peak_flops / peak_bw) <= 1 (G 9.3), which for DP = 3, b = 4 and an effective
  PCIe all-reduce bandwidth of tens of GB/s asks for roughly ten thousand or more tokens per card per step (estimate).
- First 20 minutes, to be measured: dense BF16 rate with FP32 accumulate (full or half, G 2.3); the link (all-reduce
  bus bandwidth across three cards, PCIe peer-to-peer or not); whether the three cards are one machine; MIG mode and
  whether a pod may enable it; whether an MPS daemon starts in the container; /dev/shm size; per job the profiling
  metrics that say which limit holds (G 7 once written).

**Tokens.** This helper: about 2 M (estimated from its context sizes; the coordinator's meter is the count).

## Second session (2026-12-02, briefed by the coordinator with this file's hand-over; cap 6 M)

**Learning finished.** Read in full, by the hand-over's ranges: MPS `index.txt` 193-297, `when-to-use-mps.txt`
193-1545, `architecture.txt` 193-397, `mpsv3-memory-partitioning.txt` 193-600 and 794-831 (concepts, pressure handling,
known limitations; the command examples and diagnostics skipped), `appendix-environment-variables.txt` 318-440 (the two
variables and the per-context opt-in); MIG `introduction.txt`, `concepts.txt`, `deployment-considerations.txt`,
`supported-configurations.txt` (all content), `supported-mig-profiles.txt` 193-212, 1335-1774 and 3975-4006 (RTX PRO 6000
table 9, Universal MIG, profile references); DCGM `feature-overview.txt` 2425-2665 and 2735-2968 (2665-2735, the load
generator, skipped); NCCL `gpu.txt` and `troubleshooting.txt` (all); PC `cuda.txt` 81-712 (TF32, reductions, FP16
accumulation, asynchronous execution, streams, backward stream semantics skimmed, memory management, allocator settings),
1081-1095, 1256-1450 (pinned memory, DDP advice, CUDA Graphs to its constraints); PT `tuning_guide.txt` 86-562 (all
content, CPU part included); PD `ddp.txt` 26-240 (prose; code lines skipped); PL `data.txt` 26-58, 105-145, 269-445 and
the loader arguments at 529-546; GT `README.md` 187-390 and 1149-1510. Also UP 330-372 (the profiling passage) to check
what it says of launch overhead.

**Written into the learning file:** 2.5 (MIG table); 3.4 (TF32 and accumulation settings, new); 5.3-5.7 (GT: batch and
speed, the saturation test, the critical batch, how long to train, evaluation); 6.1-6.6 (keeping the card fed); 7.1-7.7
(what each utilisation counter means, and their limits); 8.1-8.6 (time slicing, streams, MPS, MIG, the four side by side,
which for which case); 9.5-9.6 (DDP buckets; NCCL over PCIe in a VM or container); the header's reading list. Markers
removed.

**Entries of the first session checked; none found wrong.** Re-derived: 2.3 (24,064 / 128 = 188 SMs; 1024 operations per
SM per clock from the RTX 5070's 123.5 FP16-accumulate TFLOPS at 48 SMs and 2512 MHz, the same figure from the RTX 5070
Ti's 175.8 at 70 SMs and 2452 MHz in WP table 5; 504 and 480 dense TFLOPS); 4.2; 9.3 (the corrected ratio). One
addition, not a correction: 2.3's "half rate" question now has 3.4 beside it (FP16 accumulation can reach the full rate
on a card that halves FP32 accumulation; BF16 cannot).

**Design (written before the plan edit; the plan's M2, M3, M4, M6 carry it).** Read for it: MECHANISMS-NEURAL and
MECHANISMS-DATA in full (Read, no offset), COMPARISON-PLAN-STATE, the plan, DATA-CONTRACT-STATE (his words),
facts/teacher-cards, PIPELINE-DETAIL lines 70-82, 421-456, 540-580 (rates, P11, the reading-rate count).
- Why the old plan idles a card (his question): full fine-tuning state is 16-20 bytes a parameter (G 4.2): 0.6 B is
  about 10-12 GB, 150 M about 2.5-3 GB, of 96. At the 12 GB card's batches (8 questions: about 5,600-8,200 tokens a
  step) a projection has about one wave of 256x128 tiles on 188 SMs (G 1.7: one wave needs 188 x 32,768 / h tokens,
  6,000 at h = 1024, 8,000 at h = 768); four waves (G 1.2) need about 24,000-32,000 tokens a micro-batch. So most memory
  and much of the SM time sit idle; the 2.5x speed assumption was the 12 GB card's job shape on a 3.9x-SM card.
- Speed, estimate: the 12 GB card's measured training ran at about 35 % of its dense FP32-accumulate peak (28,000 x 6 x
  137 M = 23 TFLOPS of 61.7; 5,700 x 6 x 0.6 B = 20.5). At the same share on a filled 96 GB card: 4.1x (half rate) to
  8.2x (full rate) (G 2.3, 2.4). Planning figure 4x (the half-rate case); counts come from the measured rate.
- Sharing (G 8): MIG out (a tenant cannot switch it on; fixed quarters lend nothing, G 8.4); time slicing out as the
  means (cannot fill idle SMs, G 8.1); streams in one process out for separate training jobs (one interpreter, G 8.2);
  MPS chosen for the small graph jobs beside each main job (G 8.3: their few blocks are its named case), each capped in
  threads and memory, below-normal priority; fallback without MPS: the same processes time-sliced, under the same
  one-fifth rule. A filled math-bound main job leaves little for a second big job (G 8.6), so two big jobs never share.
- Spanning (G 9): no DDP in the first block. With a filled micro-batch the PCIe all-reduce would hide (G 9.3: ratio
  (b / 2T) x (2/3) x (F / B) is about 0.4 at T = 32,000 tokens, b = 4, F = 180 TFLOPS achieved, B = 20 GB/s assumed),
  but spanning adds no throughput to independent jobs, couples their faults and takes SMs for NCCL (G 9.1). The link is
  measured for the extra block's single big job.
- Batch rule: the global batch and its learning rate fixed before renting on the PC (G 5.3), reached there by
  accumulation; on the card the fewest accumulation steps that fit: micro-batch from the fill rule up to where time per
  step grows in proportion (G 5.4), within the job's memory share. Retriever: gradient caching keeps InfoNCE's in-batch
  set the same. BF16 autocast with FP32 master weights; no FP8 (G 3.3); no recomputation while memory allows (G 4.4);
  fused kernels and FlashAttention (G 10.2); shapes padded to a few lengths (G 6.2, 6.6); data pre-tokenized in RAM as
  arrays, pinned, two persistent workers a card, /dev/shm 8 GB or more (G 6.3, 6.4, 2.6).
- Timing fix found by the third session (point 2): re-encoding 3:40-4:20, merge refit on the processors 4:20-5:00.

## Page notes (for his page; plain words; every share is an estimate until the first 20 minutes)

Picture: three card lanes over 0:00 to 8:00; inside each lane a thick bar for the main job and a thin bar under it for
the small jobs sharing the card; a band for the processors and memory; a dashed 8:00-10:00 extension; a marker "queue"
where a card whose main job ends early takes the next item.

- **Card 1, the pipeline.** 0:00-0:20 speed check (alone). 0:20-3:40 meaning search model trains, big batch (main) +
  two graph variants beside it (shared). 3:40-4:20 the evaluation code is read again by the tuned search model (big
  batch) + the variants. 4:20-7:30 the small reader trains, big batch + the variants. 7:30-8:00 final validation
  reading (alone). Compute: near full while training (about 8 to 9 in 10 of the time, estimate). Memory: about 40-50 GB
  main job + about 8 GB for the variants + 10 GB reserve, of 96 (estimate).
- **Card 2, the graph family.** 0:00-0:20 check. 0:20-7:30 the graph family's reader trains, big batch (main); beside
  it the graph model and its no-attention twin (0:20 to about 4:00), then two or three more variants (about 4:00-7:30)
  (shared). 7:30-8:00 validation. Compute near full; memory about 45 GB + 10 GB + reserve (estimate).
- **Card 3, the big reader.** 0:00-0:20 check. 0:20-7:30 the big reader (0.6 B) trains, big batch (main); beside it the
  big graph variant (6 layers, 512 wide) and two other variants (shared). 7:30-8:00 validation, on both shortlists.
  Compute near full; memory about 55 GB + 12 GB + reserve (estimate).
- **How the card is shared:** "big batch" = one job fills the card by taking more work per step; "shared" = small jobs
  run at the same moment beside it through the card's sharing service, each with a fixed cap on its threads and memory.
  If the service cannot start in the pod, the small jobs take turns with the main job instead (slower for them).
- **What spans cards:** nothing in the first eight hours; each card runs whole jobs. The link between the cards is
  measured once, for the extra block only.
- **Where the rest goes, and why some stays idle:** memory past what the best batch needs buys no speed (a bigger batch
  past the point where the card is full only makes each step longer); it is kept as headroom for peaks and for the next
  job in the queue. Compute left idle is the part of each step that is waiting on memory or on the processor (sums,
  normalising, the optimiser's update, data hand-over); the small jobs beside the main one fill part of it.
- **Processors and memory band:** two loader workers per card on data already cut into tokens and held in memory; the
  rest at low priority: merge refit 4:20-5:00, the validation measure every 30 minutes, calibration 7:30-8:00.
- **The first 20 minutes measure:** the card's real speed on 16-bit math (full or half) and its memory speed; whether
  the three cards talk directly and how fast; whether the sharing service starts in the pod; for each main job, the
  batch at which the card stops getting faster, its memory there, and its speed with and without the small jobs; how
  long each step waits for data. Read as: time per step against batch, and the share of time the processors on the
  card are busy and doing matrix work (if the pod allows those counters), not the usual one-number "GPU use", which
  shows 100 % even when one small piece of work runs.
- **Not known yet:** the card's speed (full or half rate on 16-bit training math); whether memory and processors are
  per card or per pod; whether the sharing service and the hardware counters work in the pod; the link speed; the
  data's size, which decides how many passes each job gets and so how early a card reaches the queue.

2 Dec 2026, coordinator: the plan was rewritten by the second helper (M2 to M6 changed); node tools/check-hypothesis.mjs on it: ok. The owner's page source: docs/program/hypotheses/one-model/page/CARD-USE-2026-12-02.html.
