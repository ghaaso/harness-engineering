"""The smoke test's card run (row mb-SMOKE; plan row C56, C59; spec M6 points 3 and 4, M9 point 5, M15 points 5 and 6).
Not a landing test: it needs the PC's card and goes through the card gate (`run_card.sh`), network off.

    python -m smoke.card_run probe
    python -m smoke.card_run toy                       # the shared runtime's toy job, killed and resumed on the card
    python -m smoke.card_run hybrids [--jobs a,b,..]   # M6 point 4's three short runs, M6 point 3's check, the ten jobs
    python -m smoke.card_run retriever                 # the retriever on the local SweRankEmbed-Small: kill, resume,
                                                       # the noise floor, the shuffle test
The workers (`hybrid-worker`, `retr-worker`) are the same module run as separate processes, so a kill is a real SIGKILL.

Everything printed is a record; the SMOKE lines go to `$SMOKE_OUT/smoke_lines.txt` and the log. The values this file
fixes because the run needs one (not the designs, not the specification) are in the block `ASSUMPTIONS` below and are
handed back in NOTES.md.
"""
from __future__ import annotations

import argparse
import dataclasses
import json
import math
import os
import signal
import subprocess
import sys
import time
from pathlib import Path

import numpy as np
import torch

from smoke import line

OUT = Path(os.environ.get("SMOKE_OUT", "/out"))
MODEL_DIR = "/models/SweRankEmbed-Small-local"

# ASSUMPTIONS (the run needs a value; none of these is in the designs or the specification; NOTES.md, "Handed back"):
STEPS = 300                       # "a few hundred steps" (C56)
CUT_AT = 150                      # the kill: at the end of this step, halfway
CKPT_EVERY = 50                   # the save period of the runtime jobs of the smoke run (the pod saves every 30 min)
RETR_CKPT_EVERY, RETR_KEEP = 100, 3   # the retriever saves at 100, 200, 300 and keeps all three (the noise floor reads 100 and 300)
LEN_Q = LEN_S = 256               # the rows' fixed lengths (U2 cut at 256 tokens; mb-TRAIN point 1 leaves them open)
MINI_BATCH = 16                   # the retriever's cache mini-batch (memory only)
HY_DIMS = dict(enc_dim=768, n_columns=32, commit_dim=6, pair_dim=16, sum_hidden=128, bias_hidden=64, activation="gelu")
HY_QUESTIONS, HY_MICRO, HY_MICRO_PER_STEP = 32, 2, 2     # stand-in questions, questions per micro-batch, micro-batches a step
SHORT_STEPS = 100                 # a "short run" of M6 point 4
RATES = (1e-4, 1e-3, 1e-2)        # M6 point 4
WINDOW = 20                       # "still falling at the end": mean of the last WINDOW losses below the WINDOW before


def log(*a):
    print(time.strftime("%H:%M:%S"), *a, flush=True)


def peak_mib():
    return int(torch.cuda.max_memory_reserved() / (1 << 20)) if torch.cuda.is_available() else 0


def emit(rec: dict):
    text = line.format_line(rec)
    OUT.mkdir(parents=True, exist_ok=True)
    with open(OUT / "smoke_lines.txt", "a", encoding="utf-8") as f:
        f.write(text + "\n")
    print(text, flush=True)


def history(out_dir) -> list:
    p = Path(out_dir) / "history.jsonl"
    return [json.loads(x) for x in p.read_text().splitlines() if x.strip()]


def loss_by_step(out_dir) -> dict:
    return {r["step"]: r["loss"] for r in history(out_dir) if r.get("loss") is not None}


