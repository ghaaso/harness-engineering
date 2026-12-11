"""Stable span ids and hashes of one file, as maps.refresh.span_ids gives them (the order is per file, so one file is enough)."""
from collections import defaultdict
from maps.core import PARSE
from filefind.stores import build as _b


def file_spans(path, text):
    pf = _b.parse_file(path, text, PARSE)
    seen, out = defaultdict(int), {}
    for s in sorted(pf.spans, key=lambda s: (s.kind, s.symbol is not None, s.symbol or "", s.start_line, s.id)):
        key = f"{path}#{s.kind}:{s.symbol}"
        k = seen[key]; seen[key] += 1
        out[key if k == 0 else f"{key}~{k}"] = s.content_hash
    return out
