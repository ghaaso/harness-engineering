# Comparison plan: three rented RTX PRO 6000 cards for eight hours (2026-12-02)

Standing: a plan in the hypothesis form, for the owner to see before anything is rented, installed or run. Written
2026-12-02 under his approval of 1 Dec and his cap of 12 M tokens (journal r58-0062). Revised the same day: he rejected
its card use (one main job per card, the 0.6 B reader alone on a 96 GB card); M2, M3, M4, M5 and M6 are changed, from
`docs/program/learning/MECHANISMS-GPU-TRAINING.md` (entries cited as G x.y). His words are in
`research-tree/build/DATA-CONTRACT-STATE.md` and `research-tree/build/briefs/GPU-TRAINING-LEARN-DESIGN.md`; they
outrank this file. Nothing was installed, rented or run for it. Every time and size below is arithmetic on rates
measured on the 12 GB card, or an estimate, and says which.

Not reached by a graph of thoughts: one designer read the record, the learning files and RunPod's pages, and weighed
each decision once against them; no thoughts were scored or combined as records.

Names used here: M1 to M8 are this plan's decisions. The model hypothesis of 26 Nov is cited as "the model
hypothesis" with its own block names (its M10, its M11); the 1 Dec pipeline design as "the pipeline design" (its P11).

## The answer in short

- **Every card is filled by its main job first:** each trains with a micro-batch large enough to give all 188 of the
  card's processor blocks work (about 24,000 to 32,000 tokens a step at the least, against about 6,000 to 8,000 in the
  old plan), in 16-bit arithmetic, chosen in the first 20 minutes by timing steps at growing batches. The batch the
  optimiser sees stays the one tuned on the PC; only the number of passes to reach it falls.
