# What each mechanism can and cannot do: training on graphics cards

Compiled 2026-12-02 by the session briefed with `research-tree/build/briefs/GPU-TRAINING-LEARN-DESIGN.md`, from teaching
material it read itself (what was read in full and what was skipped: the end of this header). The lens is the one of
`MECHANISMS-NEURAL.md`: only what a mechanism can and cannot do, with the counterexample that shows the limit. No
leaderboard figures, no "X beat Y", no opinion about our own work (that is in the plan that cites these entries as
`G x.y`). Read it in full before designing how cards are used. The raw sources and their text are under
`research-tree/build/teaching/gpu-training/`; sizes and why each one's scope fits: `research-tree/build/GPU-TRAINING-STATE.md`.

Sources, with the short names used below (section or line given per entry):
- **UP**: Hugging Face (nanotron), *The Ultra-Scale Playbook: Training LLMs on GPU Clusters* (2025), static page.
- **NG**: NVIDIA Deep Learning Performance, *GPU Performance Background User's Guide* (sections 2 to 6).
- **NM**: NVIDIA Deep Learning Performance, *Matrix Multiplication Background User's Guide* (sections 2 and 3).
- **MPS**: NVIDIA *Multi-Process Service* manual (pages: index, When to use MPS, Architecture, MPS v3 memory
  partitioning, Appendix environment variables).
- **MIG**: NVIDIA *Multi-Instance GPU User Guide* (pages: Introduction, Concepts, Supported GPUs, Supported MIG
  profiles, Deployment considerations, Supported configurations).
- **DCGM**: NVIDIA *DCGM User Guide*, Feature Overview, section "Profiling Metrics".
- **NCCL**: NVIDIA *NCCL User Guide*, Troubleshooting, "GPU troubleshooting".
- **PC**: PyTorch 2.15 notes, *CUDA semantics*. **PT**: PyTorch *Performance Tuning Guide*. **PD**: PyTorch 2.15
  notes, *Distributed Data Parallel*. **PL**: PyTorch 2.15, *torch.utils.data*.
- **GT**: Google Research, *Deep Learning Tuning Playbook* (README).
- Card facts: **DS-W** (NVIDIA RTX PRO 6000 Blackwell Workstation Edition datasheet, PDF), **DS-S** (NVIDIA RTX PRO
  6000 Blackwell Server Edition maker page, spec table), **WP** (NVIDIA RTX Blackwell GPU Architecture whitepaper,
  PDF), **RP** (RunPod documentation, llms-full.txt, line numbers).

What was read in full, and what was skipped (the state file gives the line ranges):
- Read in full: NG sections 1 to 6; NM sections 1 to 3; MPS index, When to use MPS, Architecture, the concept parts of
  MPS v3 memory partitioning (limits, backends, reporting, enforcement, hierarchy, pressure handling, known limitations)
  and the two environment variables used here; MIG Introduction, Concepts, Deployment considerations, Supported
  configurations, and the RTX PRO 6000 part of Supported MIG profiles with its profile references; DCGM Profiling Metrics
  (metrics, multiplexing, other tools, metrics on MIG); NCCL GPU troubleshooting; PC TF32, reduced-precision reductions,
  FP16 accumulation, asynchronous execution, streams, memory management and allocator settings, best practices (pinned
  memory, DDP), CUDA Graphs to its constraints; PT whole; PD whole; PL overview, sampler, multi-process loading, memory
  pinning and the loader arguments used here; GT batch size, number of steps, input pipeline, evaluation; UP lines
  40-594, 1202-1751 and 2229-2528 of its text (one card, data parallel, ZeRO; finding a configuration; GPU primer,
  kernels, fusion, FlashAttention, mixed precision, FP8; collectives, NCCL, profiling, appendices A2 and A3).
- Skipped, and why: UP's tensor, sequence, context, pipeline and expert parallel chapters and their appendix analyses
  (they split a model that does not fit one card, 9.4; the first session's window did not allow them); command
  listings of MPS and MIG, MPS locality domains, logging and Tegra notes; other cards' MIG tables; DCGM features other
  than profiling; PC custom allocators, NVLink allocators, cuFFT, JIT and the CUDA Graphs capture examples; PL dataset
  types and the rest of its API reference; GT tuning-method chapters. Card documents (DS-W, DS-S, WP, RP) were searched
  for facts, not read as teaching.

---

## 1. How a graphics card executes the work of training

**1.1 The parts and where the peak comes from.** "NVIDIA GPUs consist of a number of Streaming Multiprocessors (SMs),
on-chip L2 cache, and high-bandwidth DRAM. Arithmetic and other instructions are executed by the SMs; data and code are
accessed from DRAM via the L2 cache." The peak rate is the per-SM rate times the number of SMs times the clock: an
A100 "with 108 SMs and 1.41 GHz clock rate has peak dense throughputs of 156 TF32 TFLOPS and 312 FP16 TFLOPS". (NG
section 2)
- Can: tensor cores multiply small matrix blocks and "can compute and accumulate products in higher precision than the
  inputs", for example FP16 inputs with FP32 accumulation. (NG section 2)
- Cannot: give the peak to anything that is not a matrix product. "When math operations cannot be formulated in terms
  of matrix blocks they are executed in other CUDA cores. For example, the element-wise addition of two half-precision
  tensors would be performed by CUDA cores, rather than Tensor Cores." The peak printed on a card is the tensor-core
  rate; a step made partly of other work never reaches it. (NG section 2)

**1.2 Work is cut into thread blocks; the card is full only when there are many.** A function's threads are grouped
into thread blocks; "a thread block is placed on an SM for execution". "Launching a function with a single thread block
would only give work to a single SM, therefore to fully utilize a GPU with multiple SMs one needs to launch many thread
blocks"; "typically one wants the number of thread blocks to be several times higher than the number of SMs". The rule
of thumb: "If the number of thread blocks is at least roughly 4x higher than the number of SMs, and thread blocks
consist of a few hundred threads each, then there is likely sufficient parallelism." (NG sections 3 and 6)
- Cannot avoid the tail: at the end of a function "only a few active thread blocks remain". **Counterexample:** an
  8-SM card running 12 blocks, one per SM at a time: "the first wave utilizes 100% of the GPU, while the 2nd wave
  utilizes only 50%". "For the higher-end GPUs, typically only launches with fewer than 300 thread blocks should be
  examined for tail effects." (NG section 3, figure 3)
- GPUs hide the latency of one instruction by switching to other threads, so "the number of threads needed to
  effectively utilize a GPU is much higher than the number of cores or instruction pipelines". (NG section 3)

**1.3 Three limits: math, memory, latency; the ops-to-bytes ratio.** "Performance of a function on a given processor is
limited by one of the following three factors; memory bandwidth, math bandwidth and latency." With memory and math
overlapped, time = max(T_mem, T_math), T_mem = bytes accessed / memory bandwidth, T_math = operations / math bandwidth.
So a function is math limited exactly when its arithmetic intensity (operations / bytes) exceeds the card's ops:byte
ratio (math bandwidth / memory bandwidth); below it, it is memory limited. (NG section 4)
- **Figures given:** a linear layer with 4096 outputs, 1024 inputs at batch 512: 315 FLOPS/B, math limited; the same
  layer at batch 1: 1 FLOPS/B, memory limited; ReLU 0.25 FLOPS/B; layer normalisation under 10 FLOPS/B. (NG table 1)
- Cannot: make a small job fast by intensity alone. "If the workload is not large enough, or does not have sufficient
  parallelism, the processor will be under-utilized and performance will be limited by latency." **Counterexample:** one
  thread that reads 16 bytes and does 16,000 operations has intensity 1000 and should be math limited, yet "creating
  only a single thread grossly under-utilizes the GPU, leaving nearly all of its math pipelines and execution resources
  idle". (NG section 4)
- The ratio is "a first-order approximation; profiler information should be used if more accurate analysis is needed":
  real kernels read some inputs more than once and run address and control instructions too. (NG section 4)

**1.4 Three kinds of operation and what usually limits each.** Element-wise (activations, scale, bias, add): "tend to
be memory-limited". Reductions (pooling, normalisation, softmax): "low arithmetic intensity and thus are memory
limited". Dot products (fully connected layers, attention projections): "can be math-limited if the corresponding
matrices are large enough. However, for the smaller sizes, these operations end up being memory-limited"; "a
fully-connected layer applied to a single vector (a tensor for a mini-batch of size 1) is memory limited". (NG
section 5) The order of diagnosis: latency if there is not enough parallelism; else math or memory by the ratio. (NG
section 6)

