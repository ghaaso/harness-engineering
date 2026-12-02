"""The merge's rows (plan row C17; spec M2 point 1).

A question's rows are its candidate files, the union of the channels' outputs. Per channel: the file's rank, its
score over the question's best, its z-score among the question's candidates, a flag where the channel did not return
it; plus the kind of question (categorical, as in ltr.py). The label is 1 for a right file (M8: the rankable right
files; those no channel returned are kept in `right`, they are misses of every list).

Never a negative (M13 point 1, M8 point 1; the review's B1): a table is made with the question's never-negative set, a
required argument, as mb-ROWS's guard gives it (`Guard.files` of the question's group: its right files, its own files
from the patch, its incidental rows' files, and on the training group the files changed soon after with a right file).
A file of that set that is not right is neither a positive nor a negative in training: the fit leaves its row out
(`fit.training_rows`). At use nothing is guarded (M13 point 6): every candidate is ranked and cut.

A channel reaches the merge as {file: score} of the files it returned for the question (E: `e_file_scores`; L and S:
a file's best span, `file_scores`; H and P: their file weights; G: given by the caller, mb-CHAN gives G no score:
handed back). Over the files a channel returned:
- rank: 1 for the best; equal scores share the lowest rank of their group (ltr.py `derive`, method 'min');
- score over the best: the score over the largest score the channel gave the question; 0 when that largest is not
  above zero (ltr.py `derive`; handed back for channels whose scores can be negative);
- z-score: (score - mean) / standard deviation, population form; 0 when every returned file has the same score
  (handed back);
- a file the channel did not return: rank, share and z-score do not exist (NaN, which LightGBM reads as missing) and
  its flag is 1 (M1: a value that does not exist sets its own flag, never 0).
"""
from __future__ import annotations

import dataclasses
import math
from typing import Mapping

import numpy as np

CHANNELS = ("E", "L", "S", "H", "G", "P")    # PD 110-115: exact names, words, meaning, joint changes, links, past changes
KINDS = ("change", "issue", "error")          # the contract's kinds of question
PER_CHANNEL = ("rank", "over_best", "z", "not_returned")


class MergeError(ValueError):
    """A missing or malformed input of the merge (no silent fallback)."""


@dataclasses.dataclass(frozen=True)
class MergeTable:
    question_id: str
    kind: str
    channels: tuple
    candidates: tuple      # path order
    X: np.ndarray          # columns of `column_names(channels)`
    right: frozenset       # every rankable right file of the question
    never_negative: frozenset  # files never a negative in training (M13 point 1): mb-ROWS `Guard.files`


def column_names(channels) -> list:
    return [f"{c}.{p}" for c in channels for p in PER_CHANNEL] + ["kind"]


def check_channels(channels) -> tuple:
    channels = tuple(channels)
    if not channels or len(set(channels)) != len(channels) or set(channels) - set(CHANNELS):
        raise MergeError(f"channels must be distinct names of {CHANNELS}, got {channels}")
    return channels


def channel_columns(scores: Mapping[str, float], candidates) -> np.ndarray:
    """(n, 4): rank, score over the best, z-score, not-returned flag, for the candidates in order."""
    for f, s in scores.items():
        if isinstance(s, bool) or not isinstance(s, (int, float)) or not math.isfinite(s):
            raise MergeError(f"{f}: a channel score must be a finite number, got {s!r}")
    out = np.full((len(candidates), 4), np.nan)
    out[:, 3] = 1.0
    if not scores:
        return out
    vals = np.array(list(scores.values()), dtype=np.float64)
    best, mean, sd = vals.max(), vals.mean(), vals.std()
    asc = np.sort(vals)
    for i, f in enumerate(candidates):
        if f in scores:
            s = float(scores[f])
            above = len(asc) - int(np.searchsorted(asc, s, side="right"))     # files the channel scored higher
            out[i] = (1 + above, s / best if best > 0 else 0.0, (s - mean) / sd if sd > 0 else 0.0, 0.0)
    return out


def merge_table(question_id: str, kind: str, channel_scores: Mapping[str, Mapping[str, float]], channels,
                right, never_negative) -> MergeTable:
    """`channel_scores`: {channel: {file: score}} with every channel of `channels` (others are not read);
    `never_negative`: the question's files that are never a negative (mb-ROWS `Guard.files`), required."""
    channels = check_channels(channels)
    if kind not in KINDS:
        raise MergeError(f"{question_id}: kind {kind!r} is not one of {KINDS}")
    nn = None if never_negative is None or isinstance(never_negative, (str, bytes)) else frozenset(never_negative)
    if nn is None or not all(isinstance(f, str) for f in nn):
        raise MergeError(f"{question_id}: never_negative must be the question's set of file paths that are never a "
                         f"negative (M13 point 1; mb-ROWS Guard.files), got {never_negative!r}")
    missing = [c for c in channels if c not in channel_scores]
    if missing:
        raise MergeError(f"{question_id}: no output handed in for channel(s) {missing} (an empty map says none)")
    candidates = tuple(sorted(set().union(*(channel_scores[c].keys() for c in channels))))
    cols = [channel_columns(channel_scores[c], candidates) for c in channels]
    kind_col = np.full((len(candidates), 1), float(KINDS.index(kind)))
    X = np.hstack(cols + [kind_col]) if candidates else np.zeros((0, 4 * len(channels) + 1))
    return MergeTable(question_id, kind, channels, candidates, X, frozenset(right), nn)