- **Small jobs share the cards at the same moment:** the graph models (the hybrid, model B, the hybrid's arms) cannot
  fill a card; they run beside the three main jobs through NVIDIA's Multi-Process Service, each capped in threads and
  memory, so they use the time and memory the main job leaves. If that service cannot start in the pod, they take turns
  with the main job instead.
- **Card 1, the pipeline whole:** the meaning retriever (CodeRankEmbed, 137 M) tuned 0:20-3:40, the evaluation
  repositories' spans encoded again 3:40-4:20, its 150 M reader 4:20-7:30; two arms beside it.
- **Card 2, the graph family:** its 150 M reader on the linear first stage's top 16, 0:20-7:30; beside it the hybrid and
  model B, then two or three arms.
- **Card 3, the reader's big form:** Qwen3-Reranker-0.6B, fully fine-tuned 0:20-7:30 on card 1's shortlists and
  examples; beside it the big hybrid and two arms.
- **Nothing spans cards in the first eight hours:** spanning would not add throughput to independent jobs and would tie
  three cards to one fault. The link between the cards is measured for the extra block.
- **A card whose main job ends early** (its passes done, or its validation flat) takes the next item of the queue in M8.
- **The floor** (counting with the one-over-size weight, word search and the other plain baselines) needs no card: it
  is scored on the PC before renting.
- **Before renting:** everything that needs no card is done on the PC, including each job's batch and learning rate.
- **More hours:** a job earns two more hours only if the lower end of the interval of its gain over its last two hours
  is above zero (M8). If no job is still rising, the pod stops at hour eight.

## Shortfalls and limits, said first

- **Nothing here is measured on the rented card.** Its speed on filled batches is estimated at 4 to 8 times the 12 GB
  card on matrix work (the 16-bit rate with 32-bit sums may be full or half on this card; the sources do not say, G 2.3)
  and about 2.7 times on memory-bound work (G 2.4). The plan uses 4 times; the first 20 minutes measure it and every
  count is recomputed (M6).
- **Not known: whether the sharing service (MPS) starts inside a RunPod pod.** RunPod's documentation says nothing on
  it (G 2.6). Without it the small jobs take turns with the main jobs, which fills no idle processor blocks (G 8.1).
- **Sharing couples faults on a card:** under MPS a fatal fault in a small job can end the main job beside it (G 8.3);
  checkpoints every 30 minutes bound the loss to half an hour.
- **The hardware counters may be closed in a container** (they need administrator rights, G 7.7); then utilisation is
  read from step times and a trace.
- **Not confirmed: whether the RAM and processors RunPod lists per RTX Pro 6000 (188 GB, 16 vCPUs) are per card.**
  The plan is fitted to the smaller reading and uses more if the pod has it; the figures are read at the first
  connection.
- **The data's size is not known.** It comes from Player 1's pilot of about 30 repositories. Planning figures are the
  pipeline design's (150,000 retriever examples, 3.4 M spans); it decides how many passes each job gets and how early a
  card reaches the queue.
- **Each reader learns the untuned first stage's mistakes** (the shortlists are frozen before the window) and is read
  on the tuned one's. Measured, not assumed (M3).
- **Test scores are not produced in the window.** The test repositories are scored once, on the PC, with the weights
  brought back; the test must never steer a choice.
- **The agent-level measures** (whole-task tokens, time, right fixes; the pipeline design's P12) need agent runs, not
  cards. They come after.
- **The money figure is not this plan's to set.** At the listed price the eight hours are 24 card-hours; any extra
  block is put to him with the rule's reading before it is bought.

## The machine (RunPod's pages and NVIDIA's, read 2 Dec 2026)

Pricing page, Pods, Secure Cloud: RTX Pro 6000, 96 GB card memory, 188 GB RAM, 16 vCPUs, billed per second, no spot
pods. Container disk is lost on stop; a volume disk survives a stop, not a delete; a network volume survives both. The
card (G 2.1 to G 2.3): 188 processor blocks (SMs, computed from 24,064 cores), 96 GB GDDR7 with ECC at 1,792 GB/s
(Workstation) or 1,597 GB/s (Server), PCIe 5.0 x16 and no NVLink, so cards in one machine talk over PCIe; dense BF16
about 480 to 504 TFLOPS, or half that, computed; MIG up to 4 slices of 24 GB, but only the machine's owner can switch it
on (G 8.4). RunPod's default shared memory in a pod is 64 MB (G 2.6).

## The graph of decisions

M1 (which forms train) sets the jobs. M2 (how each card is filled, shared and spanned) and M3 (hour by hour) place
them. M4 (processors and memory) feeds them. M5 (before renting) makes M3 possible without paid waiting. M6 (the first
20 minutes) turns M2's and M3's estimates into measured batches and counts. M7 (what is measured) feeds M8 (more hours
and the queue). The model hypothesis's M10 and M11 and the pipeline design's P10 to P12 stand unless a block says
"changed".

### M1. Which form of each design trains in the first block

**Depends on.** The owner's rulings: nothing is dropped by argument, both designs are unproven, big form first, the
12 GB card is not a limit; the pipeline design (P10, P11, the speed measurement); the hybrid design of 30 Nov; the
model hypothesis's M9 and M12.

**Alternatives.** (a) Each family in the form its record last chose: the pipeline with the 150 M reader; the graph
family set aside for model A. (b) Each family in its strongest recorded form, with the reader's big form trained beside
its small one. (c) The biggest model in every role: a 0.6 B retriever, an 8 B reader, a deeper and wider hybrid. (d)
One reader trained once and shared by both families.

**Ruled out.** (a): it carries a set-aside made by argument and on one processor test of old data, and a reader chosen
by speed on the 12 GB card; the owner reopened both. (c): an 8 B reader trained with adapters reads about a thirteenth
of the 0.6 B's tokens a second (the pipeline design's ratio), so one card's slot holds about 2,500 questions, too few
for its size to show anything; the 0.6 B retriever is the pipeline design's conditional (only if the tuned small one
leaves the shortlist short), and that condition is measured in this block. (d): the record keeps a separate fit per
stage (the model hypothesis's M8 and M10), and one shared reader would make the two families' second stages the same
thing.

**Choice.** (b). The pipeline: CodeRankEmbed 137 M tuned; the six channels; the LightGBM merge; two readers fully
fine-tuned on the same frozen shortlists and the same example order, gte-reranker-modernbert-base (150 M) and
Qwen3-Reranker-0.6B (0.6 B), both with pass 2's anchor facts; calibration and the cost cut. The graph family: the
linear first stage on the exact columns; the question-rooted hybrid at 3 layers and width 256 (score = counting plus a
learned correction); model B as the hybrid without attention between candidates; a 150 M reader on the top 16; the
hybrid at 6 layers and width 512 as its big-form arm. The floor: the eight plain baselines of the model hypothesis's
M11, untrained.

**Why.** A larger class fits its training data better and says nothing about unseen data (N 1.1), so the reader's
size is a measurement, made where the owner reopened it, not a choice. Deeper and wider graph networks transfer worse
(N 8.4): the hybrid's reference stays at the recorded size and its big arm tests that argument directly instead of
taking it on trust. Both families get the same 150 M reader, so the family comparison is not a reader-size comparison;
card 3 answers the size question once, for both.

**Rests on.** N 1.1; N 8.4; record: docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md; record:
docs/program/hypotheses/GRAPH-TRANSFORMER-HYBRID-2026-11-30.md; record:
docs/program/hypotheses/MODEL-HYPOTHESIS-2026-11-26.md; record:
docs/program/hypotheses/one-model/WHERE-IT-STANDS-2026-12-01.md; record:
docs/program/hypotheses/one-model/facts/teacher-cards.md.

**Refuted if.** The 0.6 B reader trails the 150 M at equal examples on validation beyond the interval (big-first gave
nothing here; the 150 M is the reader for both); or the hybrid's big arm leads its reference beyond the interval (the
transfer argument does not bind at this size; the big form becomes the reference for any extra hours).

