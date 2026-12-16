#!/bin/bash
# The srv engine lock /data/p42-engine.lock: a priority queue (TK-1054 part 2; owner 13.12: «почему оптимизация позже просчетов стоит?» - speed work gets the engine first) and two modes (TK-1115; owner 16.12: «нагружай сервер по максимуму чтобы ускориться»; decision card В-329).
#   . engine-lock.sh; PRIORITY=speed p42_lock_acquire || exit 1; ...; (the lock = fd 9, held until the shell exits; the ticket / registry entry is removed by p42_lock_release / the EXIT trap)
# MODE (env P42_MODE, read at p42_lock_acquire; default exclusive = the old behaviour, so no existing caller changes):
#   exclusive  a TIMING proof (a wall, a speed number): nothing else runs an engine meanwhile. flock -x on the lock; PRIORITY=speed goes before every waiting research job; inside a class FIFO.
#   shared     a CORRECTNESS run (md5 / byte-equal / null checks; no wall is claimed): flock -s on the same lock, so shared holders run side by side, never beside an exclusive holder.
#              A live exclusive ticket in the queue (waiting or holding) keeps NEW shared takers out (they wait), so shared runs cannot starve a timing proof.
#              Admission (engine_lock.py, serialised by flock on $P42_LOCK.admit), a refusal is immediate, loud, with the failing number, exit 1:
#                runs now + 1 <= 2 | MemoryMax of this run <= 20 GiB (read from ITS OWN cgroup, the cap the kernel enforces; a number declared in the environment is never read; no cap = refused) | summed MemoryMax <= 48 GiB | /data free >= 15 GiB.
#              Start a shared run as   systemd-run --unit=<own> --collect -p MemoryMax=20G -p Nice=10 -E P42_MODE=shared bash <script>   (the MemoryMax of the unit IS the declaration).   A cold or warm run is labelled by the caller (cache state is the caller's, not the lock's).
# Mechanism (exclusive): a waiter writes a ticket $Q/<0 speed|1 research>-<ns>-<pid>; only the head ticket (lowest name whose pid is alive) tries `flock -n 9`; the lock itself stays the plain flock of the old scripts.
# Mechanism (shared): the holders are registered as $P42_SHARED/<pid>.run (name, MemoryMax); a dead pid's entry is dropped at the next admission. Nothing preempts a RUNNING job, in either mode.
# Limit: a script that still calls `flock` on the lock directly (run.sh, run52.sh, run45.sh ...) is an exclusive taker that does not queue - it competes for the flock as before and a shared run may overtake its wait;
#        new scripts must source this file. A lock-less engine process is invisible to the admission (the registry counts shared holders only).
P42_LOCK=${P42_LOCK:-/data/p42-engine.lock}; P42_Q=${P42_Q:-/data/p42-engine.queue}; P42_SHARED=${P42_SHARED:-/data/p42-engine.shared}
P42_LOCKPY=${P42_LOCKPY:-$(dirname "${BASH_SOURCE[0]}")/engine_lock.py}
p42_lock_release() {
  [ -n "${P42_TICKET:-}" ] && rm -f "$P42_TICKET"; P42_TICKET=
  if [ -n "${P42_SHARED_PID:-}" ]; then python3 "$P42_LOCKPY" release --registry "$P42_SHARED" --pid "$P42_SHARED_PID" >/dev/null 2>&1; fi; P42_SHARED_PID=
  return 0
}
p42_lock_status() { python3 "$P42_LOCKPY" status --registry "$P42_SHARED"; ls "$P42_Q" 2>/dev/null | sed 's/^/  exclusive ticket /'; }
p42_lock_acquire_exclusive() {  # waits up to LOCK_WAIT s (default 7200); 0 = lock held on fd 9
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
p42_lock_acquire_shared() {  # waits behind an exclusive holder / waiter up to LOCK_WAIT s; refuses at once when the admission fails; 0 = shared lock held on fd 9
  local t0 f out rc warned="" me=$BASHPID   # $BASHPID inside $(...) is the subshell, never the taker
  [ -f "$P42_LOCKPY" ] && command -v python3 >/dev/null || { echo "engine lock: shared take REFUSED - python3 or $P42_LOCKPY is missing" >&2; return 1; }
  mkdir -p "$P42_Q" "$P42_SHARED"
  trap p42_lock_release EXIT
  exec 9>>"$P42_LOCK"; t0=$(date +%s)
  while :; do
    for f in "$P42_Q"/*; do [ -e "$f" ] && [ ! -d "/proc/${f##*-}" ] && rm -f "$f"; done   # ticket of a dead process
    if [ -z "$(ls "$P42_Q" 2>/dev/null | head -1)" ] && flock -s -n 9; then   # no exclusive taker waits or holds, and no exclusive flock is held (a plain-flock old script makes the second test fail)
      out=$(flock "$P42_LOCK.admit" python3 "$P42_LOCKPY" admit --registry "$P42_SHARED" --pid "$me" --name "$(basename "${0:-?}")" 2>&1); rc=$?
      [ $rc -eq 0 ] || { flock -u 9; printf '%s\n' "$out" >&2; return 1; }
      P42_SHARED_PID=$me; printf '%s\n' "$out" >&2; return 0
    fi
    [ -z "$warned" ] && { echo "engine lock: shared take waits - an exclusive taker holds the lock or is queued" >&2; warned=1; }
    [ $(( $(date +%s) - t0 )) -gt ${LOCK_WAIT:-7200} ] && { p42_lock_release; echo "engine lock: shared take REFUSED - waited more than ${LOCK_WAIT:-7200} s" >&2; return 1; }
    sleep 1
  done
}
p42_lock_acquire() {
  case "${P42_MODE:-exclusive}" in
    exclusive) p42_lock_acquire_exclusive ;;
    shared) p42_lock_acquire_shared ;;
    *) echo "engine lock: REFUSED - P42_MODE='${P42_MODE}' is neither exclusive nor shared" >&2; return 1 ;;
  esac
}
