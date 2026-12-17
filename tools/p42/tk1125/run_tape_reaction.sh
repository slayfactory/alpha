#!/bin/bash
# TK-1125 tape reaction on srv: 8 niced shards (one systemd unit each), then the aggregation.
cd /data/tk1125/code-tape
OUT=/data/tk1125/tape-reaction/out
PY=/data/tk592/venv/bin/python
rm -rf $OUT; mkdir -p $OUT
date +%s > $OUT/START
for i in $(seq 0 7); do
  systemd-run --unit tk1125-tape-s$i --collect -p MemoryMax=7G -p Nice=19 -p WorkingDirectory=/data/tk1125/code-tape -E PYTHONPATH=/data/tk1125/code-tape \
    bash -c "$PY tape_reaction.py run /data/tk1125/coin-mode/cache.npz /data/tk1125/tape-reaction/fills.npz $OUT $i 8 > $OUT/stdout-$i.log 2>&1; echo \$? > $OUT/EXIT-$i"
done
# the steps run on 17.12.2026 (srv, code copy /data/tk1125/code-tape = tools/p42/tk1125/*.py + bars42.py + ev_tape.py):
#  1. fills (once, ~1 min):  PYTHONPATH=/data/tk1125/code-tape /data/tk592/venv/bin/python tape_reaction.py fills /data/tk1125/out-win /data/tk1125/out-p5 /data/tk1125/out-p4 /data/tk1125/coin-mode/cache.npz /data/tk1125/tape-reaction/fills.npz
#  2. the 8 shards: this script; when the 8 EXIT-<i> files hold 0:
#  3. agg (8 forked processes, ~2 min):  PYTHONPATH=/data/tk1125/code-tape nice -n 19 /data/tk592/venv/bin/python tape_reaction.py agg /data/tk1125/coin-mode/cache.npz /data/tk1125/tape-reaction/fills.npz /data/tk1125/tape-reaction/out /data/tk1125/tape-reaction/tape-reaction-report.md 2000
