"""The journal over the home's file (piece 2.1, unit ct-journal): KS 3.1's journal and index in journal_iface's form.

    j = JournalStore(home_for(root), create=True)    # <home>/journal.jsonl
    eid = j.file(...); j.record(...); j.get(eid)      # as FakeJournal (journal_iface.Journal)

One line per record: its canonical JSON with `prev` (the rid of the line before, '' for the first) and `rid` (sha256 of
the line's canonical JSON without `rid`). A record is appended under an exclusive lock on the file, after the fold is
brought up to date under that lock, in one write, then fsynced; no line is ever rewritten. Reading checks every line's
rid and its chain, then folds it; a journal with a bad line is refused whole, never half read. A last line without its
newline is a writer that died mid-write: it is not read, and the next append cuts it off first.
"""
from __future__ import annotations

import fcntl
import hashlib
import json
import os
from pathlib import Path

from .home import check_home
from .journal_iface import Fold, Journal, canonical
from .jsonl import StoreError

NAME = "journal.jsonl"


def _rid(rec) -> str:
    return hashlib.sha256(canonical(rec).encode()).hexdigest()


class JournalStore(Journal):
    """The store at a home (store.home: checked to lie outside every work tree). create: make the home and an empty
    journal if missing; without it a missing journal raises, so a wrong path never opens an empty store (KS-F1)."""

    def __init__(self, home, create=False):
        self.home = check_home(home)
        self.path = self.home / NAME
        if create:
            self.home.mkdir(parents=True, exist_ok=True)
            os.close(os.open(self.path, os.O_WRONLY | os.O_CREAT | os.O_APPEND, 0o644))
        if not self.path.is_file():
            raise FileNotFoundError(f"no journal at {self.path} (JournalStore(home, create=True) makes one)")
        from .setpoints import fold_args
        self._sp = fold_args(self.home / "upkeep")                  # 3a.2: the store's set points, moved between jobs
        self._f, self._off, self._last, self._n = Fold(**self._sp), 0, "", 0   # fold; bytes, rid and lines read

    @classmethod
    def load(cls, path):
        """The hook's loader (Config.store_loader 'store.journal:JournalStore.load'): `path` is the journal file."""
        p = Path(path)
        if p.name != NAME:
            raise StoreError(f"a journal file is named {NAME}, not {p.name}")
        return cls(p.parent)

    def _fold(self) -> Fold:
        """The fold of every complete line, reading only the bytes appended since the last read (the freshness check)."""
        size = os.stat(self.path).st_size
        if size < self._off:
            raise StoreError(f"{self.path} shrank from {self._off} to {size} bytes: records were removed")
        if size == self._off:
            return self._f
        with open(self.path, "rb") as f:
            f.seek(self._off)
            data = f.read(size - self._off)
        done = data[:data.rfind(b"\n") + 1]            # complete lines only; a torn tail stays unread
        for raw in done.split(b"\n")[:-1]:
            try:
                r = json.loads(raw)
                rid, prev = r.pop("rid"), r.pop("prev")
                if rid != _rid({**r, "prev": prev}) or prev != self._last:
                    raise StoreError("its rid or its link to the line before does not hold (edited, removed or moved)")
                self._f.apply(r)
            except (ValueError, KeyError, TypeError, AttributeError) as x:   # StoreError is a ValueError
                raise StoreError(f"{self.path} line {self._n + 1}: {x}") from None
            self._last, self._off, self._n = rid, self._off + len(raw) + 1, self._n + 1
        return self._f

    def _append(self, rec) -> None:
        fd = os.open(self.path, os.O_WRONLY | os.O_APPEND)
        try:
            fcntl.flock(fd, fcntl.LOCK_EX)
            fold = self._fold()                           # up to date under the lock: every writer chains on the last
            if os.fstat(fd).st_size > self._off:
                os.ftruncate(fd, self._off)               # a dead writer's half line, never acknowledged
            line = {**rec, "prev": self._last}
            rid = _rid(line)
            data = (canonical({**line, "rid": rid}) + "\n").encode()
            fold.apply(rec)                               # refuses before anything is written
            try:
                if os.write(fd, data) != len(data):
                    raise OSError("short write")
                os.fsync(fd)
            except BaseException:
                os.ftruncate(fd, self._off)               # none of this record stays; the fold is read again
                self._f, self._off, self._last, self._n = Fold(**self._sp), 0, "", 0
                raise
            self._off, self._last, self._n = self._off + len(data), rid, self._n + 1
        finally:
            os.close(fd)                                  # closing the file releases the lock