def falling(losses: list) -> bool:
    """M6 points 3 and 4, as read here: every loss finite, the mean of the last WINDOW below the WINDOW before it (still
    falling at the end), and below the mean of the first WINDOW (it has fallen over the run: a loss that rose to many
    times its start and is easing is not falling; seen at rate 1e-2, 5.2 to 34)."""
    if len(losses) < 2 * WINDOW or not all(math.isfinite(x) for x in losses):
        return False
    last = float(np.mean(losses[-WINDOW:]))
    return last < float(np.mean(losses[-2 * WINDOW:-WINDOW])) and last < float(np.mean(losses[:WINDOW]))


def diverged(losses: list) -> bool:
    return (not all(math.isfinite(x) for x in losses)) or max(losses) > 10 * max(losses[0], 1e-9) and losses[-1] > losses[0]


def worker(args: list, expect_kill=False) -> int:
    cmd = [sys.executable, "-u", "-m", "smoke.card_run", *args]
    log("run", " ".join(args))
    rc = subprocess.run(cmd, env=os.environ).returncode
    log("exit", rc)
    if expect_kill and rc != -signal.SIGKILL:
        raise RuntimeError(f"the cut run should end by SIGKILL, ended {rc}")
    if not expect_kill and rc != 0:
        raise RuntimeError(f"worker {args[:2]} failed, exit {rc}")
    return rc


def rel_diff(a, b) -> float:
    a = torch.cat([v.float().reshape(-1) for _, v in sorted(a.items())])
    b = torch.cat([v.float().reshape(-1) for _, v in sorted(b.items())])
    return float(((a - b).abs() / (b.abs() + 1e-7)).max())


# ------------------------------------------------------------------------------------------------ probe / toy

def cmd_probe(_):
    log("cuda", torch.cuda.is_available(), line.card_name(), "torch", torch.__version__)
    x = torch.randn(1024, 1024, device="cuda")
    with torch.autocast("cuda", dtype=torch.bfloat16):
        y = x @ x
    log("bf16 matmul ok", y.dtype, float(y.float().abs().mean()))
    from sentence_transformers import SentenceTransformer
    m = SentenceTransformer(MODEL_DIR, trust_remote_code=True, device="cuda")
    e = m.encode(["def f(x): return x"], normalize_embeddings=True)
    log("SweRankEmbed-Small-local loads; embedding", e.shape, "max_seq_length", m.max_seq_length,
        "parameters", sum(p.numel() for p in m.parameters()))
    print("PEAK_MIB", peak_mib())


def cmd_toy(_):
    here = Path("/w/research-tree/build/model2/tests/train")
    sys.path.insert(0, str(here))
    import toy_job
    work = OUT / "toy"
    import shutil
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir(parents=True)
    shards = work / "shards"
    toy_job.make_shards(shards)
    base = [sys.executable, str(here / "toy_job.py")]

    def run(out, *extra):
        return subprocess.run([*base, str(out), str(shards), "12", "--device", "cuda", *extra]).returncode

    assert run(work / "whole") == 0
    assert run(work / "cut", "--die-after-step", "8") == -signal.SIGKILL
    assert run(work / "cut") == 0
    sa = json.loads((work / "whole" / "status.json").read_text())
    sb = json.loads((work / "cut" / "status.json").read_text())
    wa = torch.load(work / "whole" / "final.pt", weights_only=True)
    wb = torch.load(work / "cut" / "final.pt", weights_only=True)
    rd = rel_diff(wb, wa)
    ok = bool(sa["examples_seen"] == sb["examples_seen"] == 96 and rd <= 1e-4)
    la = loss_by_step(work / "whole")
    emit({"versions": line.versions(), "card": line.card_name(), "job": "toy_runtime", "steps": 12,
          "loss_at": {s: la[s] for s in line.LOSS_STEPS if s <= 12}, "examples_seen": 96,
          "checkpoint_hash": line.checkpoint_hash(work / "whole"), "resumed_equals_unbroken": ok,
          "scorer": {"kind": "toy regression: no file ranking", "final_loss_unbroken": sa["loss"],
                     "final_loss_resumed": sb["loss"], "weights_max_rel_diff": rd}})
    print("PEAK_MIB", peak_mib())


