"""The shared training runtime (mb-TRAIN): memory-mapped shards and loaders, the fixed global batch by accumulation,
16-bit, checkpoint and resume with examples seen, heartbeat and status. See NOTES.md."""
from .runtime import (CHECKPOINT_EVERY_S, TrainConfig, accumulation_steps, check_single_card, latest_checkpoint,
                      train)
from .shards import (ShardDataset, ShardSet, StreamBatchSampler, make_loader, pad_to, permutation_order,
                     write_shards)
from .status import StatusWriter, heartbeat_age_s, read_json, trainer_callback
