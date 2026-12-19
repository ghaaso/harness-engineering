"""The gate a place boundary files through, by arm (piece 2.3b, unit ct-place-store):

    gate = make_gate("tested" | "latest", journal, scrubber)
    v = gate.file(Claim(...), maps=(commit_map, worktree_map))

"tested": 2.2a's EntryGate. "latest": latest.LatestGate. Both are wrapped in the owner guard: a session's entry that
names an owner-settled entry in `supersedes` is refused at entry, nothing written (the plan's rule: only the owner's
word moves a ruling; "differs, both stand" is allowed). The witness calls are the shared Gate's.
"""
from __future__ import annotations

from .gate import EntryGate
from .gate_iface import Gate, Verdict
from .latest import LatestGate, owner_settled

ARMS = ("tested", "latest")


class OwnerGuard(Gate):
    def __init__(self, inner):
        super().__init__(inner.journal, inner.scrub)
        self.inner = inner

    def file(self, claim, maps=()) -> Verdict:
        for x in claim.supersedes:
            try:
                held = owner_settled(self.journal, x)
            except KeyError:
                continue                     # not held: the gate's own test names it
            if held:
                return Verdict("refused", reasons=(("witness", f"{x} is settled by the owner's word; only the owner "
                                                               "moves it (file with differs to put both on record)"),))
        return self.inner.file(claim, maps)

    def lens(self, *a, **k) -> Verdict:
        return self.inner.lens(*a, **k)

    def against(self, *a, **k) -> Verdict:
        return self.inner.against(*a, **k)


def make_gate(arm, journal, scrubber) -> OwnerGuard:
    if arm not in ARMS:
        raise ValueError(f"arm is one of {ARMS}, not {arm!r}")
    return OwnerGuard((EntryGate if arm == "tested" else LatestGate)(journal, scrubber))