**1.5 A matrix product: its intensity grows with its size.** An M x K by K x N product needs 2MNK operations; with
two-byte elements it reads and writes 2(MK + KN + MN) bytes, so its intensity is MNK / (MK + KN + MN). **Counterexample
in numbers:** 8192 x 128 x 8192 has 124.1 FLOPS/B, below a V100's 138.9, and is memory limited; 8192 x 8192 x 8192 has
2730 and is math limited. "Matrix-vector products ... where either M=1 or N=1, are always memory limited; their
arithmetic intensity is less than 1." (NM section 2)

**1.6 Tiles, and the sizes tensor cores want.** A product is computed by cutting the output into tiles, one per thread
block. "Larger tiles have more data reuse, allowing them to use less bandwidth and be more efficient than smaller
tiles. On the other hand, for a problem of a given size, using larger tiles will generate fewer tiles to run in
parallel, which can potentially lead to under-utilization of the GPU." The library picks a tile by a heuristic, or a
framework's "benchmark" mode times the choices once per session. "If a GEMM is too small, the reduction in either tile
efficiency or tile parallelism will likely prevent the GPU from running at peak math utilization"; "larger GEMMs achieve
higher throughput"; "it is sometimes possible to increase the GEMM size (use more weights) for only a small increase in
duration", and a longer K amortises set-up. Tile sizes from most to least efficient: 256x128 and 128x256, 128x128,
256x64, 128x64, 64x64. (NM section 2.3, figures 3 to 5)
- Dimensions should be multiples of 16 bytes (8 elements in FP16; 64 elements on A100) "for best efficiency"; since
  cuBLAS 11 tensor cores are used regardless, at lower efficiency. (NM section 2.2, table 1)

**1.7 Tile and wave quantization: why a small product cannot fill a large card.** Tile quantization: a dimension not
divisible by the tile leaves tiles that do full math on little data; going from N = 128 to N = 136 with 256x128 tiles
adds a tile per row holding "8/128 = 6.25% useful data". Wave quantization: "the total number of tiles is quantized to
the number of multiprocessors"; an A100 has 108 SMs, so with one 256x128 tile per SM a wave is 108 tiles. **Counterexample
in numbers:** M = 2304, K = 4096: at N = 1536 there are 9 x 12 = 108 tiles, one full wave; at N = 1544, 117 tiles, one
full wave and "a 'tail' wave of only 9 tiles" that "takes nearly the same time to execute as the full 108-tile wave";
"GFLOPS roughly halve and duration roughly doubles". (NM section 3)
- Can: choose sizes so the tile count is a whole number of waves, or many waves so the tail is a small share.
- Cannot: fill the card with a product whose tile count is below the number of SMs; nothing about such a product
  changes that except making it larger (more rows: a larger batch) or running other work beside it on the idle SMs
  (section 8). (Follows from NM section 3 and NG section 3.)

---

## 2. The cards: figures with their source

**2.1 RTX PRO 6000 Blackwell, Workstation Edition.** "NVIDIA CUDA Cores 24,064"; "Single-Precision Performance 126
TFLOPS"; "AI TOPS 4000" (footnotes 1, 2); "GPU Memory 96 GB GDDR7 with ECC"; "Memory Interface 512-bit"; "Memory
Bandwidth 1792 GB/s"; "System Interface PCIe 5.0 x16"; "MIG Support: Up to 4x 24 GB, Up to 2x 48 GB, Up to 1x 96 GB";
"Total board power: 600 W". "Universal MIG: Divide a single RTX PRO 6000 Blackwell into multiple isolated instances,
each with dedicated resources." (DS-W, specifications and page 2)

**2.2 RTX PRO 6000 Blackwell, Server Edition.** Spec table: "CUDA Parallel Processing Cores 24,064"; "NVIDIA RT Cores
188 (4th Gen)"; "FP4 Tensor Core 4 PFLOPS"; "FP8 Tensor Core 2 PFLOPS"; "FP16 | BF16 Tensor Core 1 PFLOP"; "TF32 Tensor
Core 234 TFLOPS"; "Single-Precision Performance (FP32) 120 TFLOPS"; "GPU Memory 96 GB GDDR7"; "Memory Interface 512-bit";
"Memory Bandwidth 1597 GB/s". MIG: "enabling the creation of up to four fully isolated instances. Each MIG instance has
its own high-bandwidth memory, cache, and compute cores." (DS-S, spec table and MIG paragraph) The MIG guide lists it as
"GB202", compute capability "12.0", "96GB", 4 instances. (MIG, Supported GPUs)

**2.3 What is computed from those figures, and what is not in them.**
- SMs: 188 (computed: 24,064 CUDA cores at 128 per SM, the per-SM figure of every Blackwell RTX table in WP; and 188 RT
  cores at one per SM). The full GB202 chip has 192 SMs and "128 MB of L2 cache" (WP, GB202 section); the L2 of the
  PRO 6000 itself is not stated in the sources read.
- Dense BF16 rate. The sources print "1 PFLOP" (DS-S) and do not say, in the text read, whether it is with sparsity.
  WP's convention for these tables: the second number is "Effective TOPS / TFLOPS using the Sparsity Feature". The
  per-SM rate of a Blackwell RTX SM in WP (RTX 5070: 123.5 dense FP16 TFLOPS with FP16 accumulate on 48 SMs at 2512
  MHz, which is 1024 operations per SM per clock) times 188 SMs times the clock implied by the FP32 figure (126 TFLOPS /
  (24,064 x 2) = 2.62 GHz) gives about 504 dense TFLOPS (about 480 for the Server Edition's 120 FP32 TFLOPS): "1 PFLOP"
  is then the sparse figure. Whether BF16 with FP32 accumulate runs at that full rate on this card is not stated in the
  sources read; on the GeForce RTX 5070 it runs at half (61.7 against 123.5, WP table 6). So the dense BF16 rate with
  FP32 accumulate is about 480 to 504 TFLOPS, or half that: a measurement, not a fact yet.
- Ops-to-bytes ratio (1.3): about 504 / 1.792 = 281 FLOP per byte (Workstation) or 480 / 1.597 = 301 (Server) at the
  full rate; half that at the half rate. A layer needs at least that intensity to be math limited.
- No NVLink: DS-W lists "System Interface PCIe 5.0 x16" and no NVLink row; RP has no mention of NVLink. Cards in one
  machine talk over PCIe. PCIe 5.0 "provides double the bandwidth of PCIe Gen 4" (DS-W); a figure in GB/s is not in the
  sources read (the usual figure, about 64 GB/s each way before overheads, is an assumption to be measured).

**2.4 GeForce RTX 5070 (the 12 GB card the rates were measured on).** "SMs ... 48"; "Tensor Cores / SM 4 (5th Gen)";
"GPU Boost Clock (MHz) 2512"; "Peak FP16 Tensor TFLOPS with FP32 Accumulate 61.7/123.5"; "Peak BF16 Tensor TFLOPS with
FP32 Accumulate 61.7/123.5"; "Peak FP8 Tensor TFLOPS with FP32 Accumulate 123.5/246.9"; "Peak FP32 TFLOPS (non-Tensor)
30.9"; "12 GB GDDR7"; "Memory Interface 192-bit"; "Memory Bandwidth 672 GB/sec"; second figures "using the Sparsity
Feature". The full GB205 chip has "49,152 KB L2 Cache". (WP, appendix C, table 6)
- Computed ratios, PRO 6000 Workstation over RTX 5070: SMs 188 / 48 = 3.9; memory bandwidth 1792 / 672 = 2.7; memory
  96 / 12 = 8; dense BF16 with FP32 accumulate about 8.2 at the full rate or 4.1 at the half rate (2.3). A job limited
  by memory bandwidth gains about 2.7 times, one limited by tensor math 4 to 8 times, one limited by latency or by its
  input pipeline little or nothing (1.3, section 6).

**2.5 MIG profiles on this card.** The guide's table for the RTX PRO 6000 Blackwell (Workstation, Max-Q Workstation and
Server editions, 96 GB): "MIG 1g.24gb", a quarter of the memory, a quarter of the SMs, a quarter of the L2, one copy
engine, up to 4 instances; "MIG 2g.48gb", half of each, two copy engines, up to 2 instances; "MIG 4g.96gb", the whole
card, one instance. The suffixes change only media and graphics engines: "+me" includes "at least one media engine",
"-me" "Excludes all media engines for pure compute workloads", "+gfx" "Adds support for graphics APIs". Minimum driver
"R575 (>= 575.51.03)". (MIG, Supported MIG profiles, table 9 and Profile References; Deployment considerations)
- Not in the table: the SM count of an instance. MIG mode can hold SMs back: in the guide's A100 example the whole-card
  instance has 98 SMs of the card's 108 (DCGM, Understanding Metrics, the `nvidia-smi mig -lgip` listing; 108 from NG
  section 2). For this card the count per instance is a reading at the connection.
