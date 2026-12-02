"""With every candidate-to-candidate attention weight forced to zero, the hybrid's scores equal model B's (spec M3:
"a candidate-file token attends to itself, to the question token and to the commit tokens, and not to any other
candidate file; question and commit tokens attend to all tokens"; everything else is the hybrid's).

Breaks caught: model B's switch masking more than that (a file's own token, the question, the commits, or the
question's and commits' view of the files) or less; the switch also changing anything else (the bias, the typed
sums, a parameter, a size); a mask that follows slot numbers instead of the files.
"""
import torch

import toy
from filefind.graph.model.config import Switches
from filefind.graph.model.layers import attention_allowed

# The toy padded to 4 file slots and 3 commit slots: tokens q(0) A(1) B(2) C(3) pad(4) c1(5) c2(6) pad(7).
# Row = query, column = key; 1 = allowed. Padded keys (4, 7) are never allowed.
HYBRID = ["11110110"] * 8
MODEL_B = ["11110110",   # question: every real token
           "11000110",   # A: question, itself, c1, c2; not B, not C
           "10100110",   # B: question, itself, c1, c2
           "10010110",   # C: question, itself, c1, c2
           "10000110",   # the padded file slot: question, c1, c2 (itself is padding)
           "11110110",   # c1: every real token
           "11110110",   # c2
           "11110110"]   # the padded commit slot
CANDIDATES = (1, 2, 3)


def _literal(rows):
    return torch.tensor([[c == "1" for c in r] for r in rows])


def _batch():
    return toy.batch(toy.toy(), max_files=4, max_commits=3)


def test_the_two_masks_as_written():
    b = _batch()
    assert torch.equal(attention_allowed(b["file_mask"], b["commit_mask"], True)[0], _literal(HYBRID))
    assert torch.equal(attention_allowed(b["file_mask"], b["commit_mask"], False)[0], _literal(MODEL_B))


def _force_candidate_pairs_to_zero(m):
    """Before every softmax, the logit of every pair of two different candidate files is set to -inf, so its
    weight is exactly 0 and the rest of the row is renormalised."""
    def pre(mod, args):
        logits, allowed = args
        logits = logits.clone()
        for i in CANDIDATES:
            for j in CANDIDATES:
                if i != j:
                    logits[..., i, j] = float("-inf")
        return logits, allowed
    return [layer.attn.softmax.register_forward_pre_hook(pre) for layer in m.layers]


def _weights(m, b):
    got = []
    hooks = [layer.attn.softmax.register_forward_hook(lambda mod, a, out: got.append(out.detach().clone()))
             for layer in m.layers]
    m(b)
    for h in hooks:
        h.remove()
    return got


def test_masked_hybrid_equals_model_b():
    hybrid = toy.model(Switches(), seed=4)
    model_b = toy.model(Switches(candidate_attention=False), seed=99)
    assert toy.copy_shared(hybrid, model_b) == []       # the same parameters, name for name and shape for shape
    b = _batch()
    free = hybrid(b)[0, :3]
    hooks = _force_candidate_pairs_to_zero(hybrid)
    forced = hybrid(b)[0, :3]
    for h in hooks:
        h.remove()
    got_b = model_b(b)[0, :3]
    torch.testing.assert_close(forced, got_b, rtol=1e-12, atol=1e-12)
    assert not torch.allclose(free, got_b, rtol=1e-6, atol=1e-6)   # on the toy the candidates' attention matters


def test_model_b_weights_are_zero_exactly_on_candidate_pairs():
    model_b = toy.model(Switches(candidate_attention=False), seed=4)
    for w in _weights(model_b, _batch()):              # one [B, heads, T, T] per layer
        w = w[0]
        allowed = _literal(MODEL_B)
        assert torch.all(w[:, ~allowed] == 0)
        assert torch.all(w[:, allowed] > 0)            # every pair model B keeps is still attended
        for i in CANDIDATES:
            for j in CANDIDATES:
                if i != j:
                    assert torch.all(w[:, i, j] == 0)
