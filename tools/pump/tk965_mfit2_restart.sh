#!/usr/bin/bash
# TK-965 v2 fit: when the RL run (tk965-rl1) has ended, stop the frozen / slow tk965-mfit2 and restart it with --resume, 6 procs,
# CPUWeight 1000 (one core left for the RL helper's build); the auto gate (tk965-mgate) is restarted on the same output.
# Run on srv as a unit: systemd-run --unit tk965-mfit2-restart bash /data/tk965/mcode/tk965_mfit2_restart.sh
set -u
OUT=/data/tk965/mfit/v2
while systemctl is-active -q tk965-rl1; do sleep 30; done
sleep 90                                   # tk965-autothaw3 thaws the frozen units
echo "$(date -u +%FT%TZ) rl1 ended, restarting mfit2" >> $OUT/mfit.log
systemctl stop tk965-mgate 2>/dev/null     # the gate watcher must not fire when mfit2 is stopped
systemctl thaw tk965-mfit2 2>/dev/null
systemctl stop tk965-mfit2 2>/dev/null
sleep 5
systemd-run --unit tk965-mfit2 --collect -p MemoryMax=12G -p CPUQuota=600% -p CPUWeight=1000 /usr/bin/bash -c \
  "cd /data/tk965/mcode && /data/tk965/venv/bin/python tk965_mfit.py /data/tk965/mfit --features v2 --with-r60 --resume --procs 6 --out $OUT >> $OUT/mfit.log 2>&1; echo exit \$? >> $OUT/mfit.log"
sleep 2
systemd-run --unit tk965-mgate --collect -p CPUWeight=10 /usr/bin/bash -c \
  "while systemctl is-active -q tk965-mfit2; do sleep 30; done; cd /data/tk965/mcode && /data/tk965/venv/bin/python tk965_mgate.py $OUT --data /data/tk965/mfit --base /data/tk965/mfit > $OUT/gate.md 2>&1; echo done >> $OUT/gate.md"
echo "$(date -u +%FT%TZ) restarted" >> $OUT/mfit.log
