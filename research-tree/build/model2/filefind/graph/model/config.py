"""The hybrid's settings, its relations and its switches (spec M11 points 1 to 5, M3, M7; plan rows C35 to C43).

What the specification fixes is a constant here. What the designs and the specification leave open is a required
field of `Dims`, with no default, so no value is chosen in this unit (NOTES.md, "Handed back"). The defaults of
`Switches` are the hybrid as M11 writes it; an arm or model B turns exactly one of them (M7, M3).
"""
from __future__ import annotations

import dataclasses

from filefind.stores.links import DIRECTED   # M1: five kinds of code link, each read in both directions (ten)

START_KINDS = ("change", "named", "trace")     # M1's start kinds (mb-GCOL `columns.view.START_KINDS`)
QUESTION_KINDS = ("change", "issue", "error")  # the kinds of question the offset knows (`columns.table.offset`)

# M11 point 2: "There are 19 relations among the tokens: question to file and back for each of the three start kinds
# (6); the five kinds of code link, each with its reverse (10); folder sibling (1); commit to file and back (2)."
# A relation r of token i sums over the tokens j of the edges (j -> i, r): `import_out` of a file holds the files it
# imports (stores: src imports dst), `import_in` the files that import it.
LINK_RELATIONS = tuple(DIRECTED) + ("folder_sibling",)
RELATIONS = (tuple(f"question_to_file.{k}" for k in START_KINDS)
             + tuple(f"file_to_question.{k}" for k in START_KINDS)
             + tuple(DIRECTED)
             + ("folder_sibling", "commit_to_file", "file_to_commit"))
GATED = "commit_to_file"   # M11 point 2: "On a commit-to-file link the message is multiplied by the gate"
MERGED = "link"            # the arm "kinds merged": one relation for all link kinds (M7)

# Which tokens a relation joins, (sender, receiver): q question, f file, c commit.
ROLES = {**{f"question_to_file.{k}": ("q", "f") for k in START_KINDS},
         **{f"file_to_question.{k}": ("f", "q") for k in START_KINDS},
         **{r: ("f", "f") for r in LINK_RELATIONS},
         "commit_to_file": ("c", "f"), "file_to_commit": ("f", "c")}

MAX_FILES = 200                              # M11 point 1: the linear stage's top 200 (all files if fewer)
MAX_COMMITS = 99                             # M11 point 1 (`rows.timecut.MAX_COMMIT_TOKENS`)
MAX_TOKENS = 1 + MAX_FILES + MAX_COMMITS     # M11 point 5: whole questions padded to 300 tokens (GTH 36-39)
HEAD_WIDTH = 64                              # M11 point 2: heads of width 64 at both sizes
N_BASES = 8                                  # M11 point 2: each relation's matrix a mix of 8 shared matrices
GATE_RANK = 8                                # M11 point 2: W of rank 8
SMALL_FORM = (3, 256)                        # M11 point 2: three layers at width 256 (CP 109-110)
BIG_FORM = (6, 512)                          # M11 point 2: "the big form: six at 512" (CP 110)
ACTIVATIONS = ("gelu", "relu")


class ModelError(ValueError):
    """A missing or malformed input or setting: raised, never filled in (OVERRIDES point 7)."""


@dataclasses.dataclass(frozen=True)
class Switches:
    """The hybrid is all defaults. Each card arm of M7 turns one field; model B (M3) turns `candidate_attention`."""
    marks: bool = True                # off: "start marks and start weights set to zero"
    exact_columns: bool = True        # off: "the map from the columns into the token removed"
    gate: bool = True                 # off: "every gate fixed at 1"
    kinds_merged: bool = False        # on: "one relation for all link kinds, the kind as a feature"
    bias: bool = True                 # off: "attention by content only"
    candidate_attention: bool = True  # off: model B, no attention (content or bias) between two candidate files


@dataclasses.dataclass(frozen=True)
class Dims:
    """Open in the designs and the specification; every field is required (NOTES.md, "Handed back")."""
    enc_dim: int       # the base encoder's vector (question, best span, skeleton span, commit message): not named yet
    n_columns: int     # a file's row of exact columns as the hybrid reads it (what an 8-bit code stands for: open)
    commit_dim: int    # a commit's size and ages "in M1's forms": how many numbers is not stated
    pair_dim: int      # the bias's pair features (link kinds both ways, joint-change sums, distance, start kinds, offset)
    sum_hidden: int    # "a small network" after the typed sum: its hidden width is not stated
    bias_hidden: int   # "a small network of the pair's exact relation": its hidden width is not stated
    activation: str    # the small networks' nonlinearity: not stated

    def __post_init__(self):
        for f in dataclasses.fields(self):
            v = getattr(self, f.name)
            if f.name == "activation":
                if v not in ACTIVATIONS:
                    raise ModelError(f"activation {v!r} is not one of {ACTIVATIONS}")
            elif not isinstance(v, int) or isinstance(v, bool) or v < 1:
                raise ModelError(f"{f.name} must be a positive integer, not {v!r}")


@dataclasses.dataclass(frozen=True)
class HybridConfig:
    dims: Dims
    layers: int
    width: int
    switches: Switches = Switches()

    def __post_init__(self):
        if not isinstance(self.dims, Dims):
            raise ModelError("dims must be a Dims")
        if not isinstance(self.layers, int) or self.layers < 1:
            raise ModelError(f"layers must be a positive integer, not {self.layers!r}")
        if not isinstance(self.width, int) or self.width < HEAD_WIDTH or self.width % HEAD_WIDTH:
            raise ModelError(f"width {self.width!r} is not a positive multiple of the head width {HEAD_WIDTH}")

    @property
    def heads(self) -> int:
        return self.width // HEAD_WIDTH

    @property
    def relations(self) -> tuple:
        return relations_of(self.switches)


def relations_of(switches: Switches) -> tuple:
    """The relations the typed sum keeps a matrix for: the 19, or with the link kinds merged the 8 others plus one."""
    if not switches.kinds_merged:
        return RELATIONS
    out = []
    for r in RELATIONS:
        if r in LINK_RELATIONS:
            if MERGED not in out:
                out.append(MERGED)
        else:
            out.append(r)
    return tuple(out)