# ------------------------------------------------------------------------------------------------ the hybrid family

def hy_dims():
    from filefind.graph.model.config import Dims
    return Dims(**HY_DIMS)


def hy_questions(n, seed=0):
    """Stand-in questions at the real slot counts (up to 200 files and 99 commits), random inputs: the graph family has
    no inputs built from the stand-in (mb-GMODEL point 1), so this run is machinery, not reading."""
    from filefind.graph.model.config import QUESTION_KINDS, RELATIONS, ROLES
    from tests.graph_model.toy import question
    dims, g, qs = hy_dims(), np.random.default_rng(seed), []
    for i in range(n):
        nf, nc = int(g.integers(60, 201)), int(g.integers(10, 100))
        toks = {"q": [0], "f": list(range(1, 1 + nf)), "c": list(range(1 + nf, 1 + nf + nc))}
        edges = set()
        for r in RELATIONS:
            a, b = ROLES[r]
            for _ in range(min(300, len(toks[a]) * len(toks[b]))):
                s, d = int(g.choice(toks[a])), int(g.choice(toks[b]))
                if s != d:
                    edges.add((s, d, r))
        right = np.zeros(nf, bool)
        right[g.choice(nf, size=3, replace=False)] = True
        qs.append(question(sorted(edges), nf, nc, seed=seed * 1000 + i, qid=f"stand-in/{i}", kind=QUESTION_KINDS[i % 3],
                           start_w=g.random((nf, 3)), offset=g.normal(size=nf), right=right,
                           never=(~right) & (g.random(nf) < 0.1), rel_const=0.5 + g.random(len(RELATIONS)),
                           loss_weight=1.0, dims=dims))
    return qs


class QData(torch.utils.data.Dataset):
    def __init__(self, qs, dims):
        self.qs, self.dims = qs, dims

    def __len__(self):
        return len(self.qs)

    def __getitem__(self, i):
        return self.__getitems__([i])

    def __getitems__(self, idx):
        from filefind.graph.model.batch import collate
        b = collate([self.qs[i] for i in idx], self.dims)
        b["index"] = torch.as_tensor(list(idx), dtype=torch.int64)
        return b


def hybrid_score(model, qs, dims) -> dict:
    """The validation scorer on the stand-in questions: the share of right files in the top R, the questions the model
    trained on (the graph family has no held-out stand-in), and the uniform level R/N."""
    from filefind.eval.measure import share_in_top_r
    from filefind.graph.model.batch import collate
    model.eval()
    shares, chance = [], []
    with torch.no_grad():
        for q in qs:
            b = {k: (v.to("cuda") if torch.is_tensor(v) else v) for k, v in collate([q], dims).items()}
            s = model(b)[0, :len(q.files)].float().cpu().numpy()
            order = [q.files[i] for i in np.argsort(-s, kind="stable")]
            right = {q.files[i] for i in np.flatnonzero(np.asarray(q.right))}
            shares.append(share_in_top_r(order, right))
            chance.append(len(right) / len(q.files))
    return {"kind": "machinery: random stand-in questions, scored on the questions it trained on",
            "measure_mean": float(np.mean(shares)), "uniform_level": float(np.mean(chance)), "questions": len(qs)}


