"""Pre-tokenized shards held as arrays on disk and read memory-mapped (C51; CP 229-231; G 6.3).

A shard set is one directory: one ``<field>.npy`` per field, all with the same first dimension (the examples), and a
``meta.json`` naming each field's dtype and shape. Reading maps the files (``np.load(mmap_mode='r')``): no Python list
per example, so loader workers do not copy the parent's objects (G 6.3). Sequences are padded to a fixed length given by
the caller; a sequence longer than that length raises (the few lengths are not fixed by the designs: NOTES.md).

No silent fallback: a missing field, a shape or dtype that differs from meta.json, or an unequal example count raises.
"""
from __future__ import annotations

import json
import os
from pathlib import Path

import numpy as np
import torch
from torch.utils.data import DataLoader, Dataset, Sampler

META = 'meta.json'
FORMAT = 'model2-shards-1'


def pad_to(seqs, length: int, pad_id: int, dtype=np.int32):
    """Pad integer sequences to one fixed length. Returns (array [n, length], lengths [n]).

    A sequence longer than ``length`` raises: truncation would change an input, which the builder may not decide.
    """
    if length <= 0:
        raise ValueError(f'length must be positive, got {length}')
    out = np.full((len(seqs), length), pad_id, dtype=dtype)
    lens = np.zeros(len(seqs), dtype=np.int32)
    for i, s in enumerate(seqs):
        if len(s) > length:
            raise ValueError(f'sequence {i} has {len(s)} tokens, longer than the fixed length {length}')
        out[i, :len(s)] = s
        lens[i] = len(s)
    return out, lens


def _atomic_write_bytes(path: Path, write) -> None:
    tmp = path.with_name(path.name + '.tmp')
    with open(tmp, 'wb') as f:
        write(f)
        f.flush()
        os.fsync(f.fileno())
    os.replace(tmp, path)


def write_shards(directory, fields: dict, extra_meta: dict | None = None) -> Path:
    """Write one shard set. ``fields`` maps a name to an array whose first dimension is the example count."""
    if not fields:
        raise ValueError('no fields to write')
    d = Path(directory)
    d.mkdir(parents=True, exist_ok=True)
    n = None
    meta_fields = {}
    for name, arr in fields.items():
        if not name.isidentifier():
            raise ValueError(f'field name {name!r} is not an identifier')
        a = np.asarray(arr)
        if a.dtype == object:
            raise TypeError(f'field {name!r} holds Python objects; shards hold numeric arrays only')
        if a.ndim == 0:
            raise ValueError(f'field {name!r} has no example dimension')
        if n is None:
            n = a.shape[0]
        elif a.shape[0] != n:
            raise ValueError(f'field {name!r} has {a.shape[0]} examples, the others {n}')
        a = np.ascontiguousarray(a)
        _atomic_write_bytes(d / f'{name}.npy', lambda f, a=a: np.save(f, a, allow_pickle=False))
        meta_fields[name] = {'dtype': a.dtype.str, 'shape': list(a.shape)}
    meta = {'format': FORMAT, 'n': int(n), 'fields': meta_fields, 'extra': extra_meta or {}}
    _atomic_write_bytes(d / META, lambda f: f.write(json.dumps(meta, indent=1, sort_keys=True).encode()))
    return d


class ShardSet:
    """A shard set opened memory-mapped. ``arrays[name]`` is an ``np.memmap``; nothing is read until indexed."""

    def __init__(self, directory):
        self.dir = Path(directory)
        meta_path = self.dir / META
        if not meta_path.is_file():
            raise FileNotFoundError(f'no {META} in {self.dir}')
        self.meta = json.loads(meta_path.read_text())
        if self.meta.get('format') != FORMAT:
            raise ValueError(f'{meta_path}: format {self.meta.get("format")!r}, expected {FORMAT!r}')
        self.n = int(self.meta['n'])
        self.arrays = {}
        for name, spec in self.meta['fields'].items():
            p = self.dir / f'{name}.npy'
            if not p.is_file():
                raise FileNotFoundError(f'field {name!r} listed in {META} but {p} is missing')
            a = np.load(p, mmap_mode='r', allow_pickle=False)
            if a.dtype.str != spec['dtype'] or list(a.shape) != spec['shape']:
                raise ValueError(f'{p}: dtype {a.dtype.str} shape {list(a.shape)}, {META} says '
                                 f'{spec["dtype"]} {spec["shape"]}')
            if a.shape[0] != self.n:
                raise ValueError(f'{p}: {a.shape[0]} examples, {META} says {self.n}')
            self.arrays[name] = a

    def __len__(self):
        return self.n

    def rows(self, indices) -> dict:
        """Copy the rows ``indices`` of every field into fresh arrays (in the order given)."""
        idx = np.asarray(indices, dtype=np.int64)
        if idx.ndim != 1:
            raise ValueError('indices must be one-dimensional')
        if idx.size and (idx.min() < 0 or idx.max() >= self.n):
            raise IndexError(f'index out of range for {self.n} examples')
        return {name: np.array(a[idx]) for name, a in self.arrays.items()}