### M2. How each card is filled, shared and spanned (changed 2 Dec)

**Depends on.** M1; one pod of three cards billed per second; the owner's words of 2 Dec on the card use.

**Alternatives.** (a) One main job per card at the 12 GB card's batch (this plan before 2 Dec). (b) Each card's main
job filled by a larger micro-batch, alone on its card. (c) (b), and beside each main job, at the same moment, the jobs
that cannot fill a card, through MPS, each capped. (d) MIG: each card cut into fixed slices (4 of 24 GB or 2 of 48 GB),
one job per slice. (e) Several jobs per card as plain processes taking turns (time slicing). (f) One job at a time over
all three cards, data parallel over PCIe (the pipeline design's P11 as written). (g) Two big jobs sharing one card.

**Ruled out.** (a): at 8 questions a step (about 5,600 to 8,200 tokens) a projection gives about one wave of tiles to
188 processor blocks, and a model's training state is 3 to 12 GB of 96 (G 1.2, G 1.7, G 4.2): most of each card idles;
this is what the owner rejected. (b) alone: the graph jobs give each kernel too few blocks to fill a card, so alone they
would need card time of their own (G 8.3). (d): a tenant cannot switch MIG on, and a slice lends nothing when idle; a
whole-card job would get a quarter of the blocks (G 8.4). (e) as the design: processes in turn never run kernels at the
same moment, so blocks idle inside a kernel stay idle (G 8.1); it stays only as the fallback. (f): spanning adds no
throughput to independent jobs, lets one fault stop three cards, and its all-reduce takes blocks from the computation
(G 9.1); the link is unmeasured (G 9.6). (g): two math-limited jobs each run at about half speed (G 8.6).

**Choice.** (c). Card 1: the pipeline whole (retriever, spans encoded again, 150 M reader). Card 2: the graph family's
150 M reader. Card 3: the 0.6 B reader. Beside the main jobs, under MPS: the hybrid, model B and the hybrid's arms,
spread over the three cards (M3), each with a thread share of 25 % to start (CUDA_MPS_ACTIVE_THREAD_PERCENTAGE; the
main job unlimited), a device-memory cap (the MPS limit and the framework's per-process fraction), below-normal client
priority, and its data held on its card. Each main job at its fill micro-batch (M6), BF16 with FP32 master weights,
fused kernels and FlashAttention, no activation recomputation while memory allows. Nothing spans cards in the first
eight hours. If MPS cannot start in the pod, the small jobs run beside the main jobs as plain processes, under the same
refutation.

**Why.** A job fills a card first with more work per step (G 1.7, G 5.4). After that, the blocks idle in its
element-wise, normalisation and optimiser phases and in its data gaps can be used only by work running at the same
moment (G 1.4, G 8.1, G 8.3); the graph jobs, with few blocks per kernel, are the case MPS is made for. The thread cap
keeps the main job's speed; the memory cap keeps one process's cache from pushing another out (G 6.5). Independent
cards keep a fault to one card (the model hypothesis's M10); within a card, MPS couples faults (G 8.3), and 30-minute
checkpoints bound the loss. An equal card budget per family stays the like-with-like rule for whole designs, and every
checkpoint records the examples seen, so the families are also compared at equal reader examples.

**Rests on.** record: docs/program/learning/MECHANISMS-GPU-TRAINING.md; record:
docs/program/hypotheses/MODEL-HYPOTHESIS-2026-11-26.md; record:
docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md; count first: whether the MPS control daemon starts and
a client attaches inside the pod; assumption (an equal card budget per family is the fair comparison of whole
designs).

**Refuted if.** With the small jobs beside it, a main job's tokens a second fall by more than a fifth from its speed
alone (then their thread share is halved; if it still falls, they move to M8's queue); or one card's main job ends
with over an hour left while another's is cut (then the free card takes the next queue item, and the split is
rebalanced in the next block).

### M3. Hour by hour on each card (changed 2 Dec)

**Depends on.** M1, M2; the model hypothesis's M10 (b): rows built once, stages trained apart, shortlists frozen.

**Alternatives.** (a) The reader after the retriever, on the tuned retriever's shortlists (P11's order). (b)
Shortlists frozen before the window from the untuned first stages, so that no card waits for another. (c) The hybrid
cross-fitted in the window to hand its own top 16 to the graph family's reader.

**Ruled out.** (a): encoding all 3.4 M training spans again with the tuned retriever takes about 2.8 hours on one card
at the planning speed (4 times the measured 84 a second), so the reader would start after hour six. (c): it doubles the
hybrid's runs and makes the reader wait for them.

**Choice.** (b), with these slots (planning estimates at 4 times the 12 GB card; M6 recomputes them):

| card | 0:00-0:20 | 0:20-3:40 | 3:40-4:20 | 4:20-7:30 | 7:30-8:00 |
|---|---|---|---|---|---|
| 1 pipeline | speed check | retriever, tuned (InfoNCE, in-batch and 7 hard negatives, false-negative guard), filled batch; beside it two arms | the evaluation repositories' spans encoded again, filled batch; the arms go on | 150 M reader on the frozen shortlists, filled batch; the arms go on | validation read in full, tuned and untuned shortlists |
| 2 graph | speed check | 150 M reader on the linear stage's top 16, filled batch (0:20-7:30); beside it the hybrid and model B on all the data (0:20 to about 4:00), then two or three arms | | | validation read in full |
| 3 big reader | speed check | Qwen3-Reranker-0.6B on the same shortlists and examples as card 1's reader, filled batch (0:20-7:30); beside it the big hybrid (6 layers, width 512) and two arms | | | validation read in full, with card 1's tuned shortlists |

The hybrid's arms, on a quarter of the data: without the marks relative to the question; without the exact columns
in the starting state; without the gate on past commits; kinds of link merged; attention bias removed (content only);
the bridge (the hybrid on the pipeline's frozen shortlist, placed on card 1); the big form (6 layers, width 512, on
card 3). Model B is not an arm: it trains on all the data. A main job that ends early (its passes done, or its
validation flat by M8's rule at two checkpoints in a row) hands its card to the next item of M8's queue; no card waits
for 7:30.

**Why.** A computation that needs no learning is done once, before (N 14.4): exact columns, negatives and the
shortlists of both untuned first stages. Questions go to a card in whole batches per repository, so files arrive with
their neighbours (N 14.1). Each reader is read at the end on both the untuned and the tuned shortlists, so the cost of
the frozen-shortlist tension is a number, not an argument. The retriever's 1.35 billion tokens (150,000 examples of
about 4,500 tokens, two passes) take about 3.3 hours at 4 times the measured 28,000 tokens a second. A filled card is 4
to 8 times the 12 GB card on matrix work, not 2.5 (G 2.4), so the slots are planning figures and the queue takes the
time a faster card frees. The merge refit needs the tuned channel of the evaluation repositories, written 3:40-4:20, so
it runs 4:20-5:00 on the processors.

**Rests on.** N 14.4; N 14.1; record: docs/program/learning/MECHANISMS-GPU-TRAINING.md; record:
docs/program/hypotheses/MODEL-HYPOTHESIS-2026-11-26.md; record:
docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md.

**Refuted if.** A reader's validation score on the tuned shortlists is below its score on the untuned ones (the
mismatch costs more than the tuned retriever adds: the next block trains the reader on tuned shortlists).

### M4. What the processors and memory run beside the cards (changed 2 Dec)

**Depends on.** M2, M3; the machine's figures.

**Alternatives.** (a) The processors only feed the cards. (b) The cards' loaders first, then the comparison's
processor jobs at low priority. (c) All processor jobs before the window, on the PC.

**Ruled out.** (a): most cores idle for eight paid hours. (c): the merge refit, the validation measures and the
calibration need the window's own outputs.

**Choice.** (b), fitted to the smaller reading (16 processors, 188 GB). Each main job reads pre-tokenized shards held
in RAM as arrays (memory-mapped, not Python lists) through two persistent loader workers, pinned memory and copies that
overlap computation; the small jobs' data sits on their card, with no loader. The pod is made with /dev/shm of at least
8 GB. Two cores run the copy-back to the PC and the status file; the rest, at low priority: the meaning channel with
the tuned vectors and the merge refit on the merge-fit group (4:20-5:00), each checkpoint's validation measure with its
interval, the calibration fits (7:30-8:00), first-stage arms left over from the PC. RAM: every training shard, the
evaluation repositories' vectors and exact record, the hybrid's relation lists. Card memory, per card (estimate): the
main job at its fill micro-batch, about 40 to 55 GB; the small jobs, capped, about 8 to 12 GB; about 10 GB kept free
for the allocator's peaks and the first steps.

**Why.** The cards are the paid resource that binds; a processor job that slows a card costs more than it gains. A
loader in the main process makes the card wait for every batch, and loader workers copy the parent's Python objects, so
the shards are arrays (G 6.3); pinned memory lets the copy overlap computation (G 6.4); the pod's default shared memory
is 64 MB (G 2.6). Memory past what the best micro-batch needs buys no speed (G 5.4), so it is kept for peaks: the
optimiser's state appears after the first step, and an uncapped cache keeps its peak from other processes (G 4.1,
G 6.5). With a shortlist of a few hundred files per question there is no neighbour sampling to do (N 14.2): the
hybrid's data is lists, and the dense bias is built on the card.

