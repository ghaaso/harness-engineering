#!/bin/bash
# Set-up on the network volume, run on the pod without cards (CP 282-283; spec M14). NOT RUN: written by mb-POD before
# any word on the rental; nothing here was tried on a rented machine. It installs nothing unless POD_INSTALL_APPROVED
# names the journal record of the owner's word on the pod's install (its source and size are not approved yet:
# NOTES.md, handed back).
#   usage: POD_INSTALL_APPROVED=<record id> bash setup-pod.sh /workspace
set -euo pipefail
W=${1:?usage: setup-pod.sh <volume root, e.g. /workspace>}
M=$W/up/research-tree/build/model2          # the uploaded copy of the model root
PY=${POD_PYTHON:-python3.11}

# 1. the upload: every file listed, with its size and sha256 (a changed byte fails here)
python3 -c 'import sys; sys.path.insert(0, sys.argv[1]); from pod import hashes; sys.exit(hashes.main(["verify", sys.argv[2], sys.argv[3]]))' \
  "$M" "$W/up" "$W/up/upload.sha256"

# 2. the interpreter is the image's (M14: Python 3.11.2)
V=$($PY -c 'import platform; print(platform.python_version())')
[ "$V" = "3.11.2" ] || { echo "python is $V, the image has 3.11.2: stop (M14)"; exit 1; }

# 3. the install, only on his word
[ -n "${POD_INSTALL_APPROVED:-}" ] || { echo "POD_INSTALL_APPROVED is not set: no install without the owner's word"; exit 1; }
$PY -m venv "$W/venv"
. "$W/venv/bin/activate"
# the 18 wheels of the image's new layer, uploaded and hash-locked as in the image (mb-ENV's lock)
pip install --no-index --no-deps --require-hashes --find-links "$W/up/wheels" -r "$M/image/wheels.lock"
# the rest of the image's pins, exact versions, no resolver (the index and the bytes: handed back)
grep -v -E '^#' "$M/pod/pins.txt" > "$W/pins-rest.txt"
pip install --no-deps -r "$W/pins-rest.txt"

# 4. the same pins as the image, or stop
PYTHONPATH=$M python -m pod.pins check "$M/pod/pins.txt"

# 5. offline from here on (overrides point 8)
cat > "$W/env.sh" <<EOF
export HF_HUB_OFFLINE=1 TRANSFORMERS_OFFLINE=1 HF_HOME=$W/hf PYTHONPATH=$M
. $W/venv/bin/activate
EOF
echo "set-up done: $W/env.sh"
