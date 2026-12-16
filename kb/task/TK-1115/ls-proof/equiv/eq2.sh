#!/bin/bash
# OLD side is /dev/shm/tk1115eq/eqold (master binary). NEW side: the branch's binary, cold cache then warm cache, lean bars on; md5 gate against the old set, then the formal guard.py equiv.
G=/data/tk1115/code-ls/tools/p42/tk1115/rowcache_gate.sh; NEWBIN=/data/tk1115/alpha-ls2-plain; OLDBIN=/data/tk1115/alpha-mst-plain
L=/data/tk1115ll/dump16/lists
export SETS_ROOT=/dev/shm/tk1115eq NO_LOCK=1 WIN_PAR=3 ENGINE_LOCK_SH=/data/tk1107c/code/tk1054/engine-lock.sh
RC=/dev/shm/tk1115eq/rc; OLD=$SETS_ROOT/eqold
echo "== new binary, cold cache"; bash $G $NEWBIN $L $OLD $RC eqnew1
echo "== new binary, warm cache"; bash $G $NEWBIN $L $OLD $RC eqnew2
W="y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd"
PAIRS=(); for n in eqnew1 eqnew2; do for w in $W; do PAIRS+=(--pair $OLD/$w/batch $SETS_ROOT/$n/$w/batch); done; done
export REG_DIR=/data/tk1115/reg-ls; mkdir -p $REG_DIR
echo "== guard.py equiv (private ledger $REG_DIR; the live /data/registry/ledger.jsonl is not written)"
python3 /data/tk1115/regtools/guard.py equiv --new $NEWBIN --old $OLDBIN --scope list-rowcache "${PAIRS[@]}" | tee /data/tk1115/equiv-row.json | cut -c1-900
echo EQ2-DONE
