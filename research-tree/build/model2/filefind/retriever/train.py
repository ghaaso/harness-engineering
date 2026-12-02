"""The retriever's training job (C21; M6, M14): a sentence-transformers model and loss class (the library's gradient
caching, M13's masks and corrections) on the transformers Trainer, one card, the recipe's global batch in one step
(no accumulation: the cached loss reaches it), AdamW as U2 built it, the rate constant after its warm-up, mb-TRAIN's
heartbeat and status files. No tracker, no hub.

Why the transformers Trainer directly and not sentence-transformers' trainer: the latter needs the `datasets` library,
which the build's image does not hold (seen 2 Dec 2026: `ModuleNotFoundError: No module named 'datasets'`); M14 names
the transformers trainer directly for the case where the library's trainer cannot carry the loss (ORCH section 11).
It is the trainer the library's own is built on: the same step, clipping, schedule, save and resume."""
from __future__ import annotations

import math

import torch
from torch.utils.data import DataLoader, Dataset
from transformers import Trainer, TrainingArguments

from filefind.train.status import trainer_callback

from .data import OrderBatchSampler, RetrieverCollator, RetrieverData, RetrieverError
from .loss import CorrectedCachedInfoNCE
from .recipe import Recipe

PRECISIONS = ("bf16", "fp32")


class _Examples(Dataset):
    def __init__(self, n: int):
        self.n = n

    def __len__(self) -> int:
        return self.n

    def __getitem__(self, i: int) -> dict:
        return {"example": int(i)}


class RetrieverTrainer(Trainer):
    """The transformers Trainer with the example order's batches, the collator and the cached loss."""

    def __init__(self, *args, retriever_loss, collator, order, **kwargs):
        super().__init__(*args, data_collator=collator, **kwargs)
        self.retriever_loss, self.order = retriever_loss, tuple(order)

    def get_train_dataloader(self):
        sampler = OrderBatchSampler(self.order, self.train_dataset, self.args.per_device_train_batch_size, False)
        dl = DataLoader(self.train_dataset, batch_sampler=sampler, collate_fn=self.data_collator,
                        num_workers=self.args.dataloader_num_workers, pin_memory=self.args.dataloader_pin_memory,
                        persistent_workers=self.args.dataloader_num_workers > 0)
        return self.accelerator.prepare(dl)

    def compute_loss(self, model, inputs, return_outputs=False, num_items_in_batch=None):
        features = [{"input_ids": inputs["query_input_ids"], "attention_mask": inputs["query_attention_mask"]},
                    {"input_ids": inputs["docs_input_ids"], "attention_mask": inputs["docs_attention_mask"]}]
        loss = self.retriever_loss(features, inputs["label"])
        return (loss, {}) if return_outputs else loss


def build_trainer(model, data: RetrieverData, order, recipe: Recipe, *, out_dir, pad_id: int, mini_batch_size: int,
                  checkpoint_steps: int, keep_checkpoints: int, logging_steps: int, status_dir, status_every_s: float,
                  seed: int, num_workers: int, use_cpu: bool) -> RetrieverTrainer:
    """A trainer for one pass over `order` (all of the order's passes, in its order). Every setting is the caller's or
    the recipe's; nothing has a default here."""
    if recipe.precision not in PRECISIONS:
        raise RetrieverError(f"precision {recipe.precision!r} is not one of {PRECISIONS}")
    order = tuple(int(i) for i in order)
    steps = math.ceil(len(order) / recipe.global_batch)
    args = TrainingArguments(
        output_dir=str(out_dir), per_device_train_batch_size=recipe.global_batch, gradient_accumulation_steps=1,
        num_train_epochs=1, learning_rate=recipe.lr, weight_decay=recipe.weight_decay,
        max_grad_norm=recipe.max_grad_norm, lr_scheduler_type="constant_with_warmup",
        warmup_steps=recipe.warmup_steps(steps), bf16=recipe.precision == "bf16", fp16=False, use_cpu=use_cpu,
        seed=seed, dataloader_drop_last=False, dataloader_num_workers=num_workers, remove_unused_columns=False,
        report_to="none", push_to_hub=False, save_strategy="steps", save_steps=checkpoint_steps,
        save_total_limit=keep_checkpoints, logging_strategy="steps", logging_steps=logging_steps, disable_tqdm=True)
    params = [p for p in model.parameters() if p.requires_grad]
    if not params:
        raise RetrieverError("the model has no trainable weight")
    optimizer = torch.optim.AdamW(params, lr=recipe.lr, weight_decay=recipe.weight_decay)
    return RetrieverTrainer(
        model=model, args=args, train_dataset=_Examples(len(data)), optimizers=(optimizer, None),
        callbacks=[trainer_callback(status_dir, "retriever", recipe.global_batch, status_every_s)],
        retriever_loss=CorrectedCachedInfoNCE(model, scale=recipe.scale, mini_batch_size=mini_batch_size),
        collator=RetrieverCollator(data, order, pad_id=pad_id), order=order)


def train_losses(trainer) -> list:
    """The training loss of every logged step, in step order."""
    return [(h["step"], h["loss"]) for h in trainer.state.log_history if "loss" in h]