**Rests on.** N 14.2; record: docs/program/learning/MECHANISMS-GPU-TRAINING.md; record:
research-tree/build/COMPARISON-PLAN-STATE.md; count first: the pod's processors, RAM and /dev/shm at the first
connection; assumption (two loader workers per card keep a card fed from pre-tokenized arrays).

**Refuted if.** A main job's trace shows its steps waiting on data for more than a twentieth of the step for ten
minutes (then the low-priority jobs pause and the loaders get more workers).

### M5. What is finished before renting (changed 2 Dec: items 4, 6 and 8)

**Depends on.** M1 to M4; the data contract's order of delivery.

**Alternatives.** (a) Rent first and prepare on the pod. (b) Everything that needs no card on the PC first; upload and
set-up on a pod without cards; the cards only for training and the final reading.

**Ruled out.** (a): every hour of upload, set-up or a failed first run is three paid card-hours.

**Choice.** (b). Done before renting, in this order:
1. Player 1's corpus delivered; its checks and the seam tests pass (no leak, same inputs; the shuffle test on the PC's
   card).
2. The models named here fix `test_from`: no earlier than the latest training cut-off among them.
3. On the PC: every repository parsed into spans with its six stores; base-encoder vectors of every span (about 11
   hours on the 12 GB card at the measured 84 a second for 3.4 M spans, an estimate).