- Which mixes of sizes may share one card is drawn in a figure, not given in the text read ("Figure 13 Profiles on
  NVIDIA RTX PRO 6000 ..."); the datasheet's line is "Up to 4x 24 GB, Up to 2x 48 GB, Up to 1x 96 GB" (DS-W).
- Who can switch it on, and what it costs: 8.4.

**2.6 What RunPod's documentation says.** Searched in full text for MIG, MPS, shared memory, NVLink, PCIe and multi-GPU
(RP). MPS: no mention. MIG: only in tables of other clouds' catalogues ("`MIG 1g.24gb` and `MIG 2g.48gb` types", RP
line 10037) and a sizing table ("PRO 6000 MIG 24GB", RP line 26909); nothing on turning MIG on inside a pod. NVLink: no
mention. Shared memory: "Increase `/dev/shm` when configuring your pod. The default (64 MB) is too small for large
tensor-parallel workloads. Set it to at least 8 GB." (RP line 6076). Multi-node work is "Instant Clusters" (RP line
5002). Whether three cards are one pod in one machine, and whether MIG or MPS can be used in it, is not in the
documentation: a count at the connection.

---

## 3. Precision

**3.1 The formats and what each gives up.** float32: 1 sign, 8 exponent, 23 mantissa bits; float16: 1, 5, 10;
bfloat16: 1, 8, 7; float8 e4m3: 1, 4, 3; float8 e5m2: 1, 5, 2. "float16 sacrifices a lot of range while bfloat16
maintains the full range" of float32, "at the cost of sacrificing more precision": the first number after 1.00 is about
10^-3 away in float16 and ten times farther in bfloat16; "e4m3 can represent only 7 and e5m2 only 3 numbers in the
interval [1,2]". (UP, Mixed precision training)

**3.2 Mixed precision: three devices make 16-bit training match 32-bit.** "Naively switching all the tensors and
operations to float16 unfortunately doesn't work, and the result is usually diverging losses." The fixes: an FP32 copy
of the weights (small updates otherwise underflow and a weight that reaches 0 "will remain at 0"); loss scaling (scale
the loss before backward, unscale the gradients after, so small gradients do not underflow); FP32 accumulation of sums
and averages. (UP, FP16 and BF16 training)
- Can: run the matrix products at the 16-bit tensor-core rate (1.1) and halve the activations (4.3).
- Cannot: save memory on the model's own state. "Mixed precision training itself doesn't save memory; it just
  distributes the memory differently across the three components, and in fact adds another 4 bytes over full precision
  training if we accumulate gradients in FP32." (UP, Memory for weights/grads/optimizer states)

**3.3 FP8.** "On NVIDIA's H100 GPU, FP8 matrix multiplications (GEMM operations) achieve twice the theoretical FLOPS of
BF16." The limit is stability: "numerical instability often leads to loss divergence"; "instability increases as
learning rates rise for a fixed model size"; ranges must be normalised before casting, per tile in one published
scheme (1x128 for activations, 128x128 for weights), so outliers weigh less. Memory per parameter in the approaches
listed runs from 20 bytes (BF16 with FP32 master weights and FP32 gradient accumulation) to 9 or 10 bytes. "FP8 remains
(in early 2025) an experimental technique." (UP, FP8 pretraining, table)
- Cannot: be assumed to train a given model as BF16 does; it is a change of numerics that has to be shown on the run.

**3.4 TF32, and the precision of the sums inside a product.** "TF32 tensor cores are designed to achieve better
performance on matmul and convolutions on torch.float32 tensors by rounding input data to have 10 bits of mantissa, and
accumulating results with FP32 precision, maintaining FP32 dynamic range"; in the note's A100 example the product ran
"~7x faster" with a relative error "approximately 2 orders of magnitude larger" than in float32. For matrix products the
flag "defaults to False in PyTorch 1.12 and later"; the newer setting is fp32_precision "ieee" or "tf32". (PC, TF32)
torch.set_float32_matmul_precision takes "highest" (the default), "high" or "medium". (PT, Enable Tensor cores) BF16
products use reduced-precision reductions by default ("set to True by default for BF16"). "Certain GPUs have increased
performance when doing all FP16 GEMM accumulation in FP16, at the cost of numerical precision and greater likelihood of
overflow" (allow_fp16_accumulation). (PC, Reduced Precision Reduction; Full FP16 Accumulation)
- Can: on a card whose tensor rate with FP32 accumulation is half its rate with FP16 accumulation (the RTX 5070, 2.4), FP16
  accumulation reaches the higher rate, at the stated risk.
- Cannot: do the same for BF16: the text read offers no BF16 accumulation in BF16, so a BF16 job runs at the card's
  FP32-accumulate rate (2.3). **Counterexample:** a model kept in float32 runs several times faster or slower by one flag
  that is off by default; a rate measured without saying the setting is not a rate of the card.

---

## 4. The memory of training

**4.1 What occupies the card.** "Model weights; Model gradients; Optimizer states; Activations needed to compute the
gradients." Beside them: "CUDA kernels typically require 1-2 GB of GPU memory"; buffers, intermediate results and
memory that "can't be used due to fragmentation". (UP, Memory usage in transformers)
- The profile moves within a step: activations rise through the forward pass, gradients build up in the backward pass
  as activations are freed, the optimizer then needs all gradients. The first step differs: the caching allocator
  prepares its blocks, and optimizer states appear only after it. **Counterexample:** "training succeeds in the first
  step but then OOMs during the following training steps ... explained by the buildup of the optimizer state after the
  first step." (UP, Profiling the memory usage)