class ShardDataset(Dataset):
    """Map-style dataset over a shard set; fetches a whole micro-batch at once (``__getitems__``).

    The maps are opened lazily in each process, so a loader worker opens its own maps instead of inheriting the parent's.
    """

    def __init__(self, directory):
        self.directory = str(directory)
        self._set = None
        self._n = len(ShardSet(self.directory))

    def _shards(self) -> ShardSet:
        if self._set is None:
            self._set = ShardSet(self.directory)
        return self._set

    def __len__(self):
        return self._n

    def __getitem__(self, i):
        return self.__getitems__([i])

    def __getitems__(self, indices):
        rows = self._shards().rows(indices)
        batch = {k: torch.from_numpy(v) for k, v in rows.items()}
        batch['index'] = torch.as_tensor(np.asarray(indices, dtype=np.int64))
        return batch

    def __getstate__(self):
        return {'directory': self.directory, '_set': None, '_n': self._n}


def _batch_passthrough(b):
    return b


class StreamBatchSampler(Sampler):
    """Yields micro-batches (lists of indices) from a deterministic order, starting at a position.

    ``order(epoch)`` returns the epoch's micro-batches; the stream runs epoch after epoch without end, so a global
    batch may span an epoch boundary and no example is dropped. ``start=(epoch, k)`` starts at the k-th micro-batch of
    that epoch: a resumed run reads exactly what the unbroken run would have read next.
    """

    def __init__(self, order, start=(0, 0)):
        self.order = order
        self.start = (int(start[0]), int(start[1]))

    def positions(self):
        epoch, k = self.start
        while True:
            mbs = self.order(epoch)
            if not mbs:
                raise ValueError(f'order({epoch}) gave no micro-batches')
            if k > len(mbs):
                raise ValueError(f'start micro-batch {k} beyond the {len(mbs)} of epoch {epoch}')
            for j in range(k, len(mbs)):
                yield epoch, j, list(mbs[j])
            epoch, k = epoch + 1, 0

    def __iter__(self):
        for _, _, mb in self.positions():
            yield mb

    def __len__(self):  # an endless stream
        raise TypeError('the stream has no length')


def permutation_order(n: int, micro_batch: int, seed: int):
    """The default order: a seeded permutation per epoch, cut into micro-batches; the last one may be shorter."""
    if n <= 0 or micro_batch <= 0:
        raise ValueError('n and micro_batch must be positive')

    def order(epoch: int):
        g = torch.Generator()
        g.manual_seed(int(seed) * 1_000_003 + int(epoch))
        perm = torch.randperm(n, generator=g).tolist()
        return [perm[i:i + micro_batch] for i in range(0, n, micro_batch)]

    return order


def make_loader(dataset: Dataset, sampler: StreamBatchSampler, *, num_workers: int, pin_memory: bool,
                prefetch_factor: int | None = None, generator: torch.Generator | None = None) -> DataLoader:
    """A loader over the stream: persistent workers (CP 229-231 names two per main job) and pinned memory on a card."""
    kw = {}
    if num_workers > 0:
        kw['persistent_workers'] = True
        if prefetch_factor is not None:
            kw['prefetch_factor'] = prefetch_factor
    return DataLoader(dataset, batch_sampler=sampler, num_workers=num_workers, pin_memory=pin_memory,
                      collate_fn=_batch_passthrough, generator=generator, **kw)
