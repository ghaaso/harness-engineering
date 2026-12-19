"""A reader's training job (plan rows C23, C24, C44; spec M4, M5 point 3, M6, M13 point 3, M14): one code for both
readers and both list sources. The model is the library's CrossEncoder (sentence-transformers 6.3.0: the classification
logit for the 150 M, its LogitScore module for the 0.6 B's logit(yes) - logit(no)); the loss is `WeightedYesNoLoss`.

Why the transformers Trainer directly: sentence-transformers' cross-encoder trainer needs the `datasets` library, which
the build's image does not hold (mb-RETR point 1); M14 names the transformers trainer directly for that case (ORCH
section 11). One card, one process (M6 point 1). The recipe's global batch is reached by accumulation (M6 point 2): its
questions in micro-batches, and the loss of every micro-batch divided by the whole global batch's divisor, computed
once per step over all its micro-batches (`get_batch_samples`), so the step's gradient is the global batch's. The rate
is constant after a linear warm-up (M6 point 2, CP 390-392). No tracker, no hub; mb-TRAIN's heartbeat and status."""
from __future__ import annotations

import math

from torch.utils.data import DataLoader, Dataset, Sampler
from transformers import Trainer, TrainingArguments

from filefind.train.status import trainer_callback

from .loss import DIVISORS, ReaderLossError, WeightedYesNoLoss, divisor_of
from .recipe import ReaderRecipe
from .shards import ReaderCollator, ReaderDataError

NOT_FEATURES = ("labels", "weights", "question_weights")


class _Order(Dataset):
    def __init__(self, order):
        self.order = tuple(order)

    def __len__(self) -> int:
        return len(self.order)

    def __getitem__(self, i: int) -> str:
        return self.order[i]


class _Chunks(Sampler):
    """Consecutive micro-batches of the order's positions, in the order's order."""

    def __init__(self, n: int, size: int):
        self.n, self.size = n, size

    def __iter__(self):
        for a in range(0, self.n, self.size):
            yield list(range(a, min(a + self.size, self.n)))

    def __len__(self) -> int:
        return math.ceil(self.n / self.size)


class ReaderTrainer(Trainer):
    def __init__(self, *args, reader_loss, collator, order, questions_per_micro: int, divisor: str, **kwargs):
        super().__init__(*args, data_collator=collator, **kwargs)
        self.reader_loss, self.order = reader_loss, tuple(order)
        self.questions_per_micro, self.divisor = questions_per_micro, divisor
        self.loss_is_scaled_for_ga = True    # compute_loss divides by the global batch's own divisor

    def get_train_dataloader(self):
        dl = DataLoader(self.train_dataset, batch_sampler=_Chunks(len(self.order), self.questions_per_micro),
                        collate_fn=self.data_collator, num_workers=self.args.dataloader_num_workers,
                        pin_memory=self.args.dataloader_pin_memory,
                        persistent_workers=self.args.dataloader_num_workers > 0)
        return self.accelerator.prepare(dl)

    def get_batch_samples(self, epoch_iterator, num_batches, device):
        batches = []
        for _ in range(num_batches):
            try:
                batches.append(next(epoch_iterator))
            except StopIteration:
                break
        if not batches:
            return batches, None
        d = divisor_of(self.divisor, [b["question_weights"] for b in batches], [b["weights"] for b in batches])
        return batches, d

    def compute_loss(self, model, inputs, return_outputs=False, num_items_in_batch=None):
        if num_items_in_batch is None:
            raise ReaderLossError("no divisor for this micro-batch: the global batch's is computed per step")
        features = {k: v for k, v in inputs.items() if k not in NOT_FEATURES}
        loss = self.reader_loss(features, inputs["labels"], inputs["weights"], float(num_items_in_batch))
        return (loss, {}) if return_outputs else loss


def build_trainer(model, collator: ReaderCollator, order, recipe: ReaderRecipe, *, questions_per_micro: int,
                  divisor: str, out_dir, checkpoint_steps: int, keep_checkpoints: int, logging_steps: int,
                  status_dir, status_every_s: float, seed: int, num_workers: int, use_cpu: bool, name: str):
    """A trainer for one pass over `order` (question ids, every pass of the order in its order). Every setting is the
    caller's or the recipe's; nothing has a default here."""
    order = tuple(order)
    if divisor not in DIVISORS:
        raise ReaderLossError(f"divisor {divisor!r} is not one of {DIVISORS}")
    if questions_per_micro < 1 or recipe.global_batch % questions_per_micro:
        raise ReaderDataError(f"a global batch of {recipe.global_batch} questions is not a whole number of "
                              f"micro-batches of {questions_per_micro}")
    missing = sorted({q for q in order if q not in collator.shards.items_of})
    if missing:
        raise ReaderDataError(f"questions of the order with no items: {missing[:3]}")
    steps = math.ceil(len(order) / recipe.global_batch)
    args = TrainingArguments(
        output_dir=str(out_dir), per_device_train_batch_size=questions_per_micro,
        gradient_accumulation_steps=recipe.global_batch // questions_per_micro, max_steps=steps,
        learning_rate=recipe.lr, weight_decay=recipe.weight_decay, max_grad_norm=recipe.max_grad_norm,
        optim=recipe.optim, lr_scheduler_type="constant_with_warmup", warmup_steps=recipe.warmup_steps,
        bf16=recipe.precision == "bf16", fp16=False, use_cpu=use_cpu, seed=seed, dataloader_drop_last=False,
        dataloader_num_workers=num_workers, remove_unused_columns=False, report_to="none", push_to_hub=False,
        save_strategy="steps", save_steps=checkpoint_steps, save_total_limit=keep_checkpoints,
        logging_strategy="steps", logging_steps=logging_steps, disable_tqdm=True)
    return ReaderTrainer(model=model, args=args, train_dataset=_Order(order),
                         callbacks=[trainer_callback(status_dir, name, recipe.global_batch, status_every_s)],
                         reader_loss=WeightedYesNoLoss(model), collator=collator, order=order,
                         questions_per_micro=questions_per_micro, divisor=divisor)


def train_losses(trainer) -> list:
    """The training loss of every logged step, in step order."""
    return [(h["step"], h["loss"]) for h in trainer.state.log_history if "loss" in h]
