"""The inputs of one question, as rows that can be compared byte for byte (spec M15 point 4; DC 278-279).

M15 point 4: "the stores' rows (spans, word index, change facts, links), the text handed to the encoder for every span
and commit, each fixture question's record and its row of exact columns are byte-equal after sorting between the cut
clone and the full clone. Vectors are not compared; they follow from the text."

What exists at this unit's landing, and is therefore in the rows here:
- `question`: the question's record as handed over (QuestionInput);
- `file`: every entry of the tree the question sees (path, mode, blob id, binary, bytes as text or hex);
- `parsed` / `span` / `import` / `ref`: the parser's output for every text file (filefind.parse, mb-PARSE);
- `commit` and `touch`: the facts the change-facts store is built from (PD P2: commits; touches with added, removed);
- `encoder_text`: the text of every span (its content) and of every commit (its message), as the parser and git give
  them. A prefix or template the encoder unit adds is applied after this point, to equal rows.
The word index, the link edges and the row of exact columns are built by later units (mb-STORES, mb-GCOL) from these
rows; their own landing tests compare them across the two clones (row mb-STORES: "stores from a cut clone equal stores
from the full clone").
"""
from __future__ import annotations

import dataclasses
import json

from filefind.parse.spans import ParseConfig, parse_file

from .driver import Replay


def _line(kind: str, obj: dict) -> str:
    return json.dumps({"t": kind, **obj}, sort_keys=True, ensure_ascii=False, separators=(",", ":"))


def input_rows(r: Replay, cfg: ParseConfig) -> list[str]:
    """Every input row of the question, one JSON text per row, sorted."""
    if not isinstance(cfg, ParseConfig):
        raise TypeError("cfg must be a filefind.parse.ParseConfig (it has no defaults)")
    rows = [_line("question", dataclasses.asdict(r.question))]
    for f in r.files:
        text_or_hex = {"hex": f.data.hex()} if f.binary or f.mode == "160000" else {"text": f.data.decode("utf-8")
                                                                                   if f.mode == "120000" else f.text}
        rows.append(_line("file", {"path": f.path, "mode": f.mode, "blob": f.blob, "binary": f.binary,
                                   **text_or_hex}))
        if f.mode not in ("100644", "100755") or f.binary:
            continue
        pf = parse_file(f.path, f.text, cfg)
        rows.append(_line("parsed", {"path": pf.path, "language": pf.language, "n_lines": pf.n_lines,
                                     "has_errors": pf.has_errors}))
        for s in pf.spans:
            rows.append(_line("span", dataclasses.asdict(s)))
            rows.append(_line("encoder_text", {"of": "span", "id": s.id, "text": s.content}))
        for line, text in pf.imports:
            rows.append(_line("import", {"file": pf.path, "line": line, "text": text}))
        for span_id, name, line in pf.refs:
            rows.append(_line("ref", {"file": pf.path, "span_id": span_id, "name": name, "line": line}))
    for c in r.commits:
        rows.append(_line("commit", {**dataclasses.asdict(c), "parents": list(c.parents)}))
        rows.append(_line("encoder_text", {"of": "commit", "id": c.sha, "text": c.message}))
    for t in r.touches:
        rows.append(_line("touch", dataclasses.asdict(t)))
    return sorted(rows)


def input_bytes(r: Replay, cfg: ParseConfig) -> bytes:
    return ("\n".join(input_rows(r, cfg)) + "\n").encode("utf-8")