**4.2 Bytes per parameter.** Full FP32 with Adam: weights 4, gradients 4, Adam's two moments 4 + 4: 16 bytes. Mixed
precision (BF16 compute): weights 2, gradients 2, FP32 master weights 4, Adam 4 + 4: 16 bytes; 20 with FP32 gradient
accumulation. "1B: 16 GB / 20 GB; 7B: 112 GB / 140 GB" (without / with FP32 gradient accumulation). Parameter count of
a plain transformer: N = h v + L (12 h^2 + 13 h) + 2h; with gated MLPs about 16 h^2 per block. (UP, Memory for
weights/grads/optimizer states; A2)
- This part does not depend on batch or sequence length: it is fixed by the model and the optimizer.

**4.3 Activations: the part that grows with the batch.** In mixed precision, without recomputation:
m_act = L * seq * bs * h * (34 + 5 * n_heads * seq / h) bytes. It "scales linearly with the batch size and
quadratically with the sequence length". "For short sequences (or small batch sizes), memory usage for activations is
almost negligible, but from around 2-4k tokens they start to take up a significant amount of memory"; "for large
numbers of input tokens ... activations become by far the largest memory burden". (UP, Memory for activations)
- The quadratic term is the stored attention matrix; FlashAttention does not materialise it (10.2), so with it the
  growth is close to linear in tokens. (UP, FlashAttention; derived from the formula)

**4.4 Activation recomputation (gradient checkpointing).** Discard activations in the forward pass and recompute them
in the backward pass. Full (one checkpoint per layer): "saves the most memory but is the most expensive ... increases
the compute cost and time by up to 30-40%". Selective (drop the large, cheap-to-recompute attention activations, keep
the feed-forward ones): for GPT-3 "a 70% activation memory reduction at a 2.7% compute cost". (UP, Activation
recomputation)
- Can: trade compute for memory, and on memory-bound hardware the result is "often faster computation" as well.
- How to count it: hardware FLOPs include recomputation (hardware FLOPs utilisation, HFU); model FLOPs do not (model
  FLOPs utilisation, MFU). What matters "is the total time needed to train a model on a given dataset", so MFU is the
  fair measure across set-ups. (UP, note in Activation recomputation)

**4.5 Gradient accumulation.** Split a batch into micro-batches, run forward and backward on each, average the
gradients, step once: gbs = mbs x grad_acc (x dp with data parallel). Memory stays that of one micro-batch.
(UP, Gradient accumulation)
- Cannot: speed anything up: "gradient accumulation requires multiple consecutive forward/backward passes per
  optimization step ... No free lunch!", and its gradient buffers persist through the step. It reaches a target batch
  for the optimiser; it does not change how full the card is during each micro-batch, which is set by the micro-batch
  itself (1.2, 1.7).

**4.6 Sharding the model's state across cards: ZeRO and FSDP.** Plain data parallel keeps a full copy of everything
on every card: 2Psi + 2Psi + k Psi bytes (k = 12 for Adam with FP32 master weights). ZeRO-1 shards the optimizer
states: 2Psi + 2Psi + k Psi / N_d. ZeRO-2 adds the gradients: 2Psi + (2Psi + k Psi) / N_d, "usually the better option"
since its communication equals plain data parallel's (a reduce-scatter and an all-gather). ZeRO-3 (PyTorch's FSDP)
shards the weights too: (2Psi + 2Psi + k Psi) / N_d, at 3Psi of communication against 2Psi, with 2 x num_layers - 1
extra all-gathers per step, hidden by prefetching the next layer's weights. (UP, ZeRO)
- Cannot: shard activations: each card's activations come from a different micro-batch, so "they are not duplicated
  and thus can't be sharded". Cannot help a model whose state already fits one card, other than by freeing memory for
  a larger micro-batch. Data parallel "only works if a layer of the model fits in a single GPU". (UP, ZeRO-3)
- Offload of tensors to the processor's memory is named ("moving some tensors to the CPU") but not treated in the
  sources read.

---

## 5. Batch size

**5.1 What the batch decides.** "The batch size (bs) is one of the important hyperparameters for model training; it
affects both model convergence and throughput." Small batches keep gradients noisy late in training; "a large batch
size, while giving very accurate gradient estimations, will tend to make less use of each training token, rendering
convergence slower and potentially wasting compute". A larger batch needs fewer optimizer steps for the same data.
"The sensitivity of final model performance to the exact batch size value is usually rather low around the optimal
batch size." Counted in tokens: bst = bs x seq. (UP, First steps)

**5.2 A recipe for one data-parallel set-up.** Fix the global batch (from convergence); fix the sequence length; find
the largest micro-batch one card holds "by increasing the local batch size until we run out of memory"; divide by the
number of cards for the accumulation steps. "If the gradient accumulation ratio is lower than 1 - i.e., we have too
many GPUs ... we can either choose not to use all our GPUs, explore a larger gbs, or test if a lower mbs will speed up
training." (UP, Our journey up to now)
- **Counterexample (the limit for small models):** in the playbook's benchmark at a fixed global batch, "as we increase
  the number of nodes ... we observe a decrease in efficiency. This effect is particularly pronounced for smaller
  models, which have a lower compute to model size ratio. While we might typically compensate for small model size by
  increasing the batch size, we're constrained by our global batch size limit." And a model that fits "near the GPU
  memory limits" runs inefficiently. (UP, Benchmarking thousands of configurations)

**5.3 The batch size sets the speed of training, not its final quality.** "The batch size governs the training speed and
shouldn't be used to directly tune the validation set performance. Often, the ideal batch size will be the largest batch
size supported by the available hardware." "As long as all hyperparameters are well-tuned (especially the learning rate
and regularization hyperparameters) and the number of training steps is sufficient, the same final performance should be
attainable using any batch size." (GT, Choosing the batch size)
- Cannot: be changed alone. "The optimal values of most hyperparameters are sensitive to the batch size. Therefore,
  changing the batch size typically requires starting the tuning process all over again"; the most sensitive are "the
  optimizer hyperparameters (e.g. learning rate, momentum) and the regularization hyperparameters". (GT, Changing the
  batch size requires re-tuning) **Counterexample:** a batch raised to fill a card while the learning rate tuned at the
  old batch is kept is a new, untuned configuration; its result is not a result about the batch. (Follows from the quote.)

**5.4 The test that says whether a card is full: time per step against batch.** "training throughput = (# examples
processed per second)"; "time per step = (batch size) / (training throughput)". "When the accelerators aren't yet
saturated, if the batch size doubles, the training throughput should also double (or at least nearly double).
Equivalently, the time per step should be constant (or at least nearly constant) as the batch size increases." "If this
is not the case then the training pipeline has a bottleneck such as I/O or synchronization between compute nodes." The
feasible batches are found by running "at different batch sizes (e.g. increasing powers of 2) for a small number of steps
until one of the jobs exceeds the available memory", since "it can be difficult to calculate which batch sizes will fit in
memory without running". (GT, Determining the feasible batch sizes)
- Can: show where the card fills: the batch past which time per step starts to grow in proportion to the batch.
- Cannot: buy speed past that point. "If the training throughput increases only up to some maximum batch size, then we
  should only consider batch sizes up to that maximum batch size, even if a larger batch size is supported by the
  hardware." Gradient accumulation "simulates a larger batch size than the hardware can support and therefore does not
  provide any throughput benefits". (GT, same section)

**5.5 Batch size and the number of steps: the critical batch.** "Training time = (time per step) x (total number of
steps)". "Doubling the batch size might halve the total number of steps required. This is called perfect scaling"; it
"holds for all batch sizes up to a critical batch size, beyond which one achieves diminishing returns"; "Eventually,
increasing the batch size no longer reduces the number of training steps (but never increases it)." The critical batch
"depends on the dataset, model, and optimizer, and it is an open problem how to calculate it other than finding it
experimentally". "Comparing batch sizes with an epoch budget only probes the perfect scaling regime". Resource use is
use per step times steps; a larger batch "might decrease", "might not change" or "might increase" it. (GT, Choosing the
batch size to minimize training time; to minimize resource consumption)
- Cannot: shorten training past the critical batch: there a doubling doubles the work of each step and cuts no steps.
  **Counterexample:** on a fixed number of examples (an epoch budget), a batch past the critical size takes fewer
  optimizer steps over the same data and so learns less from it; UP says the same of tokens (5.1). (Follows from the
  quotes.)

