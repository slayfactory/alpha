#!/bin/bash
# TK-965 POWER transfer (PS-1266), seed-independent prep: evc files, pass + decisions + market labels, market models
# pooled with FIGHT (--prior, real + PLACEBO twins, + R_60m) for the carried arms, and POWER-only models for the fresh-start control.
set -e
B=${BIN:-/data/tk965/alpha-rl6}
P=/data/tk965/power
PY=/data/tk965/venv/bin/python
C=/data/tk965/power/code  # amendment-14 code (tk965_mfit --prior), commit 8b81eab30
W0=2026-12-04T23:00; W1=2026-12-08T01:00
FIGHT_W1=2026-12-03T08:00
log() { date -u +"$1 %F %T" >> "$P/prep.log"; }
# clean transfer (PS-1266 §0): POWER W start after FIGHT W end
[ "$(date -u -d "${W0/T/ } UTC" +%s)" -gt "$(date -u -d "${FIGHT_W1/T/ } UTC" +%s)" ] || { log "ABORT: POWER W start not after FIGHT W end"; exit 1; }
log "evc start"
$PY $C/tk965_evc.py $P/stream >> "$P/prep.log" 2>&1
log "mlabels start"
mkdir -p $P/mfit $P/mfit_fresh
$B pump mlabels --stream $P/stream --w0 $W0 --w1 $W1 --step-e8 1000 --levels 20000000 --out $P/mfit --threads 8 >> "$P/prep.log" 2>&1
cp $P/mfit/decisions.bin $P/mfit/mlabels.bin $P/mfit_fresh/
log "mfit pooled (prior FIGHT) start"
$PY $C/tk965_mfit.py $P/mfit --prior /data/tk965/mfit --with-r60 --procs 8 --out $P/mfit >> "$P/mfit.log" 2>&1
log "mfit fresh (POWER only, real) start"
$PY $C/tk965_mfit.py $P/mfit_fresh --with-r60 --no-placebo --procs 8 --out $P/mfit_fresh >> "$P/mfit_fresh.log" 2>&1
log "prep done"
