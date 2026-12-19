"""The readers (unit mb-READ; plan rows C23, C24, C25, C26, C44; spec M4, M5, M6, M8, M10, M13, M14).

facts:     the facts line in its forms (anchor, start, none), the store's ties, the training anchors' draw (C25)
templates: one content, the two readers' templates (C23, C24)
shards:    each reader's examples pre-tokenized, batched by question, weighted (M13 point 3, M9 point 3)
loss:      the per-item yes-or-no loss, one code for both readers and both list sources (M4)
recipe:    the recipe's fields, every value required (M6 point 2: the cards state none)
train:     the job on the transformers Trainer with the library's CrossEncoder (M14)
read:      scores at use, a file's best span, the graph family's order at 16 (M10)
passes:    the two-pass reading with anchors and closure (C26)
"""