def cmd_hybrid_worker(a):
    if a.deterministic:
        os.environ["CUBLAS_WORKSPACE_CONFIG"] = ":4096:8"
        torch.use_deterministic_algorithms(True)
    from filefind.graph.model import jobs as gj
    from filefind.graph.model.loss import BatchWeight, loss_sum
    from filefind.train import CHECKPOINT_EVERY_S, TrainConfig, permutation_order, train
    torch.set_num_threads(2)
    dims = hy_dims()
    qs = hy_questions(HY_QUESTIONS)
    ds = QData(qs, dims)
    torch.manual_seed(7)
    model = gj.build(gj.job(a.job), dims)
    opt = torch.optim.AdamW([p for p in model.parameters() if p.requires_grad], lr=a.lr)
    cfg = TrainConfig(job=a.job, out_dir=a.out, micro_batches_per_step=HY_MICRO_PER_STEP, total_steps=a.steps,
                      warmup_steps=max(1, int(0.1 * a.steps)), precision="bf16", seed=7, num_workers=0,
                      checkpoint_every_s=CHECKPOINT_EVERY_S, status_every_s=0.0, checkpoint_every_steps=CKPT_EVERY)

    def on_step_end(step, progress):
        if a.die_after_step is not None and step == a.die_after_step:
            os.kill(os.getpid(), signal.SIGKILL)
    train(model, opt, loss_sum, BatchWeight(per_micro_batch=float(HY_MICRO)), ds, permutation_order(len(ds), HY_MICRO, 7),
          cfg, "cuda", on_step_end=on_step_end)
    torch.save(model.state_dict(), Path(a.out) / "final.pt")
    (Path(a.out) / "scorer.json").write_text(json.dumps(hybrid_score(model, qs, dims)))
    print("PEAK_MIB", peak_mib())


def hy_run(job, lr, steps, tag):
    out = OUT / "hybrid" / job / tag
    import shutil
    shutil.rmtree(out, ignore_errors=True)
    worker(["hybrid-worker", "--job", job, "--out", str(out), "--lr", repr(lr), "--steps", str(steps)])
    return out


def cmd_hybrids(a):
    from filefind.graph.model import jobs as gj
    names = a.jobs.split(",") if a.jobs else [j.name for j in gj.JOBS]
    # M6 point 4: three short runs of the hybrid, one rate for all jobs without a recipe, read on the training loss only
    short = {}
    for lr in RATES:
        out = hy_run("hybrid", lr, SHORT_STEPS, f"short-{lr:g}")
        short[lr] = list(loss_by_step(out).values())
        log(f"short run lr {lr:g}: first {short[lr][0]:.4f} last {short[lr][-1]:.4f} falling at the end "
            f"{falling(short[lr])}")
    ok = [lr for lr in RATES if falling(short[lr])]
    if not ok:
        raise RuntimeError("no short run is still falling at its end: no rate can be taken (M6 point 4); handed back")
    lr = max(ok)
    log(f"M6 point 4: rate taken {lr:g} (rates still falling at the end: {ok})")
    (OUT / "hybrid_rate.json").write_text(json.dumps({"rates_falling": ok, "taken": lr,
                                                      "short": {repr(k): v for k, v in short.items()}}))
    for job in names:
        halvings = 0
        cur = lr
        while True:    # M6 point 3: the loss falls over the run and does not diverge; else the rate is halved, recorded
            whole = hy_run(job, cur, STEPS, "whole")
            ls = list(loss_by_step(whole).values())
            if falling(ls) and not diverged(ls):
                break
            halvings += 1
            log(f"{job}: lr {cur:g} did not stand (falling {falling(ls)}, diverged {diverged(ls)}): halved")
            cur /= 2
            if halvings > 6:
                raise RuntimeError(f"{job}: the rate was halved six times and the loss still did not fall")
        import shutil
        cut = OUT / "hybrid" / job / "cut"
        shutil.rmtree(cut, ignore_errors=True)
        base = ["hybrid-worker", "--job", job, "--out", str(cut), "--lr", repr(cur), "--steps", str(STEPS)]
        worker([*base, "--die-after-step", str(CUT_AT)], expect_kill=True)
        worker(base)
        sa = json.loads((whole / "status.json").read_text())
        sb = json.loads((cut / "status.json").read_text())
        rd = rel_diff(torch.load(cut / "final.pt", weights_only=True), torch.load(whole / "final.pt", weights_only=True))
        ok_eq = bool(sa["examples_seen"] == sb["examples_seen"] and rd <= 1e-4)
        la = loss_by_step(whole)
        scorer = json.loads((whole / "scorer.json").read_text())
        scorer.update({"lr": cur, "halvings": halvings, "weights_max_rel_diff": rd, "restarts": sb.get("restarts")})
        emit({"versions": line.versions(), "card": line.card_name(), "job": job, "steps": STEPS,
              "loss_at": {s: la[s] for s in line.LOSS_STEPS if s <= STEPS}, "examples_seen": sa["examples_seen"],
              "checkpoint_hash": line.checkpoint_hash(whole), "resumed_equals_unbroken": ok_eq, "scorer": scorer})
    print("PEAK_MIB", peak_mib())


