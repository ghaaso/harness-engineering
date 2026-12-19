"""Heartbeat and status files of a training job (C53; CP 279-281).

The heartbeat is what a watchdog reads (mb-POD: no heartbeat for ten minutes means restart from the last checkpoint).
It is the file ``heartbeat.json``, rewritten atomically after every optimizer step: the wall time, the step and the
examples seen. Writing it reads nothing from the card, so it adds no synchronisation (G 6.1).

The status is ``status.json``, rewritten atomically, and the same record appended to ``history.jsonl``: the state
(running, checkpointed, finished, failed), step, examples seen, the mean training loss since the last status, the rate,
the last checkpoint. It is written at most every ``status_every_s`` seconds, at each checkpoint, at the end and on a
failure; reading the loss is the one synchronisation it costs.

Readers of these files treat their content as data (a status file is never an instruction).
"""
from __future__ import annotations

import json
import os
import time
from pathlib import Path

HEARTBEAT = 'heartbeat.json'
STATUS = 'status.json'
HISTORY = 'history.jsonl'
STATES = ('running', 'checkpointed', 'finished', 'failed')


def _atomic_json(path: Path, obj) -> None:
    tmp = path.with_name(path.name + f'.tmp{os.getpid()}')
    tmp.write_text(json.dumps(obj, sort_keys=True))
    os.replace(tmp, path)


def read_json(path):
    return json.loads(Path(path).read_text())


class StatusWriter:
    def __init__(self, directory, job: str, status_every_s: float, clock=time.time):
        if status_every_s is None or status_every_s < 0:
            raise ValueError('status_every_s must be given and not negative')
        if not job:
            raise ValueError('job name missing')
        self.dir = Path(directory)
        self.dir.mkdir(parents=True, exist_ok=True)
        self.job = job
        self.every = float(status_every_s)
        self.clock = clock
        self._last_status = None

    def heartbeat(self, step: int, examples_seen: int) -> dict:
        rec = {'job': self.job, 'time': self.clock(), 'step': int(step), 'examples_seen': int(examples_seen),
               'pid': os.getpid()}
        _atomic_json(self.dir / HEARTBEAT, rec)
        return rec

    def due(self) -> bool:
        return self._last_status is None or self.clock() - self._last_status >= self.every

    def status(self, state: str, step: int, examples_seen: int, **fields) -> dict:
        if state not in STATES:
            raise ValueError(f'unknown state {state!r}')
        now = self.clock()
        rec = {'job': self.job, 'state': state, 'time': now, 'step': int(step),
               'examples_seen': int(examples_seen), 'pid': os.getpid(), **fields}
        _atomic_json(self.dir / STATUS, rec)
        with open(self.dir / HISTORY, 'a', encoding='utf-8') as f:
            f.write(json.dumps(rec, sort_keys=True) + '\n')
        self._last_status = now
        return rec


def heartbeat_age_s(directory, now: float | None = None) -> float:
    """Seconds since the last heartbeat (what a watchdog compares with its ten minutes). Missing file raises."""
    rec = read_json(Path(directory) / HEARTBEAT)
    return (time.time() if now is None else now) - float(rec['time'])


def trainer_callback(directory, job: str, global_batch: int, status_every_s: float):
    """The same heartbeat and status for jobs on the transformers trainer (the retriever and the readers, M14).

    Examples seen = optimizer steps x the fixed global batch. Imported lazily so the runtime does not need transformers.
    """
    from transformers import TrainerCallback

    if global_batch <= 0:
        raise ValueError('global_batch must be positive')
    w = StatusWriter(directory, job, status_every_s)

    class _StatusCallback(TrainerCallback):
        def on_step_end(self, args, state, control, **kw):
            seen = state.global_step * global_batch
            w.heartbeat(state.global_step, seen)
            if w.due():
                last = state.log_history[-1] if state.log_history else {}
                w.status('running', state.global_step, seen, loss=last.get('loss'))

        def on_save(self, args, state, control, **kw):
            w.status('checkpointed', state.global_step, state.global_step * global_batch,
                     checkpoint=f'checkpoint-{state.global_step}')

        def on_train_end(self, args, state, control, **kw):
            w.status('finished', state.global_step, state.global_step * global_batch)

    return _StatusCallback()
