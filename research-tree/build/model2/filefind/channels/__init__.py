"""The six candidate channels of the file-finding pipeline (plan rows C11 to C16): E exact names, L words, S meaning,
H joint changes, G links, P similar past changes. Each is a pure function of a store (filefind.stores), a question record
(filefind.question) and, for S and P, vectors the caller hands in (the encoder is a later unit)."""
from .common import RRF_K, TOP, SpanHit, channel_ranks, file_scores, rrf, top_files
from .e import EHit, channel_e, e_file_scores
from .g import LinkHit, channel_g
from .h import channel_h
from .l import channel_l
from .p import EARLIER_EVENTS, bm25_scores, channel_p, cosine_scores
from .s import channel_s

__all__ = ["RRF_K", "TOP", "SpanHit", "channel_ranks", "file_scores", "rrf", "top_files", "EHit", "channel_e",
           "e_file_scores", "LinkHit", "channel_g", "channel_h", "channel_l", "EARLIER_EVENTS", "bm25_scores",
           "channel_p", "cosine_scores", "channel_s"]