**5.6 Compute-bound or not: how long to train.** "When training is compute-bound, training is limited by how long we are
willing to wait and not by how much training data we have"; then "speeding up training is equivalent to improving
training". When it is not, "at some point, training longer doesn't help much (or even causes problematic overfitting)".
"Never tune the max_train_steps number in a study. Pick a value and use it for all trials"; with retrospective checkpoint
selection, "if the best step is always during the first 10% of training, then the maximum number of steps is way too
high", and "if the best step is consistently in the last 25% of training we might benefit from training longer". For
compute-bound work, "two rounds of tuning: Round 1: Shorter runs to find good model and optimizer hyperparameters.
Round 2: Very few long runs on good hyperparameter points". What transfers from short runs to long ones: warmup and
initialisation "very likely", architecture "likely", optimizer hyperparameters "might", the learning-rate schedule
"unlikely". (GT, Determining the number of steps for each training run)
- Cannot: promise that short runs predict long ones: "there is always a risk that our conclusions at this time limit will
  not apply to experiments at 20% of the production length, let alone 100%". (GT, compute-bound)

**5.7 Evaluation on the training card.** "The simplest configuration is to perform both training and periodic
evaluations within the same compute instance, periodically alternating between training and evaluation"; the evaluation
batch "should be at least as large as the batch size used for training because model activations don't need to be
maintained during evaluation". "Periodic evaluations should be done at regular step intervals, not time intervals."
(GT, Setting up periodic evaluations) "torch.no_grad() ... accelerates execution and reduces the amount of required
memory." (PT, Disable gradient calculation)
- Cannot: overlap with training when it alternates on the same card; its metrics, read back to the processor, are a
  synchronisation (6.1).

---

## 6. Keeping the card fed

**6.1 The processor runs ahead of the card; a synchronisation stops it.** "By default, GPU operations are asynchronous.
When you call a function that uses the GPU, the operations are enqueued to the particular device, but not necessarily
executed until later." (PC, Asynchronous execution) The aim is to "let the CPU run ahead of the accelerator as much as
possible to make sure that the accelerator work queue contains many operations." (PT, Avoid unnecessary CPU-GPU
synchronization)
- Cannot: run ahead past an operation that needs a result on the processor. The guide's list: "print(cuda_tensor)",
  "cuda_tensor.item()", "memory copies: tensor.cuda(), cuda_tensor.cpu() and equivalent tensor.to(device) calls",
  "cuda_tensor.nonzero()", "python control flow which depends on results of operations performed on CUDA tensors". (PT)
  **Counterexample:** a loss read with .item() at every step: the processor waits for the step to end, the queue empties,
  and the card waits while the next step's first kernels are dispatched. (Follows from the two quotes.)
- Timing: "time measurements without synchronizations are not accurate"; use torch.cuda.synchronize() or
  torch.cuda.Event. (PC)

**6.2 Launch cost, fusion and CUDA Graphs.** "PyTorch eager-mode initiates a separate kernel for each operation, which
involves loading data from memory, executing the operation (often not the most time-consuming step), and writing the
results back to memory"; fusing them into one kernel "helps reduce memory access and kernel launch times", and
torch.compile (TorchInductor) fuses automatically. (PT, Fuse operations) "At the time of using a GPU, work first must be
launched from the CPU and in some cases the context switch between CPU and GPU can lead to bad resource utilization."
(PT, Use CUDA Graphs) A CUDA graph records a stream's kernels once; "a graph replay skips all layers of argument setup
and kernel dispatch, including Python, C++, and CUDA driver overheads"; "a replay submits the entire graph's work to the
GPU with a single call"; "eliding CPU overhead is the main benefit". Try it when the network is "graph-safe (usually this
means static shapes and static control flow ...)" and "you suspect its runtime is at least somewhat CPU-limited". (PC,
CUDA Graphs)
- Cannot: capture what changes from step to step: "Dynamic shapes are prohibited"; "Ops that synchronize the CPU with the
  GPU (e.g., .item() calls) are prohibited"; dynamic control flow is prohibited unless written with torch.cond; "Every
  replay reads from and writes to the same (virtual) memory addresses"; "CPU work is not captured". Its use "can incur in
  increased device memory consumption and some models might not compile". (PC, Constraints; PT) **Counterexample:**
  batches whose sequence length varies change the shapes at each step and cannot replay one graph; they need padding to
  a few fixed lengths first. (Follows from the constraint.)
- The sources read give no figure for the cost of one launch; whether a job is limited by launches is read from a trace
  (7.6).

**6.3 Loader processes: the input pipeline beside the card.** The loader's default "num_workers=0" means "data loading is
synchronous and done in the main process. As a result the main training process has to wait for the data to be
available"; "num_workers > 0 enables asynchronous data loading and overlap between the training and data loading"; it
"should be tuned depending on the workload, CPU, GPU, and location of training data". (PT) Each worker loads
prefetch_factor batches ahead (default 2: "2 * num_workers batches prefetched across all workers"); workers are created
"each time an iterator of a DataLoader is created" unless persistent_workers keeps them. (PL) Common causes of an
input-bound pipeline: data "not colocated with the training process", "Expensive online data preprocessing (consider
doing this once offline and saving)", "Unintentional synchronization barriers that interfere with data pipeline
prefetching". (GT, Optimizing the input pipeline)
- Cannot: be free in processor memory or cores. "After several iterations, the loader worker processes will consume the
  same amount of CPU memory as the parent process for all Python objects in the parent process which are accessed from
  the worker processes ... (overall memory usage is number of workers * size of parent process)"; the remedy is
  "non-refcounted representations such as Pandas, Numpy or PyArrow objects". Workers hand over batches through resources
  "used for sharing data among processes (e.g., shared memory, file descriptors)"; when these are limited, or "when the
  entire dataset is small and can be loaded entirely in memory", single-process loading "may be preferred". Returning
  CUDA tensors from workers is "generally not recommended". (PL, Multi-process data loading) **Counterexample:** several
  jobs on one machine, each with several workers, share the same cores and the same shared-memory area (RunPod's default
  /dev/shm is 64 MB, 2.6); a loader that kept up alone then starves its card. (Follows from the quotes and 2.6.)

**6.4 Pinned memory, and copies that overlap compute.** "Host to GPU copies are much faster when they originate from
pinned (page-locked) memory"; once pinned, "you can use asynchronous GPU copies. Just pass an additional non_blocking=True
argument ... This can be used to overlap data transfers with computation." The loader does it with pin_memory=True. (PC,
Use pinned memory buffers; PL, Memory Pinning) Copies are done by copy engines, scheduled apart from the compute engine:
"Each engine can be scheduled independently". (MIG, Concepts)
- Cannot: be used without limit: "If you overuse pinned memory, it can cause serious problems when running low on RAM,
  and you should be aware that pinning is often an expensive operation." A custom batch type comes back unpinned unless it
  defines a pin_memory() method. (PC; PL)

