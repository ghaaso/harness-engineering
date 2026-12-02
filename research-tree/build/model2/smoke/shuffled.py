"""The retriever's examples with their answers shuffled (spec M15 point 5, the retriever's run on the card).

Example i keeps its question (its question ids, its guard, its base commit) and takes the right span, the drawn wrong
spans and their probabilities of example `perm[i]`: the answers move between the questions of the repository, the
questions stay. `perm` comes from the evaluation package's `shuffle_answers` (a uniform permutation per repository); it
is the caller's (card_run.py). Nothing else of mb-RETR's data class changes: the corrections and masks are built by its
own collator from this object, as for the true answers."""
from __future__ import annotations

import dataclasses

from filefind.retriever.data import RetrieverData, RetrieverError


class ShuffledRetrieverData(RetrieverData):
    def __init__(self, base: RetrieverData, perm):
        perm = [int(p) for p in perm]
        if sorted(perm) != list(range(len(base))) and not all(0 <= p < len(base) for p in perm):
            raise RetrieverError("perm must name examples of the data")
        if len(perm) != len(base):
            raise RetrieverError("perm needs one entry per example")
        self.count_key, self.shards, self.guarded = base.count_key, base.shards, base.guarded
        self.base, self.perm = base, perm
        self.examples = [dataclasses.replace(e, positive=base.examples[perm[i]].positive,
                                             positive_file=base.examples[perm[i]].positive_file)
                         for i, e in enumerate(base.examples)]

    def tokens(self, i: int, pad_id: int) -> tuple:
        q, _, _, _ = self.base.tokens(i, pad_id)
        _, p, negs, logp = self.base.tokens(self.perm[i], pad_id)
        return q, p, negs, logp