4. Exact columns for both families, hard negatives with the false-negative guard, both families' frozen shortlists
   from cross-fitted first stages, each job's examples written and pre-tokenized into arrays, padded to a few fixed
   lengths, the fixed validation sample; leak tests on the stored rows. Each job's global batch and learning rate fixed
   on the PC, reached there by gradient accumulation (the retriever by gradient caching), so the pod changes only the
   number of passes to reach it.
5. The floor and the first-stage arms that need no card (linear against trees, one block of columns removed, raw
   logarithms, channel P off) scored on validation on the PC.
6. Every card job smoke-tested on the PC's card in the same image: a few hundred steps, a save, a kill, a resume, the
   validation scorer, a SMOKE line to compare with the pod's (the practice of the 25 Nov rental). MPS cannot be tried
   on the PC (it runs on Linux only, G 8.3); it is tried in the pod's first five minutes.
7. One resumable command per card; a watchdog (no heartbeat for ten minutes: restart from the last checkpoint; after
   two restarts the slot passes to the next job); a hard end per slot; checkpoints every 30 minutes to a network
   volume; the copy-back to the PC every 30 minutes.
8. Upload sizes known and hash-checked; the data uploaded to the network volume through a pod without cards, and the
   image set up there; the three-card pod then starts on that volume, with /dev/shm of at least 8 GB.

