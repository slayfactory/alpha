#!/bin/bash
# TK-1054 part 2: priority queue in front of the srv engine lock /data/p42-engine.lock (owner 13.12: «почему оптимизация позже просчетов стоит?» - speed work gets the engine first).
#   . engine-lock.sh; PRIORITY=speed p42_lock_acquire || exit 1; ...; (the lock = fd 9, held until the shell exits; the ticket is removed by p42_lock_release / the EXIT trap)
# PRIORITY=speed (speed / build / byte-equal proof work) goes before every waiting research job (PRIORITY unset or `research`); inside a class FIFO. Nothing preempts a RUNNING job.
# Mechanism: a waiter writes a ticket $Q/<0 speed|1 research>-<ns>-<pid>; only the head ticket (lowest name whose pid is alive) tries `flock -n 9`; the lock itself stays the plain flock of the old scripts.
# Limit: a script that still calls `flock` on the lock directly (run.sh, run52.sh, run45.sh ...) does not queue - it competes for the flock as before; new scripts must source this file.
P42_LOCK=${P42_LOCK:-/data/p42-engine.lock}; P42_Q=${P42_Q:-/data/p42-engine.queue}
p42_lock_release() { [ -n "${P42_TICKET:-}" ] && rm -f "$P42_TICKET"; P42_TICKET=; }
p42_lock_acquire() {  # waits up to LOCK_WAIT s (default 7200); 0 = lock held on fd 9
  local pr=1 t0 f head
  [ "${PRIORITY:-research}" = speed ] && pr=0
  mkdir -p "$P42_Q"
  P42_TICKET=$P42_Q/$pr-$(date +%s%N)-$BASHPID
  echo "$BASHPID ${PRIORITY:-research} $(date -u +%FT%TZ) $(basename "${0:-?}")" > "$P42_TICKET"
  trap p42_lock_release EXIT
  exec 9>>"$P42_LOCK"; t0=$(date +%s)
  while :; do
    for f in "$P42_Q"/*; do [ -e "$f" ] && [ ! -d "/proc/${f##*-}" ] && rm -f "$f"; done   # ticket of a dead process
    head=$(ls "$P42_Q" | LC_ALL=C sort | head -1)
    [ "$P42_Q/$head" = "$P42_TICKET" ] && flock -n 9 && return 0
    [ $(( $(date +%s) - t0 )) -gt ${LOCK_WAIT:-7200} ] && { p42_lock_release; return 1; }
    sleep 1
  done
}