**6.5 The caching allocator: what a memory figure shows, and fragmentation.** "PyTorch uses a caching memory allocator
... the unused memory managed by the allocator will still show as if used in nvidia-smi"; memory_allocated() counts
tensors, memory_reserved() the whole cache; empty_cache() releases cached blocks "so that those can be used by other GPU
applications". (PC, Memory management) Variable input lengths: "If a batch with a short sequence length is followed by an
another batch with longer sequence length, then PyTorch is forced to release intermediate buffers from previous
iteration and to re-allocate new buffers. This process is time consuming and causes fragmentation in the caching
allocator which may result in out-of-memory errors"; the remedy is one forward and backward pass at the maximum length
before training, which reserves buffers of the largest size. (PT, Preallocate memory) The setting expandable_segments
grows one segment instead of leaving "slivers" when sizes change; per_process_memory_fraction caps one process:
"Attempting to allocate more memory will raise an out of memory error". (PC, PYTORCH_ALLOC_CONF)
- Cannot: share its cache. Memory held in one process's cache is not available to another process on the same card until
  it is released. **Counterexample:** two jobs on one card, each with an uncapped cache, can push each other out of memory
  even when their tensors together fit, because each cache keeps its own peak; each process needs a cap (this setting, or
  the MPS limit of 8.3). (Follows from the quotes.)

**6.6 Steps of equal work.** For sequence data, "forming batches with approximately constant number of tokens (and
variable number of sequences in a batch)", or "bucketing samples with similar sequence length or even by sorting dataset
by sequence length", keeps the work of each step even. (PT, Load-balance workload) It also keeps the shapes few, which
the allocator (6.5) and CUDA Graphs (6.2) need. Packing several short examples into one sequence is not treated in the
sources read.

---

## 7. Profiling: what a utilisation figure means

**7.1 "Engine active": busy at all, not busy everywhere.** DCGM's Graphics Engine Activity is "The fraction of time any
portion of the graphics or compute engines were active". (DCGM, Profiling Metrics) Its unit is time with any work at all
on the card. **Counterexample:** the one-thread kernel of 1.3, which leaves "nearly all of its math pipelines and
execution resources idle", keeps "any portion" of the engine active for the whole interval. The utilisation column of
nvidia-smi is not defined in the sources read; if it counts time with a kernel running, it is a figure of this kind and
cannot show idle SMs.

**7.2 SM activity: how many SMs had work, and for how long.** "The fraction of time at least one warp was active on a
multiprocessor, averaged over all multiprocessors." "'active' does not necessarily mean a warp is actively computing. For
instance, warps waiting on memory requests are considered active." "If a GPU has N SMs then a kernel using N blocks that
runs over the entire time interval will correspond to an activity of 1 (100%). A kernel using N/5 blocks that runs over
the entire time interval will correspond to an activity of 0.2 (20%). A kernel using N blocks that runs over one fifth of
the time interval, with the SMs otherwise idle, will also have an activity of 0.2". "A value of 0.8 or greater is
necessary, but not sufficient, for effective use of the GPU. A value less than 0.5 likely indicates ineffective GPU
usage." (DCGM)
- Can: show both kinds of idleness this file names: too few blocks (1.2, 1.7) and gaps in time (6.1 to 6.3).
- Cannot: tell the two apart alone (both give 0.2 in the quoted example), nor computing from waiting on memory.

**7.3 SM occupancy.** "The fraction of resident warps on a multiprocessor, relative to the maximum number of concurrent
warps supported". "Higher occupancy does not necessarily indicate better GPU usage. For GPU memory bandwidth limited
workloads ..., higher occupancy is indicative of more effective GPU usage. However if the workload is compute limited
..., then higher occupancy does not necessarily correlate with more effective GPU usage." (DCGM)

**7.4 Tensor activity: the share of the tensor pipes in use.** "The fraction of cycles the tensor (HMMA / IMMA) pipe was
active"; "An activity of 1 (100%) is equivalent to issuing a tensor instruction every other cycle for the entire time
interval. An activity of 0.2 (20%) could indicate 20% of the SMs are at 100% utilization over the entire time period,
100% of the SMs are at 20% utilization over the entire time period, 100% of the SMs are at 100% utilization for 20% of
the time period, or any combination in between (see DCGM_FI_PROF_SM_ACTIVE to help disambiguate these possibilities)."
(DCGM) Of the counters it is the nearest to "how much of the printed peak is used" (1.1); it is read with SM activity.

**7.5 Memory activity and the links.** "The fraction of cycles where data was sent to or received from device memory";
"(in practice a peak of ~0.8 (80%) is the maximum achievable)". The PCIe and NVLink counters give bytes per second over
each link, PCIe "including both protocol headers and data payloads". (DCGM)
- Read with 1.3 (derived): memory activity near 0.8 with low tensor activity is a memory-limited step (element-wise and
  normalisation work, 1.4); high tensor activity is a math-limited one; low SM activity with low memory activity is a
  card that waits (latency, launches, the loader, a synchronisation, the link).

**7.6 The trace, and the one number across set-ups.** A torch.profiler trace shows "CPU threads launching kernels
asynchronously on the GPU", "Multiple CUDA streams handling compute and communication in parallel", kernel times and
allocations, and with them the faults: "Sequential compute and communication that could be overlapped", "Idle GPU time
waiting for data transfers", "CUDA Syncs and memory movement between CPU and GPU", "Kernel launch overhead on the GPU".
(UP, Profiling GPU compute and communication) The profiler and other debugging APIs stay off in regular runs. (PT,
Disable debugging APIs) The figure that compares set-ups is model FLOPs utilisation: model operations per second over
the card's peak (4.4), with the peak a measured rate (2.3).

**7.7 Limits of the counters.** "Profiling of the GPU counters requires administrator privileges"; nv-hostengine must be
"started with superuser privileges"; only certain groups of counters are read together, and "collection at higher
frequencies will result in zeroes returned"; DCGM collection "will conflict with usage of other developer tools from
NVIDIA such as Nsight Systems or Nsight Compute"; the default rate is once a second, the shortest period 100 ms;
"Profiling metrics are currently supported on datacenter products starting with the Volta architecture" (whether this
card counts is not stated). Under MIG a card-level figure is weighted by the SMs the instances hold: two instances each
98.6% active, holding 84 of 98 SMs, read "0.8571*0.986 or 84.5%" for the card; and "Profiling of shared GPU resources is
not supported". Under MPS, "All MPS client behavior will be attributed to the MPS server process by system monitoring
and accounting tools (for example, nvidia-smi, NVML API)". (DCGM; MIG, Application considerations; MPS, Limitations)
- So in a rented container the counters may be closed. What remains then is the framework's own reading: time per step
  against batch (5.4), a trace (7.6), memory_allocated against memory_reserved (6.5). (Derived.)

---

## 8. Several jobs on one card

**8.1 Without help, processes take turns on the whole card.** "Work launched to the compute engine from work queues
belonging to the same CUDA context can execute concurrently on the GPU. The GPU also has a time sliced scheduler to
schedule work from work queues belonging to different CUDA contexts. Work launched to the compute engine from work queues
belonging to different CUDA contexts cannot execute concurrently. This can cause underutilization of the GPU's compute
resources if work launched from a single CUDA context is not sufficient to use up all resource available to it." Without
MPS, "each MPI process is assigned a serially scheduled time-slice on the whole GPU". (MPS, Architecture)
- Can: share memory capacity, and fill gaps in time: while one process waits for its loader or its processor, another's
  kernels run.
- Cannot: fill SMs left idle inside a kernel. **Counterexample:** two processes whose kernels each give work to a fifth of
  the SMs: at any moment only one process's kernel runs, so SM activity stays near 0.2 however many such processes share
  the card. (Follows from the quote and 7.2.)

**8.2 Streams: concurrency inside one process.** "operations from different streams can execute concurrently in any
relative order, unless explicit synchronization functions ... are used"; with non-default streams "it is the user's
responsibility to ensure proper synchronization" (wait_stream, record_stream). (PC, CUDA streams) "CUDA streams can only
be used within a single process and don't offer much isolation - the address space is shared, the SMs are shared, the
GPU memory bandwidth, caches and capacity are shared. And lastly any errors affect all the streams and the whole
process." (MIG, CUDA Concurrency Mechanisms)
- Can: overlap copies with compute (6.4), communication with compute (9.1), and kernels of independent work issued from
  one process.