def cmd_hybrid_determinism(a):
    """Why did the cut hybrid runs not equal the unbroken ones? Their losses already differed in the 7th digit at step 3,
    before the kill: two unbroken processes of one job are not the same run (atomic adds in the typed sum, BF16). This
    runs the job twice unbroken and once cut, all with deterministic algorithms, and compares the three."""
    import shutil
    lr = json.loads((OUT / "hybrid_rate.json").read_text())["taken"]
    outs = {k: OUT / "hybrid" / a.job / f"det-{k}" for k in ("whole1", "whole2", "cut")}
    for p in outs.values():
        shutil.rmtree(p, ignore_errors=True)
    base = lambda k: ["hybrid-worker", "--job", a.job, "--out", str(outs[k]), "--lr", repr(lr), "--steps", str(STEPS), "--deterministic"]
    worker(base("whole1"))
    worker(base("whole2"))
    worker([*base("cut"), "--die-after-step", str(CUT_AT)], expect_kill=True)
    worker(base("cut"))
    w = {k: torch.load(p / "final.pt", weights_only=True) for k, p in outs.items()}
    d_two = rel_diff(w["whole2"], w["whole1"])
    d_cut = rel_diff(w["cut"], w["whole1"])
    norm = lambda x, y: float(sum(((x[k].float() - y[k].float()) ** 2).sum() for k in x) ** 0.5 / sum((y[k].float() ** 2).sum() for k in y) ** 0.5)
    log(f"DETERMINISM {a.job}: two unbroken runs differ by norm-relative {norm(w['whole2'], w['whole1']):.3g} (max relative {d_two:.3g}); "
        f"cut and resumed against unbroken: norm-relative {norm(w['cut'], w['whole1']):.3g} (max relative {d_cut:.3g})")
    sa = json.loads((outs["whole1"] / "status.json").read_text())
    sb = json.loads((outs["cut"] / "status.json").read_text())
    la = loss_by_step(outs["whole1"])
    emit({"versions": line.versions(), "card": line.card_name(), "job": a.job + "_deterministic", "steps": STEPS,
          "loss_at": {s: la[s] for s in line.LOSS_STEPS if s <= STEPS}, "examples_seen": sa["examples_seen"],
          "checkpoint_hash": line.checkpoint_hash(outs["whole1"]),
          "resumed_equals_unbroken": bool(sa["examples_seen"] == sb["examples_seen"] and d_cut <= 1e-4),
          "scorer": {"unbroken_twice_max_rel_diff": d_two, "resumed_max_rel_diff": d_cut, "lr": lr,
                     "deterministic_algorithms": True}})
    print("PEAK_MIB", peak_mib())


# ------------------------------------------------------------------------------------------------ the retriever

class HFTok:
    """The local model's tokenizer as the rows pass wants it: ids with their special tokens, cut to a fixed length (the
    rows raise on a longer sequence); the question carries the recipe's query prompt, a span none (B2 of mb-RETR)."""

    def __init__(self, prompt):
        from transformers import AutoTokenizer
        self.t = AutoTokenizer.from_pretrained(MODEL_DIR)
        self.prompt = prompt
        self.pad = self.t.pad_token_id

    def offsets(self, text):
        return [tuple(o) for o in self.t(text, add_special_tokens=False, return_offsets_mapping=True)["offset_mapping"]]

    def enc_q(self, text):
        return self.t(self.prompt + text, truncation=True, max_length=LEN_Q)["input_ids"]

    def enc_s(self, text):
        return self.t(text, truncation=True, max_length=LEN_S)["input_ids"]


