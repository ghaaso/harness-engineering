"""Memory-mapped shards and their loaders read back what was written (C51; CP 229-231; G 6.3)."""
import json

import numpy as np
import pytest
import torch
from hypothesis import given, settings, strategies as st

from filefind.train.shards import (ShardDataset, ShardSet, StreamBatchSampler, make_loader, pad_to,
                                   permutation_order, write_shards)


def fields(n=23):
    g = np.random.default_rng(5)
    tok, _ = pad_to([list(range(1, 1 + (i % 7))) for i in range(n)], 8, 0)
    return {'tokens': tok, 'label': g.integers(0, 2, size=n).astype(np.int8),
            'weight': g.uniform(size=n).astype(np.float32), 'vec': g.normal(size=(n, 3, 2)).astype(np.float16)}


def test_pad_to_hand_worked():
    # [5, 6] and [7] to length 4 with pad 0: rows [5 6 0 0] and [7 0 0 0], lengths 2 and 1.
    a, lens = pad_to([[5, 6], [7]], 4, 0)
    assert a.tolist() == [[5, 6, 0, 0], [7, 0, 0, 0]] and lens.tolist() == [2, 1]
    with pytest.raises(ValueError, match='longer than the fixed length'):
        pad_to([[1, 2, 3]], 2, 0)


def test_written_shards_read_back_memory_mapped(tmp_path):
    f = fields()
    write_shards(tmp_path, f, extra_meta={'job': 'toy'})
    s = ShardSet(tmp_path)
    assert len(s) == 23 and s.meta['extra'] == {'job': 'toy'}
    for k, v in f.items():
        assert isinstance(s.arrays[k], np.memmap)
        assert s.arrays[k].dtype == v.dtype and s.arrays[k].shape == v.shape
        assert np.array_equal(np.asarray(s.arrays[k]), v)
    got = s.rows([4, 0, 22])
    for k, v in f.items():
        assert np.array_equal(got[k], v[[4, 0, 22]])


def test_bad_shards_raise(tmp_path):
    with pytest.raises(ValueError, match='examples'):
        write_shards(tmp_path / 'a', {'x': np.zeros(3), 'y': np.zeros(4)})
    with pytest.raises(TypeError):
        write_shards(tmp_path / 'b', {'x': np.array([[1], [1, 2]], dtype=object)})
    write_shards(tmp_path / 'c', {'x': np.zeros((3, 2), np.float32)})
    meta = json.loads((tmp_path / 'c' / 'meta.json').read_text())
    meta['fields']['x']['dtype'] = '<f8'
    (tmp_path / 'c' / 'meta.json').write_text(json.dumps(meta))
    with pytest.raises(ValueError, match='meta.json says'):
        ShardSet(tmp_path / 'c')
    write_shards(tmp_path / 'd', {'x': np.zeros(3), 'y': np.zeros(3)})
    (tmp_path / 'd' / 'y.npy').unlink()
    with pytest.raises(FileNotFoundError):
        ShardSet(tmp_path / 'd')
    write_shards(tmp_path / 'e', {'x': np.zeros(3)})
    with pytest.raises(IndexError):
        ShardSet(tmp_path / 'e').rows([3])


def test_permutation_order_covers_every_example_once_per_epoch():
    order = permutation_order(23, 5, seed=1)
    for e in range(3):
        mbs = order(e)
        assert [len(m) for m in mbs] == [5, 5, 5, 5, 3]  # 23 = 4 x 5 + 3: the short one is kept, nothing dropped
        assert sorted(i for m in mbs for i in m) == list(range(23))
    assert order(0) != order(1) and order(0) == permutation_order(23, 5, seed=1)(0)


def test_loader_with_two_persistent_workers_delivers_the_stream_rows(tmp_path):
    f = fields()
    write_shards(tmp_path, f)
    order = permutation_order(23, 4, seed=2)
    sampler = StreamBatchSampler(order)
    loader = make_loader(ShardDataset(tmp_path), sampler, num_workers=2, pin_memory=False)
    assert loader.persistent_workers and loader.num_workers == 2
    expected = [p[2] for _, p in zip(range(15), sampler.positions())]  # 15 micro-batches: 6 an epoch, 2.5 epochs
    it = iter(loader)
    for mb in expected:
        b = next(it)
        assert b['index'].tolist() == mb
        for k, v in f.items():
            assert torch.equal(b[k], torch.from_numpy(v[mb])), k
    del it, loader


@settings(max_examples=30, deadline=None)
@given(st.integers(0, 4), st.integers(0, 6))
def test_a_stream_started_at_a_position_is_the_tail_of_the_unbroken_stream(epoch, k):
    """Property: starting at (epoch, k) yields exactly what the stream from (0, 0) yields after its first
    epoch * 6 + k micro-batches (23 examples in micro-batches of 4: 6 an epoch, the last of 3)."""
    order = permutation_order(23, 4, seed=9)
    whole = StreamBatchSampler(order).positions()
    skip = epoch * 6 + k
    full = [p for _, p in zip(range(skip + 10), whole)][skip:]
    tail = [p for _, p in zip(range(10), StreamBatchSampler(order, start=(epoch, k)).positions())]
    assert tail == full