**Why.** Done once, before (N 14.4). Every step that learns from data learns on the training groups only, and what it
learned is carried unchanged (D 6.4); the time cut is applied where rows are written, so the leak tests run on stored
rows before a card is rented (D 9.4); the test is kept apart from every choice (D 6.1). A batch changed on the pod
without its learning rate would be a new, untuned model (G 5.3).

**Rests on.** N 14.4; D 6.4; D 9.4; D 6.1; record: docs/program/learning/MECHANISMS-GPU-TRAINING.md; record:
docs/program/hypotheses/one-model/DATA-CONTRACT.md; record: docs/program/hypotheses/MODEL-HYPOTHESIS-2026-11-26.md;
assumption (a pod without cards can fill and set up the same network volume; to be checked on the deploy page before
renting).

**Refuted if.** A job fails on the pod in its first 20 minutes for a reason the PC's smoke test could have shown (then
the smoke test was incomplete, and that is recorded before the next rental).

### M6. The first 20 minutes, and what is dropped first (changed 2 Dec)

**Depends on.** M2, M3, M5.

**Alternatives.** (a) Fixed micro-batches and example counts from the estimates. (b) Each main job's micro-batch
chosen at the speed check by time per step against batch, the counts computed from the speed measured there, the
utilisation read from the hardware counters where the pod allows, with a fixed order for dropping arms. (c) The
micro-batch chosen as the largest that fits memory.

**Ruled out.** (a): the card's speed is an estimate (4 to 8 times on matrix work, G 2.4), and fixed counts would overrun
a slot or leave a card idle. (c): past the point where the card is full, a larger micro-batch only lengthens the step
(G 5.4).