def load_model(state_file=None):
    from sentence_transformers import SentenceTransformer
    m = SentenceTransformer(MODEL_DIR, trust_remote_code=True, device="cuda")
    m.max_seq_length = LEN_S
    if state_file is not None:
        from safetensors.torch import load_file
        missing = m.load_state_dict(load_file(state_file), strict=True)
        log("loaded", state_file, missing)
    return m


def retr_data(rows_dir, span_json, perm_json=None):
    from filefind.retriever.data import RetrieverData, RowsSet
    from smoke.shuffled import ShuffledRetrieverData
    span_file = json.loads(Path(span_json).read_text())
    data = RetrieverData([RowsSet("gh-0", rows_dir, span_file)], count_key=lambda r, b, s: (r, s))
    if perm_json:
        data = ShuffledRetrieverData(data, json.loads(Path(perm_json).read_text()))
    return data


def cmd_retr_worker(a):
    from filefind.retriever.recipe import RECIPE
    from smoke import jobs
    order = json.loads(Path(a.order).read_text())
    data = retr_data(a.rows, a.spans, a.perm)
    tok = HFTok("")
    trainer, losses = jobs.run_retriever(load_model, data, order, RECIPE, a.out, pad_id=tok.pad, mini_batch_size=MINI_BATCH,
                                         checkpoint_steps=RETR_CKPT_EVERY, use_cpu=False, seed=0,
                                         die_at=a.die_after_step, die_mode="kill", resume=a.resume, num_workers=0,
                                         keep_checkpoints=RETR_KEEP)
    (Path(a.out) / "losses.json").write_text(json.dumps(losses))
    print("steps run in this process:", trainer.step_log.steps[:1], "..", trainer.step_log.steps[-1:])
    print("PEAK_MIB", peak_mib())


def score_with(model, passed, work, name):
    from filefind.retriever.reencode import reencode_store
    from smoke import path
    from smoke.line import PREFIX  # noqa: F401
    from filefind.retriever.recipe import RECIPE
    qvec, spans = {}, {}
    for qid, prep in passed.preps.items():
        vs = reencode_store(prep.store, model, out_dir=work / "vec" / name / qid.replace("/", "_"), name=name,
                            batch_size=32)
        spans[qid] = (vs.ids, vs.matrix.astype(np.float32))
        qvec[qid] = np.asarray(model.encode([RECIPE.query_prompt + prep.question.text], normalize_embeddings=True,
                                            convert_to_numpy=True, show_progress_bar=False)[0], dtype=np.float32)
    return path.score_fixture(passed, qvec, spans)


def chance_on_fixture(passed) -> dict:
    """The two chance levels on the stand-in's questions (M15 point 5), plain means (one cluster: no interval)."""
    from filefind.eval.chance import answer_counts, popularity_blocks
    from filefind.eval.measure import expected_share_with_ties
    from smoke import path
    train_ans = {q: right_files(p) for q, p in passed.preps.items()}
    counts = answer_counts(train_ans, {q: "gh-0" for q in train_ans})["gh-0"]
    uni, pop = [], []
    for qid, p in sorted(passed.preps.items()):
        right = path.right_files(p)
        if not right:
            continue
        cand = path.tree_of(p)
        uni.append(expected_share_with_ties([set(cand)], right))
        pop.append(expected_share_with_ties(popularity_blocks(cand, counts), right))
    return {"uniform": float(np.mean(uni)), "popularity": float(np.mean(pop))}


def right_files(p):
    from smoke import path
    return path.right_files(p)


