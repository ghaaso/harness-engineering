"""The retriever's training job (C21; M6, M14): sentence-transformers' trainer on the transformers trainer, one card,
the recipe's global batch in one step (no accumulation: the cached loss reaches it), AdamW as U2 built it, the rate
constant after its warm-up, mb-TRAIN's heartbeat and status files. No tracker, no hub."""
from __future__ import annotations

import math

import torch

from filefind.train.status import trainer_callback

from .data import RetrieverCollator, RetrieverData, RetrieverError, order_batch_sampler
from .loss import CorrectedCachedInfoNCE
from .recipe import Recipe

PRECISIONS = ("bf16", "fp32")


def build_trainer(model, data: RetrieverData, order, recipe: Recipe, *, out_dir, pad_id: int, mini_batch_size: int,
                  checkpoint_steps: int, keep_checkpoints: int, logging_steps: int, status_dir, status_every_s: float,
                  seed: int, num_workers: int, use_cpu: bool):
    """A SentenceTransformerTrainer for one pass over `order` (all of the order's passes, in its order).

    Every setting is the caller's or the recipe's; nothing has a default here."""
    from datasets import Dataset
    from sentence_transformers import SentenceTransformerTrainer, SentenceTransformerTrainingArguments

    if recipe.precision not in PRECISIONS:
        raise RetrieverError(f"precision {recipe.precision!r} is not one of {PRECISIONS}")
    order = tuple(int(i) for i in order)
    steps = math.ceil(len(order) / recipe.global_batch)
    args = SentenceTransformerTrainingArguments(
        output_dir=str(out_dir), per_device_train_batch_size=recipe.global_batch, gradient_accumulation_steps=1,
        num_train_epochs=1, learning_rate=recipe.lr, weight_decay=recipe.weight_decay,
        max_grad_norm=recipe.max_grad_norm, lr_scheduler_type="constant_with_warmup",
        warmup_steps=recipe.warmup_steps(steps), bf16=recipe.precision == "bf16", fp16=False, use_cpu=use_cpu,
        seed=seed, batch_sampler=order_batch_sampler(order), dataloader_drop_last=False,
        dataloader_num_workers=num_workers, remove_unused_columns=False, report_to="none", push_to_hub=False,
        save_strategy="steps", save_steps=checkpoint_steps, save_total_limit=keep_checkpoints,
        logging_strategy="steps", logging_steps=logging_steps, disable_tqdm=True)
    params = [p for p in model.parameters() if p.requires_grad]
    if not params:
        raise RetrieverError("the model has no trainable weight")
    optimizer = torch.optim.AdamW(params, lr=recipe.lr, weight_decay=recipe.weight_decay)
    return SentenceTransformerTrainer(
        model=model, args=args, train_dataset=Dataset.from_dict({"example": list(range(len(data)))}),
        loss=CorrectedCachedInfoNCE(model, scale=recipe.scale, mini_batch_size=mini_batch_size),
        data_collator=RetrieverCollator(data, order, pad_id=pad_id), optimizers=(optimizer, None),
        callbacks=[trainer_callback(status_dir, "retriever", recipe.global_batch, status_every_s)])


def train_losses(trainer) -> list:
    """The training loss of every logged step, in step order."""
    return [(h["step"], h["loss"]) for h in trainer.state.log_history if "loss" in h]
