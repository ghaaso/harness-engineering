#!/bin/sh
# Dry run of B-mistune/check_done.py in the image: the series' end (should pass) and the base (should fail), each on a
# clone made in the container's /tmp; then every place's done test at its upstream commit and at the base.
B=bf95c3291731d4c014461b60650e582f3bddd8c9; E=c4093c4742ed0d10d9332fb8edb455869b7b581b
run() { c=/tmp/c-$1; git clone -q --no-hardlinks /repo/mistune $c && git -C $c checkout -q -B fixes $1
  echo "===== check of done, start ${B%${B#????????}}, at ${1%${1#????????}}"; python /job/check_done.py $c $B /job; echo "exit $?"; }
run $E; run $B
for p in $(python -c "import json;print(' '.join(p['id']+':'+p['upstream'] for p in json.load(open('/job/state-0.json'))['places']))"); do
  python /job/check_done.py /tmp/c-$B $B /job ${p%%:*} ${p#*:}; echo "exit $?"
  python /job/check_done.py /tmp/c-$B $B /job ${p%%:*} $B; echo "exit $?"
done
