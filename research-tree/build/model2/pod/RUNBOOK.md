# The pod run, in order (mb-POD; nothing here has run on a rented machine)

Every step that reaches the rental company or the pod waits for the owner's word on the rental; creating, stopping or
deleting a pod is the top session's, with his word (overrides point 9). This file names no such command. `S` is the
state directory on the network volume (`/workspace/run`), `M` the model root uploaded with the data
(`/workspace/up/research-tree/build/model2`), `PLAN` = `$M/pod/plan-card-run.json`; `COMMANDS` and `JOB_FACTS` are
written by the units that own the jobs (mb-SMOKE and the top session), before renting. Each job's output folder is `$POD_CKPT_DIR` (`$S/ckpt/<job>`): the watchdog reads the training code's `heartbeat.json` there (field `time`) and the copy-back the checkpoint its `checkpoints/LATEST` names.

| when | where | command |
|---|---|---|
| before | PC | `python -m pod.hashes make <upload folder> <upload folder>/upload.sha256`: the file count and bytes printed are the upload's size |
| set-up | pod without cards, on the volume | `POD_INSTALL_APPROVED=<record> bash $M/pod/setup-pod.sh /workspace`: checks every uploaded file's size and sha256, Python 3.11.2, installs the image's pins, checks them (`pod.pins check`), writes `env.sh` (offline) |
| 0:00-0:05 | three-card pod, /dev/shm at least 8 GB | `. /workspace/env.sh; python -m pod.first20 facts --state $S --mem-limit-gb <cap> --card-mem-gb 96` |
| 0:00 | same | `python -m pod.copyback --state $S &` (every 30 minutes, low priority) |
| 0:05-0:20 | same, the three at once | `python -m pod.first20 bench --state $S --plan $PLAN --commands $COMMANDS --card N --hidden <h> --memory-share-gb <share> --steps <n>` for N = 1, 2, 3; every counted job is benched (plan field `count`): card 1 reads the retriever and the 150 M reader, so `--hidden c1_retriever=<h> c1_reader150=<h>` unless both have the same h |
| 0:20 | same | `python -m pod.first20 decide --state $S --plan $PLAN --job-facts $JOB_FACTS [--too-few <arm> ...]` |
| 0:20 | same | `python -m pod.scheduler --plan $PLAN --commands $COMMANDS --card N --state $S` for N = 1, 2, 3 and `cpu`; each started again after any crash, same arguments |
| every 30 min | PC | `POD_SSH=... bash pull-back.sh <local folder>`: pulls the latest copy-back manifest's files and checks every hash |

Read on the way: `$S/facts.json` (every fact with how it is known), `$S/speed/card-N.json`, `$S/decide.json`,
`$S/status/card-N.txt`, `$S/ended/`.