- Cannot: escape one process's dispatch. Python's "Global Interpreter Lock (GIL) prevents true fully parallelizing Python
  code across threads" (PL), the reason DDP runs "a process ... for each GPU" (PC, Best practices). **Counterexample:**
  two small models trained from one Python process on two streams share one dispatching interpreter; if each is limited
  by launches (6.2), together they are no faster than one after the other. (Follows from the quotes.)

**8.3 MPS: kernels of several processes at the same time.** "MPS is useful when each application process does not
generate enough work to saturate the GPU"; such applications are "identified by having a small number of
blocks-per-grid"; "MPS allows the leftover GPU capacity to be occupied with CUDA kernels running from other processes";
"the GPU will allow kernel launches from different processes to run concurrently and remove an unnecessary point of
serialization". (MPS, Identifying Candidate Applications) Clients keep "fully isolated GPU address spaces" and "submit
work directly to the GPU without passing through the MPS server". (MPS, Memory Protection; Architecture)
- Sharing compute: a client's share of threads is set by CUDA_MPS_ACTIVE_THREAD_PERCENTAGE when it starts; "Setting the
  limit does not reserve dedicated resources ... Kernels launched from different MPS client contexts may execute on the
  same SM". The guide's strategies: 100%/n per client (close to the minimum, "could restrict performance"); 100%/(0.5n)
  "to give the load balancer more freedom"; shares in proportion to the work (30% and 70%) to "minimize the
  interference"; or exact SM counts. Static SM partitions (Ampere and newer) give fixed SMs in chunks of "8 SMs on Hopper
  and newer GPUs", and with them active-thread percentages are ignored. (MPS, Dynamic Execution Resource Provisioning;
  Static SM Partitioning)
- Sharing memory: CUDA_MPS_PINNED_DEVICE_MEM_LIMIT caps a client's device memory (example "0=1G,1=512MB"); past it
  allocations "return out of memory error". MPS v3's soft and hard limits need cgroup v2, CUDA 13.4 or newer and setup on
  the host through nvidia-smi or NVML. (MPS, Limits; Appendix; MPS v3 Memory Partitioning)
- Cannot: isolate. "Memory bandwidth, caches and capacity are all shared between MPS clients" and "MPS currently does not
  offer error isolation between clients" (MIG, Concepts); "A fatal GPU fault generated by a Volta MPS client process will
  be contained within the subset of GPUs shared between all clients with the fatal fault-causing GPU" and is reported to
  all clients there; a client ended "via Ctrl-C / program exception such as segfault / signals" without synchronising "can
  leave the MPS server and other MPS clients in an undefined state". **Counterexample:** one job that faults can end every
  job on its card. Other limits: Linux only; "Only one user on a system may have an active MPS server"; clients run under
  the server's user id; 60 client contexts per device by default; monitoring tools show all clients as the server
  process. (MPS, Limitations; Application Considerations; Limits)
- Starting it: "When CUDA is first initialized in a program, the CUDA driver attempts to connect to the MPS control
  daemon. If the connection attempt fails, the program continues to run as it normally would without MPS." (MPS, Client
  Attach/Detach) A job that cannot reach the daemon falls back to time slicing (8.1) without an error. Whether the daemon
  can be started inside a rented container is not in RunPod's documentation (2.6).

**8.4 MIG: fixed hardware slices.** "each instance's processors have separate and isolated paths through the entire
memory system - the on-chip crossbar ports, L2 cache banks, memory controllers, and DRAM address busses are all assigned
uniquely to an individual instance", so a workload runs "with predictable throughput and latency, with the same L2 cache
allocation and DRAM bandwidth, even if other tasks are thrashing their own caches or saturating their DRAM interfaces".
"This feature is particularly beneficial for workloads that do not fully saturate the GPU's compute capacity". (MIG,
Introduction) On this card: 4 x 24 GB, 2 x 48 GB or 1 x 96 GB (2.5). Streams and MPS work inside an instance; MPS's
client limit "is lowered proportionally to the Compute Instance size". (MIG, Concepts; Application considerations)
- Cannot: lend idle capacity between slices: an instance's SMs and memory are its own, and the layout changes only "When
  Idle" (MIG, table 3). **Counterexample:** a job in a quarter slice that needs 30 GB fails while the other three quarters
  sit empty; a job that could use the whole card runs on a quarter of its SMs.
- Cannot: be switched on by a tenant. "Toggling MIG mode requires the CAP_SYS_ADMIN capability"; "All daemons holding
  handles on driver modules need to be stopped before MIG enablement"; on A100 and A30 it "requires a GPU reset". (MIG,
  Deployment considerations) It is the machine owner's setting.
- Across cards: "CUDA IPC across GPU instances is not supported"; P2P only "between MIG instances on the same GPU"; NCCL
  support is "experimental", "Each rank must use a distinct MIG instance", with a CUDA driver 13.0 or later. MPS v3 memory
  partitioning does not apply to MIG. (MIG, Application considerations; MPS v3 Memory Partitioning)

**8.5 The four ways side by side.** The guide's table (streams, MPS, MIG), with time slicing added from 8.1 (that column
derived):

| | streams | MPS | MIG | time slicing |
|---|---|---|---|---|
| partition | "Single Process" | "Logical" | "Physical" | none: the whole card in turn |
| most partitions | "Unlimited" | "48" (60 contexts by default, 8.3) | "7" (4 on this card) | not stated |
| kernels at the same time | yes | yes | yes, on separate SMs | no |
| SM isolation | "No" | "Yes (by percentage, not partitioning)" | "Yes" | not applicable |
| memory protection | "No" | "Yes" | "Yes" | yes: separate contexts |
| memory bandwidth QoS | "No" | "No" | "Yes" | no |
| error isolation | "No" | "No" | "Yes" | a context has "Fault isolation" |
| reconfigure | "Dynamic" | "Process Launch" | "When Idle" | at process launch |

(MIG, Concepts, table 3 and Terminology; MPS, Architecture)

**8.6 Which way for which case.** (Derived from 1.2, 1.7, 5.3, 5.4 and 8.1 to 8.4.) One job first fills the card with its
own work: a larger micro-batch until time per step starts to grow with the batch (5.4), within memory (4.1 to 4.3) and
within the batch its optimiser wants (5.1, 5.3). SMs left idle after that can be used only by work running at the same
time: streams in one process, or MPS between processes; time slicing cannot (8.1). MIG gives up the card's flexibility for
isolation: it suits jobs whose sizes match the slices and that must not slow or end each other. Under any sharing the sum
of the jobs' peaks must fit (4.1, 6.5), each job capped. **Counterexample:** two jobs that each keep tensor activity high
(math-limited) gain nothing by sharing: each runs at about half speed, and under MPS each also carries the other's faults.

---

## 9. Training across cards

