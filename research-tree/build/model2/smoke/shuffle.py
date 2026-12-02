"""The shuffle test's machinery (spec M15 point 5; plan row C59; DC 279-280; INVENTORY C59), on processors.

M15 point 5: "Answers are shuffled between questions inside each repository. Chance is the level of a ranker that ignores
the question: per repository, a uniform order's expected measure and the order by how often a file is an answer in
training, averaged with M9's weights. The test passes when the shuffled model's interval holds that level or lies below
it. It runs for the linear stage on processors and for the retriever on the PC's card in the smoke test (CP 264-265)."

This file holds what both runs share: a small world with a known rule from question to right files (so a trained model
can learn something real), the trained ranker, the scoring of held-out questions into the evaluation package's
observations, and `shuffle_test`, which trains one model on the true answers and one on answers shuffled by the
evaluation package's own `shuffle_answers`, scores both on the held-out questions' true answers, and reads both against
the chance levels with `chance_levels` and `shuffle_verdict`. The scorer, the shuffle and the chance level are not
written here: they are mb-EVAL's locked package (`filefind.eval`).

The world (a stand-in, not a model of any repository): a question is a vector u; a repository has files with vectors f;
the right files of a question are the R files with the highest (W u) . f for one fixed matrix W the same in every
repository. A ranker that learns W from other repositories' questions ranks held-out questions above chance; one that was
given answers unrelated to the questions cannot.

"Which of the two levels is 'that level'" is open in the specification (mb-EVAL's NOTES, point 3): both verdicts are
returned and the test reads the two.
"""
from __future__ import annotations

import dataclasses

import numpy as np
import torch

from filefind.eval.chance import (QuestionCase, answer_counts, chance_levels, shuffle_answers, shuffle_verdict)
from filefind.eval.design import Design, Obs, Repo
from filefind.eval.interval import reading
from filefind.eval.measure import share_in_top_r, tie_key

STRATA = ("S1", "S2")


@dataclasses.dataclass(frozen=True)
class World:
    dim: int
    n_files: int
    n_right: int
    W: np.ndarray
    train: dict      # question id -> (repo id, u)
    train_answers: dict
    files: dict      # repo id -> [n_files, dim] file vectors (train repositories and held-out ones)
    held: dict       # question id -> (repo id, u)
    held_answers: dict
    history: dict    # question id -> (repo id, u): earlier questions of a held-out repository, for the popularity order
    history_answers: dict
    design: Design


def _right(W, u, F, r):
    s = F @ (W @ u)
    return frozenset(f"f{j}" for j in np.argsort(-s, kind="stable")[:r])


def make_world(*, seed, dim=8, n_files=12, n_right=2, train_repos=30, train_q=12, held_repos=16, hist_q=6, held_q=6):
    g = np.random.default_rng(seed)
    W = g.normal(size=(dim, dim))
    files, train, tans, held, hans, hist, hisans = {}, {}, {}, {}, {}, {}, {}
    for r in range(train_repos):
        rid = f"tr-{r}"
        files[rid] = g.normal(size=(n_files, dim))
        for i in range(train_q):
            u = g.normal(size=dim)
            train[f"{rid}/{i}"] = (rid, u)
            tans[f"{rid}/{i}"] = _right(W, u, files[rid], n_right)
    repos = {}
    for r in range(held_repos):
        rid = f"ho-{r}"
        files[rid] = g.normal(size=(n_files, dim))
        repos[rid] = Repo(rid, f"k{r}", STRATA[r % 2], 0.5, "valid", "git", 1.0)
        for i in range(hist_q):
            u = g.normal(size=dim)
            hist[f"{rid}/h{i}"] = (rid, u)
            hisans[f"{rid}/h{i}"] = _right(W, u, files[rid], n_right)
        for i in range(held_q):
            u = g.normal(size=dim)
            held[f"{rid}/{i}"] = (rid, u)
            hans[f"{rid}/{i}"] = _right(W, u, files[rid], n_right)
    return World(dim, n_files, n_right, W, train, tans, files, held, hans, hist, hisans,
                 Design.for_group(repos, "valid"))


def train_ranker(world: World, answers: dict, *, seed: int, steps: int = 300, lr: float = 0.05,
                 only=None) -> torch.Tensor:
    """A bilinear ranker score(u, f) = (M u) . f trained on `answers` of the training questions: per right file a
    softmax over it and the files that are not right (the loss of the graph family, RK 7 point 1, without the weights).
    Returns M. Full batch, Adam, a fixed number of steps; nothing is chosen by the held-out questions. : the training
    questions to use (default all)."""
    g = torch.Generator().manual_seed(seed)
    M = (0.01 * torch.randn(world.dim, world.dim, generator=g, dtype=torch.float64)).requires_grad_(True)
    qs = sorted(world.train if only is None else only)
    U = torch.tensor(np.stack([world.train[q][1] for q in qs]), dtype=torch.float64)
    F = torch.tensor(np.stack([world.files[world.train[q][0]] for q in qs]), dtype=torch.float64)
    right = torch.zeros(len(qs), world.n_files, dtype=torch.bool)
    for i, q in enumerate(qs):
        for f in answers[q]:
            right[i, int(f[1:])] = True
    opt = torch.optim.Adam([M], lr=lr)
    for _ in range(steps):
        opt.zero_grad()
        s = torch.einsum("qnd,qd->qn", F, U @ M.T)
        wrong_lse = torch.logsumexp(s.masked_fill(right, float("-inf")), dim=1, keepdim=True)
        per = torch.logaddexp(s, wrong_lse) - s
        loss = ((per * right).sum(1) / right.sum(1)).mean()
        loss.backward()
        opt.step()
    return M.detach()


def rank_files(world: World, M: torch.Tensor, qid: str, table: dict) -> list:
    rid, u = table[qid]
    s = world.files[rid] @ (M.numpy() @ u)
    names = [f"f{j}" for j in range(world.n_files)]
    return sorted(names, key=lambda f: (-s[int(f[1:])], tie_key(qid, f)))   # ties: the one key every ranker uses (M1)


def observations(world: World, M: torch.Tensor) -> list:
    out = []
    for q in sorted(world.held):
        rid = world.held[q][0]
        order = rank_files(world, M, q, world.held)
        out.append(Obs(q, rid, "change", "C1", 1, 1.0, share_in_top_r(order, world.held_answers[q])))
    return out


def cases(world: World) -> list:
    names = tuple(f"f{j}" for j in range(world.n_files))
    return [QuestionCase(q, world.held[q][0], "change", "C1", 1, 1.0, world.held_answers[q], names)
            for q in sorted(world.held)]


def shuffle_test(world: World, *, seed: int):
    """-> (true-answers reading, shuffled-answers reading, the chance levels, the verdict of the shuffled model, the
    verdict of the model trained on the true answers)."""
    repo_of = {q: world.train[q][0] for q in world.train}
    shuffled = shuffle_answers(world.train_answers, repo_of, seed=seed)
    hist_repo = {q: world.history[q][0] for q in world.history}
    popularity = answer_counts(world.history_answers, hist_repo)
    levels = chance_levels(cases(world), popularity, world.design, stratum_order=STRATA)
    read = {}
    for name, ans in (("true", world.train_answers), ("shuffled", shuffled)):
        M = train_ranker(world, ans, seed=seed)
        read[name] = reading(observations(world, M), world.design, stratum_order=STRATA)
    return read["true"], read["shuffled"], levels, shuffle_verdict(read["shuffled"], levels), shuffle_verdict(
        read["true"], levels), shuffled
