# Hand-back of reader AR2 (step 2 of the kit's final-design round, 10 December 2026)

Account: `research-tree/build/units/kit-final/accounts/ACC-AR2-published.md`

Packet: X-095, aiida-core, source archive
`research-runs/kit-redo-2026-12-07/published-systems/repos/aiida-core/aiida-core.zip` (2248 members; no plain copy, read
member by member with `unzip -p`, never unpacked).

Read before writing: the head of `FIELD-PUBLISHED-SYSTEMS.md` (lines 1 to 60, no AiiDA entry); the AiiDA entries of
`ACC-P08-published.md` (P08-25 to P08-50, the 2020 paper) and `ACC-P12-published.md` (P12-14 to P12-30, the 2015 paper).

Read in the archive: about 5,900 lines of 24 members where the engine's architecture lives: the daemon worker, runner,
launcher, RabbitMQ task queue and defaults, the ZeroMQ file queue and broker server, transport queue, job manager,
calculation-job transport tasks and monitors, checkpoint persister and the checkpoint points of the process, the step
loop with pause and kill, work chain waiting, the base restart work chain and its handlers, node hashing and caching
(key, validity, enabling rule), revive, the static-graph scheduler's progress record, and the config schema's engine
options. The account's head lists every member and range read.

Entries written: 22 (AR2-1 to AR2-22). Sixteen carry the name of a paper entry (P08-27 to P08-41, P12-15, P12-16,
P12-23, P12-25) and add the code's laws and defaults; differences from the papers recorded: checkpoints are now pickle
files referenced from the node (not YAML in an attribute); the hash lives in an extra; completion is broadcast plus a
60 s fail-safe poll (not event-only); a RabbitMQ task is acked only when the whole process ends, so the 200 slots per
worker cap concurrent processes. Six are new: idempotent continue, the ZeroMQ file queue, the ZeroMQ server's slots and
dead-worker requeue, the checkpoint write order, monitors, the graph scheduler.

Not done: within the window line, these members were not read: `engine/daemon/client.py` (1085 lines),
`engine/daemon/execmanager.py` (899), most of `calcjobs/calcjob.py`, `processes/communications.py` (946),
`processes/functions.py` (706), `workchains/outline.py` (582), `states.py` and `state_machine.py` beyond outlines,
`common/hashing.py`, about 9,000 lines of `engine/processes/graphs/` (AR2-22 is from `run.py` only), the RabbitMQ
and ZeroMQ communicators. No archive commit or date is recorded, so the snapshot cannot be dated.

DONE AR2 texts=1 entries=22