**9.1 Data parallel: one copy per card, gradients averaged.** Each card runs forward and backward on its own
micro-batch; gradients are averaged with an all-reduce before the optimizer step. A naive version waits for the whole
backward pass, then communicates: "such sequential steps of computation followed by communication are A BIG NO-NO".
Three devices: overlap (start a layer's all-reduce as soon as its gradients are ready, while earlier layers are still
in backward); buckets (one all-reduce per group of gradients: "GPU operations are usually more efficient when
performed on large tensors"); and no synchronisation on the accumulation steps but the last ("model.no_sync()").
Communication needs contiguous buffers, which add to peak memory. gbs = mbs x grad_acc x dp; "people tend to maximize
the data-parallel size (dp) over gradient accumulation (grad_acc) as much as possible since data parallelism is
inherently parallel". (UP, Data Parallelism)
- Cannot: scale without limit: past some size "the communication operations will start to be bound by ring latency"
  and throughput drops while memory per card stays the same. (UP, Our journey up to now)
- Cannot: overlap for free: "communication kernels will usually make use of the same GPU streaming multiprocessors ...
  that are used for computation. This leads to decreased throughput when communication is overlapped with
  computation." (UP, end of Lessons learned on benchmarking)

**9.2 The collectives and what each moves.** All-reduce (every card ends with the sum), reduce-scatter (every card ends
with the sum of one slice), all-gather (every card ends with every slice), broadcast, barrier. Ring all-reduce is a
reduce-scatter followed by an all-gather; with N cards and K values, "each GPU sends K/N values per transfer", N - 1
times in each half: "the total amount of data transferred to and from each GPU is 2 x (N-1) x K/N", about 2K for large
N; reduce-scatter or all-gather alone move half that, (N - 1) K / N. A barrier holds every rank until the slowest
arrives (three ranks sleeping 0, 1 and 2 seconds all leave at 2.0 s). For GPU-to-GPU collectives: "GPU training: use
NCCL". (UP, A0: Ring AllReduce, Barrier, NCCL)
- For three cards (N = 3) and gradients of G bytes, each card sends and receives 2 x 2/3 x G = 4G/3 per all-reduce.
  (Computed from the formula.)

**9.3 When communication hides behind computation.** For data parallel, per bucket t_comm = bucket_size x 2(DP-1) /
(DP x peak_bw) (bus-bandwidth formulas of NCCL; default bucket 25 MB); backward time t_compute = 4 x num_tokens x
num_params / peak_flops; overlap needs t_comm / t_compute <= 1. For ZeRO-3 per layer: t_comm / t_compute =
(1 / (2 x seq_len x mbs)) x ((DP-1)/DP) x (peak_flops / peak_bw) <= 1. (UP, A3)
- The playbook's data-parallel ratio is printed as (num_params / (2 x num_tokens)) x ((DP-1)/DP) x (peak_flops /
  peak_bw); dividing its own two times gives (b / (2 x num_tokens)) x ((DP-1)/DP) x (peak_flops / peak_bw), with b the
  bytes per gradient element, the same shape as its ZeRO-3 line. (Computed here; the printed num_params cancels.)
- Can: be hidden when enough tokens are computed per step on each card: the ratio falls as 1 / num_tokens.
- Cannot: be hidden when the tokens per card per step are few and the link is slow beside the card's math (a large
  peak_flops / peak_bw). Rough cost of a forward pass: 2 x tokens x params operations; backward twice that; with
  attention, 6 x seq_len x num_params + 12 x num_layers x h x seq_len^2 per sequence for forward and backward. (UP, A2)

**9.4 Tensor, context, pipeline and expert parallel.** These split one model across cards when it, or one layer, or
one sequence, does not fit a card. Their chapters were not read for this file (the header's reading list says why).
The playbook's decision step for small models: "For models under 10B parameters, you can use a single parallelism
technique, e.g. tensor parallelism or ZeRO-3/DP with full recompute across 8 GPUs". (UP, Step 1)

**9.5 DDP: buckets of gradients, all-reduced while backward runs.** At construction DDP "broadcasts state_dict() from the
process with rank 0 to all other processes"; its Reducer "organizes parameter gradients into buckets, and reduces one
bucket at a time" (size set by bucket_cap_mb), in "(roughly) the reverse order of Model.parameters()", the order in which
gradients become ready in backward. A hook per parameter marks its gradient ready; "When gradients in one bucket are all
ready, the Reducer kicks off an asynchronous allreduce on that bucket"; "When all buckets are ready, the Reducer will
block waiting for all allreduce operations to finish." "DDP requires Reducer instances on all processes to invoke
allreduce in exactly the same order ... Mismatched allreduce order across processes can lead to wrong results or DDP
backward hang." (PD, Internal Design) With gradient accumulation, no_sync() skips the all-reduce on all micro-batches but
the last. (PT) One process per card avoids "the performance overhead caused by GIL of Python interpreter". (PC, Best
practices)
- Cannot: overlap under a whole-graph compile without help: "AotAutograd prevents this overlap when used with TorchDynamo
  for compiling a whole forward and whole backward graph, because allreduce ops are launched by autograd hooks after the
  whole optimized backwards computation finishes"; DDPOptimizer breaks the graph at bucket boundaries, and DDP must wrap
  the model before it is compiled. (PD, TorchDynamo DDPOptimizer)
- Cannot: hide uneven work: "If one device receives a batch of data with sequence length longer than sequence lengths for
  the remaining devices, then all devices wait for the worker which finishes last". (PT, Load-balance workload; 6.6; the
  barrier of 9.2)

**9.6 NCCL between cards over PCIe, in a virtual machine or a container.** "NCCL heavily relies on GPU Direct for
inter-GPU communication", direct "point-to-point PCI messages"; it uses peer-to-peer transport "typically over NVLink, or
over PCIe when the topology and driver allow it". "Direct point-to-point PCI messages can fail or perform poorly for a
variety of reasons, like missing components, a bad configuration of a virtual machine or a container, or some BIOS
settings." IO virtualisation "can interfere with GPU Direct by redirecting all PCI point-to-point traffic to the CPU root
complex, causing a significant performance reduction or even a hang"; "Virtual machines require ACS to function, hence
disabling ACS is not an option". "When running inside a virtual machine or container, make sure /sys is properly mounted.
Having /sys expose a virtual PCI topology can result in sub-optimal performance." Checks: `nvidia-smi topo -p2p p` for the
peer-to-peer matrix; nvbandwidth for the bandwidth between cards; NCCL_P2P_DISABLE to compare a run without peer-to-peer.
(NCCL, GPU troubleshooting)
- Cannot: be given a bandwidth in advance: the sources state none for PCIe between these cards (2.3). The all-reduce rate
  is a measurement on the machine rented, and it enters 9.3 as peak_bw.

---

## 10. Choosing a configuration, and making the card's own work faster

**10.1 The playbook's three steps.** Step 1, fit one training step in memory (for little hardware: "full activation
recomputation" and "gradient accumulation"). Step 2, reach the target global batch (scale data parallel or
accumulation). Step 3, raise throughput while memory and communication are not the limit: "Experiment with micro-batch
sizes (mbs) to aim for an optimal balance between max global batch size, model size, compute, and communication".
"You'll always have to run a few experiments to find the definitive optimal setup for your compute cluster given its
various physical properties." (UP, Finding the Best Training Configuration)
- Performance "heavily depends on implementation quality": the playbook's own ranking of two parallel forms reversed
  after one was optimised. (UP, Benchmarking)

**10.2 Kernels, fusion, FlashAttention.** Ladder of tools: plain PyTorch ("easy but slow"), torch.compile ("easy,
fast, but not flexible"), Triton, CUDA. A fused kernel keeps a chain of point-wise operations on the SM instead of
writing each result to global memory and launching the next: "the best way is to make our GPU as autonomous as
possible". FlashAttention computes attention in tiles held in on-chip memory and never stores the full score matrix,
which removes the largest activation at long context and much of the memory traffic; it "has quickly become the default
way to perform attention", with restrictions on which attention patterns it speeds up. Warps of 32 threads execute in
lockstep; a branch taken differently inside a warp serialises it (control divergence); global memory is read in bursts,
so threads of a warp should read consecutive addresses (coalescing; one kernel in the text ran about ten times faster
after that change). (UP, Diving into the GPUs)
- Cannot: help work that is limited by something outside the card's kernels: the input pipeline, synchronisation with
  the processor, the link (sections 6 and 9).