**Choice.** (b). 0:00-0:05, the pod: card edition, driver, processor-block count, MIG state; the matrix rate in BF16
with FP32 sums, full or half (G 2.3), and the memory rate; peer-to-peer between the three cards and an all-reduce's
bus bandwidth (G 9.6; used only by M8's queue); whether the MPS daemon starts and a client attaches (G 8.3); /dev/shm,
processors and RAM; whether the profiling counters can be read (G 7.7). 0:05-0:20, on each card at once: its main job
at micro-batches of 1, 2, 4 and 8 times the fill floor (tokens per micro-batch at least 4 × 188 × 32,768 / h: about
24,000 at h = 1,024, about 32,000 at h = 768), a few dozen steps each, reading time per step, tokens a second and the
peak memory the tensors hold (not the reserved figure nvidia-smi shows, G 6.5). The chosen micro-batch is the largest
before time per step grows in proportion, within the job's memory share (M4). Then the small jobs start beside it and
its speed is read again (M2's rule). Utilisation is read as SM activity (0.8 or more needed), tensor activity and memory
activity where the counters are open (G 7.2 to G 7.5), else from a short trace (gaps, data waits, launches, G 7.6);
never from nvidia-smi's single utilisation figure, which counts time with any kernel running (G 7.1). Each job logs its
model FLOPs share against the measured matrix rate. Examples per job = (slot − its scoring time) × measured rate ÷
tokens per example. If a slot cannot hold one pass, examples are drawn per repository with their probabilities kept,
never cut at the end of a list. If the measured speed is under half the planning one, arms drop in this order: kinds
merged, no gate, no exact columns in the starting state, no marks, the bridge, bias removed, the big hybrid. Never
dropped: the three whole forms, model B and both reader sizes. A faster card gives more examples and an earlier queue,
not more arms in the block.

**Why.** Time per step against batch is the saturation test that needs no counters (G 5.4); the global batch fixed on
the PC keeps the model the one tuned (G 5.3); the counters may be closed in a container (G 7.7). A sample cut at the
end of a list is a convenience sample (D 1.2); one drawn with known probabilities can be weighted back (D 3.2), and
sampling inside training is the same problem (D 2.10). The arms that test the hybrid's own claims (attention between
candidates, counts in the bias) drop last, because their answer is the one that can change what is built next.

**Rests on.** D 1.2; D 3.2; D 2.10; record: docs/program/learning/MECHANISMS-GPU-TRAINING.md; record:
docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md; count first: the matrix rate, the MPS daemon and the
counters at the first connection.

**Refuted if.** A job's step time moves by more than a fifth after the first 20 minutes (the check did not represent
the run: the micro-batch and counts are recomputed at the next checkpoint); or a main job's SM activity stays under 0.8
at its chosen micro-batch with no data wait (then it is limited by launches or small kernels, not by batch: fused or
captured kernels are tried in the next block, G 6.2).

### M7. What is measured while training, and how the comparison is read

**Depends on.** M1 to M3; the pipeline design's P12; the model hypothesis's M11.

**Alternatives.** (a) The training loss only. (b) A fixed validation sample read at every checkpoint, the full
validation group at the end, the test once afterwards. (c) The test read at every checkpoint.

**Ruled out.** (a): a fit on training rows says nothing about unseen repositories (N 1.1). (c): a test that steers a
choice leaks into it (D 6.1).