def cmd_retriever(a):
    import shutil
    from filefind.contract.standin import build
    from filefind.eval.chance import shuffle_answers
    from filefind.retriever.recipe import RECIPE
    from smoke import path
    work = OUT / "retriever"
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir(parents=True)
    tok = HFTok(RECIPE.query_prompt)
    s = build(work / "standin" / "corpus")
    passed = path.rows_pass(s, work, tok, encode_question=tok.enc_q, encode_tokens=tok.enc_s, pad_id=tok.pad,
                            len_question=LEN_Q, len_span=LEN_S)
    for ln in path.end_check(passed):
        log("end check:", ln)
    (work / "spans.json").write_text(json.dumps({q: p.span_file for q, p in passed.preps.items()}))
    data = retr_data(passed.out, work / "spans.json")
    n = len(data)
    passes = -(-STEPS * RECIPE.global_batch // n)
    rng = np.random.default_rng(5)
    order = [int(i) for _ in range(passes) for i in rng.permutation(n)][:STEPS * RECIPE.global_batch]
    (work / "order.json").write_text(json.dumps(order))
    log(f"examples {n}, passes {passes}, order {len(order)}, steps {len(order) // RECIPE.global_batch}")
    common = ["--rows", str(passed.out), "--spans", str(work / "spans.json"), "--order", str(work / "order.json")]
    # the untuned model's reading, for reference
    base_model = load_model()
    untuned = score_with(base_model, passed, work, "untuned")
    del base_model
    chance = chance_on_fixture(passed)
    log("untuned", untuned["measure_mean"], "chance", chance)
    # unbroken, then cut and resumed
    worker(["retr-worker", *common, "--out", str(work / "whole")])
    worker(["retr-worker", *common, "--out", str(work / "cut"), "--die-after-step", str(CUT_AT)], expect_kill=True)
    ck = sorted((work / "cut").glob("checkpoint-*"), key=lambda p: int(p.name.split("-")[1]))[-1].name
    log("checkpoint the resume starts from:", ck)
    worker(["retr-worker", *common, "--out", str(work / "cut"), "--resume"])
    from safetensors.torch import load_file
    fin = f"checkpoint-{STEPS}"
    wa = load_file(work / "whole" / fin / "model.safetensors")
    wb = load_file(work / "cut" / fin / "model.safetensors")
    rd = rel_diff(wb, wa)
    log(f"resumed against unbroken: weights max relative difference {rd:.3g}")
    # the noise floor (M9 point 5): two saves of one run at a constant rate, 200 steps apart, on the fixture
    m1 = load_model(work / "whole" / "checkpoint-100" / "model.safetensors")
    r100 = score_with(m1, passed, work, "ck100")
    del m1
    m2 = load_model(work / "whole" / fin / "model.safetensors")
    r300 = score_with(m2, passed, work, "ck300")
    del m2
    floor = abs(r300["measure_mean"] - r100["measure_mean"])
    log(f"NOISE_FLOOR |measure(step {STEPS}) - measure(step 100)| = {floor:.6f} "
        f"({r100['measure_mean']:.4f} -> {r300['measure_mean']:.4f}); fixture, one cluster, {r300['questions']} questions")
    # the loss: M6 point 3
    ls = [v for _, v in json.loads((work / "whole" / "losses.json").read_text())]
    la = dict(json.loads((work / "whole" / "losses.json").read_text()))
    log(f"M6 point 3: loss {ls[0]:.4f} -> {ls[-1]:.6f}; falling {falling(ls)}; diverged {diverged(ls)}")
    hist = json.loads((work / "whole" / "status" / "status.json").read_text())
    emit({"versions": line.versions(), "card": line.card_name(), "job": "retriever", "steps": STEPS,
          "loss_at": {s: la[s] for s in line.LOSS_STEPS if s <= STEPS}, "examples_seen": STEPS * RECIPE.global_batch,
          "checkpoint_hash": line.checkpoint_hash(work / "whole"), "resumed_equals_unbroken": bool(rd <= 1e-4),
          "scorer": {**{k: r300[k] for k in ("measure_mean", "questions", "per_question")},
                     "untuned_measure_mean": untuned["measure_mean"], "chance": chance, "noise_floor": floor,
                     "weights_max_rel_diff": rd, "interval": r300["interval"], "status": hist["state"]}})
    # the shuffle test on the card (M15 point 5): answers shuffled between the examples inside the repository
    ex = data.examples
    answers = {str(i): {e.positive} for i, e in enumerate(ex)}
    sh = shuffle_answers(answers, {k: "gh-0" for k in answers}, seed=3)
    first = {}
    for i, e in enumerate(ex):
        first.setdefault(e.positive, i)
    perm = [first[next(iter(sh[str(i)]))] for i in range(len(ex))]
    moved = sum(1 for i, j in enumerate(perm) if ex[j].positive != ex[i].positive)
    (work / "perm.json").write_text(json.dumps(perm))
    log(f"shuffle: {moved} of {len(ex)} examples got another example's positive")
    worker(["retr-worker", *common, "--perm", str(work / "perm.json"), "--out", str(work / "shuf")])
    ms = load_model(work / "shuf" / fin / "model.safetensors")
    rs = score_with(ms, passed, work, "shuf")
    lsh = dict(json.loads((work / "shuf" / "losses.json").read_text()))
    log(f"SHUFFLE_TEST trained on shuffled answers, scored on the true ones: {rs['measure_mean']:.4f}; chance uniform "
        f"{chance['uniform']:.4f}, by training answers {chance['popularity']:.4f}; trained on true answers "
        f"{r300['measure_mean']:.4f}; no interval (one cluster)")
    emit({"versions": line.versions(), "card": line.card_name(), "job": "retriever_shuffled", "steps": STEPS,
          "loss_at": {s: lsh[s] for s in line.LOSS_STEPS if s <= STEPS}, "examples_seen": STEPS * RECIPE.global_batch,
          "checkpoint_hash": line.checkpoint_hash(work / "shuf"), "resumed_equals_unbroken": False,
          "scorer": {"measure_mean": rs["measure_mean"], "questions": rs["questions"], "chance": chance,
                     "trained_on_true_answers": r300["measure_mean"], "examples_moved": moved,
                     "resumed_equals_unbroken_note": "not run for this job: false is printed for 'not tested'",
                     "interval": rs["interval"]}})
    print("PEAK_MIB", peak_mib())


def main(argv=None):
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest="cmd", required=True)
    sub.add_parser("probe")
    sub.add_parser("toy")
    h = sub.add_parser("hybrids")
    h.add_argument("--jobs", default="")
    w = sub.add_parser("hybrid-worker")
    w.add_argument("--job", required=True)
    w.add_argument("--out", required=True)
    w.add_argument("--lr", type=float, required=True)
    w.add_argument("--steps", type=int, required=True)
    w.add_argument("--die-after-step", type=int)
    w.add_argument("--deterministic", action="store_true")
    d = sub.add_parser("hybrid-determinism")
    d.add_argument("--job", default="hybrid")
    sub.add_parser("retriever")
    r = sub.add_parser("retr-worker")
    r.add_argument("--rows", required=True)
    r.add_argument("--spans", required=True)
    r.add_argument("--order", required=True)
    r.add_argument("--out", required=True)
    r.add_argument("--perm")
    r.add_argument("--die-after-step", type=int)
    r.add_argument("--resume", action="store_true")
    a = ap.parse_args(argv)
    {"probe": cmd_probe, "toy": cmd_toy, "hybrids": cmd_hybrids, "hybrid-worker": cmd_hybrid_worker, "hybrid-determinism": cmd_hybrid_determinism,
     "retriever": cmd_retriever, "retr-worker": cmd_retr_worker}[a.cmd](a)
    return 0


if __name__ == "__main__":
    sys.exit(main())
