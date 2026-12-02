"""The two readers' inputs from one content (plan rows C23, C24; spec M5 point 2; PD 286-289, 566-568, 577).

M5 point 2: one content per item for both readers (the kind, the question's first 200 tokens, the path and the facts
line in about 70, the code in 430), cut once by mb-ROWS on the 150 M reader's tokenizer. Nothing is cut here: a reader
takes the stored text whole, in its own template.

- The 150 M reader (gte-reranker-modernbert-base) has no instruction slot: the kind is a tag at the start of the
  question (PD 566). Its input is the pair as count5 timed it, assembled by hand ([CLS] question [SEP] document [SEP]);
  its score is its classification logit.
- The 0.6 B reader (Qwen3-Reranker-0.6B) takes the same text inside its own instruction template: the card's system
  prefix and suffix and the instruction count5 timed (76 tokens with the model's tokenizer, PD 577); its score is
  logit(yes) - logit(no). The caps of PD 286-289 (384, 512) are replaced (M5 point 2).

The query is the kind's tag and the question; the document is the path, the facts line and the code, one per line.
The tag's form and the joins are the builder's rendering (handed back): both readers get the identical text.
"""
from __future__ import annotations

TEMPLATES = ("150m", "0.6b")

# Qwen3-Reranker-0.6B's card (docs/program/hypotheses/one-model/facts/reader-cards.md, section 1) and the instruction
# count5 timed (docs/program/hypotheses/one-model/counts/count5.py, build_qwen).
QWEN_PREFIX = ("<|im_start|>system\nJudge whether the Document meets the requirements based on the Query and the "
               "Instruct provided. Note that the answer can only be \"yes\" or \"no\".<|im_end|>\n<|im_start|>user\n")
QWEN_INSTRUCT = ("<Instruct>: Given a question about a code repository, retrieve the source file that answers it\n"
                 "<Query>: ")
QWEN_DOCUMENT = "\n<Document>: "
QWEN_SUFFIX = "<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n"


class TemplateError(ValueError):
    pass


def reader_text(kind: str, question: str, path: str, facts: str, code: str) -> tuple:
    """(query, document) of one item, the same for both readers."""
    for name, v in (("kind", kind), ("path", path), ("facts", facts)):
        if "\n" in v:
            raise TemplateError(f"the {name} holds a line break: the document's lines could not be told apart")
    if not kind:
        raise TemplateError("an item without its kind")
    return f"[{kind}] {question}", f"{path}\n{facts}\n{code}"


def _ids(tok, text: str) -> list:
    return list(tok(text, add_special_tokens=False)["input_ids"])


def encode(template: str, tok, query: str, document: str) -> list:
    """The token ids of one item in a reader's template, nothing cut (a sequence longer than the model takes is the
    caller's to refuse: `check_length`)."""
    if template == "150m":
        if tok.cls_token_id is None or tok.sep_token_id is None:
            raise TemplateError("the 150 M reader's tokenizer has no [CLS] or [SEP]")
        return [tok.cls_token_id] + _ids(tok, query) + [tok.sep_token_id] + _ids(tok, document) + [tok.sep_token_id]
    if template == "0.6b":
        return (_ids(tok, QWEN_PREFIX) + _ids(tok, QWEN_INSTRUCT) + _ids(tok, query) + _ids(tok, QWEN_DOCUMENT)
                + _ids(tok, document) + _ids(tok, QWEN_SUFFIX))
    raise TemplateError(f"template {template!r} is not one of {TEMPLATES}")


def padding_side(template: str) -> str:
    """The causal reader reads its score at the last position, so its batches are padded on the left (the library's
    LogitScore rests on it); the 150 M reader's on the right."""
    if template not in TEMPLATES:
        raise TemplateError(f"template {template!r} is not one of {TEMPLATES}")
    return "left" if template == "0.6b" else "right"


def check_length(ids, max_tokens: int) -> None:
    if len(ids) > max_tokens:
        raise TemplateError(f"an input of {len(ids)} tokens is longer than the model takes ({max_tokens}): nothing is "
                            "cut here")