**Choice.** (b). Every 30 minutes (hourly for the 0.6 B, so validation stays under a tenth of a card's time): 500
fixed validation questions from every validation repository; the reader reads the top 64 of the frozen shortlist; the
measure is the share of right files among as many top files as there are right files, per repository, averaged with
the sampling weights; the change from the earlier checkpoint carries an interval from resampling repositories. The
retriever's measure: the share of right files inside the shortlist's budget. At 7:30, each family whole on the full
validation group: the exact-set rate after calibration (temperature, then the cost rule with C = 1,900 tokens, the
pipeline design's count 3), the share of needed spans missed, unneeded tokens sent, the shortlist's share of right
files; per repository and per kind of question; and the share of repositories where each family falls below the floor.
Each arm is read on the segment its prediction names (for the hybrid: questions with three or more right files, and
right files tied to each other). The test: once, on the PC, after the window.

**Why.** If a model cannot beat the naive forms, something is wrong (D 7.2); an average hides a segment where a model
is bad (D 7.3); repositories are the sampled unit, weighted back by their probabilities (D 3.2); train on the past,
validate on what follows (D 7.1).

**Rests on.** N 1.1; D 6.1; D 7.1; D 7.2; D 7.3; D 3.2; record:
docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md; count first: the interval of the 500-question
sample at the spread the pilot shows.

**Refuted if.** The sample's interval is wider than the gains it has to see (then the sample grows and is read less
often, still within a tenth of card time).

### M8. The rule for buying more hours

**Depends on.** M7; the owner's words ("can add more if we can expect good results from the more hours added").

**Alternatives.** (a) A fixed extra amount if results look good. (b) A job earns hours while its validation score is
still rising beyond its interval. (c) A fitted curve's forecast of where the score would end.

**Ruled out.** (a): a preference, not computed. (c): it needs a curve form that nothing in the record supports.

**Choice.** (b). At 7:30, and at the end of each extra block, for each main job (the retriever, the two pipeline
readers, the hybrid, model B, the graph family's reader): the gain over its last two hours on the fixed sample, the
same questions at both checkpoints, with its interval. The job is still rising if the interval's lower end is above
zero. If one or more main jobs are still rising, the rule puts a two-hour extension to the owner, with the gain each
rising job made; the rising jobs go on from their checkpoints, and cards whose jobs have flattened take the next item
of a fixed queue. If none is rising, everything is copied back and the pod stops at 8:00. The learning rate is held
constant after its warm-up, so a flat curve means the model and data have flattened, not the schedule, and an
extension continues the same run.

The queue, in order: (1) the graph family's reader at 0.6 B, if card 3's reader led card 1's at equal examples; (2)
the runner-up retriever (gte-modernbert-base), if the tuned shortlist holds under 85 % of right files on validation
(the pipeline design's P5 line), else the retriever's next pass if it is still rising; (3) the pipeline's reader
trained without anchor facts, on all the data (P11's refutation); (4) a teacher (Qwen3-Reranker-8B scoring the
training shortlists) only if the reader's validation errors are mostly relevant files absent from the labels.

**Why.** The owner's rule, made checkable. Two checkpoints read on the same questions give a paired gain, and
resampling repositories gives its interval (D 3.2). Two hours, because the 0.6 B is read hourly and a gain needs more
than one step of change to be told from noise. The gain over the next two hours is taken as at most the gain over the
last two, the expected gain shown to him.

**Rests on.** D 3.2; record: docs/program/hypotheses/one-model/WHERE-IT-STANDS-2026-12-01.md; record:
research-tree/build/DATA-CONTRACT-STATE.md; assumption (under a constant learning rate a curve's next two hours gain
no more than its last two); count first: the share of the reader's validation errors that are relevant files missing
from the labels (for the teacher).

**Refuted if.** An extension bought by the rule gains less than its interval in its two hours (the rule buys too
easily: the bar is raised to a gain of twice the interval).

## Consistency across the decisions

- M1 and M2 agree: each family's whole form has one card and the same reader size; the size question has its own card
  and its answer applies to both; the graph family's small jobs share all three cards without taking a card's slot.
- M2 and M6 agree: M2 fixes how a card is shared, M6 measures the batch that fills it and the cost of the sharing, and
  M2's one-fifth rule is read in M6's last minutes, before the slots run.
- M3 and M5 agree: everything a card reads is written before the window, so no card waits on another or on a disk;
  the one thing produced in the window for another card (card 1's tuned shortlists for card 3's final reading) is
  ready at 4:20, three hours before it is needed; the merge refit follows the encoding it needs (4:20-5:00).
- M4 and M6 agree: the loaders' workers and the memory shares are fixed first, and the measured speed sets the counts,
  so a slow loader or a full card shows at the speed check, not at hour seven.
- M3 and M8 agree: a card freed early and a card freed at 7:30 take the same queue, in the same order.
- M7 and M8 agree: the measure that buys hours is read on validation repositories only; the test is read once, after.
- The tensions left standing and said: each reader learns the untuned first stage's mistakes (M3), measured at 7:30;
  under MPS a fault in a small job can end the main job on its card (M2), bounded by the 30-minute checkpoints.

## What needs the owner's word

- Renting, at the moment it starts, after M5's list is done.
- Sending to the pod: derived rows, vectors and token files of public repositories and the code; never his private
  repositories or the old held-out sets.
- Each extra two-hour block, shown with the gains that earned it.
- Nothing new from the card redesign: MPS ships with the card's driver (nothing installed), and the batch sizes are
  measured, not chosen by him.
