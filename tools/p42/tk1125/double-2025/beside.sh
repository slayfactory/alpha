#!/bin/bash
# Glue: TK-1125 `kb/task/TK-1125/double-2025/beside.md`, srv: row B read beside C, once, after C's word, from C's sealed inputs
# (no engine pass). Computes nothing: the reader and `alpha-rows` do.
# usage: beside.sh <from> <to> <work> <store> <card> [owner word]
#   <work> = the work directory of C's `srv.sh` run. Needs C's word written (<work>/double/read/done; `word C [send]` = keep,
#   near or twice in read/rows.tsv) and pushed (<work>/double/word.pushed, written by hand after the push). The reader and
#   alpha-rows are those of beside-pins.md5 in /root/tk1125-double-2025/beside-bin; the gate's other program is C's pinned one.
# A first day before 12.12.2025 needs the owner's word and is 2025-06-28 .. 2025-12-11 in one piece.
# DRY=1 (days of 2026 only): seen days with planted markers; KEEP, BIN, CBIN and RANGE are then taken from the environment.
#   systemd-run --unit=tk1125-beside-<x> --collect -p CPUWeight=50 -p MemoryMax=20G bash .../beside.sh ...
set -euo pipefail
export LC_ALL=C
[ $# -ge 5 ] || { sed -n 4,10p "$0"; exit 2; }
FROM=$1; TO=$2; W=$3; STORE=$4; CARD=$5; WORD=${6:-}
no() { echo "REFUSED: $1"; exit 1; }
[[ $CARD =~ ^В-[0-9]+$ ]] || no "the owner's card that orders this run (В-NNN) is not in the call: '$CARD'"
for d in "$FROM" "$TO"; do [[ $d =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}$ ]] || no "a day is written YYYY-MM-DD, not '$d'"; done
open=(); new=
if (( 10#${FROM//-/} < 20251212 )); then
  [ -n "${WORD// /}" ] || no "$FROM lies in days nobody has opened; the owner's word is not in the call"
  [ "$FROM $TO" = "2025-06-28 2025-12-11" ] || no "of the unopened days only 2025-06-28 .. 2025-12-11 is read, in one piece"
  open=(--tape-from "$FROM" --owner-word "$WORD"); new=1
fi
HERE=$(cd "$(dirname "$0")" && pwd)
W=$(realpath -m "$W"); [[ $W == /tmp/* || $W == /dev/shm/* ]] || no "<work> is not under /tmp or /dev/shm: $W"
D=$W/double; O=$D/beside
if [ -n "${DRY:-}" ]; then
  [[ ! $FROM < 2026-01-01 ]] || no "DRY is for seen days of 2026"
else
  KEEP=/root/tk1125-double-2025; BIN=$KEEP/beside-bin; CBIN=$KEEP/bin; RANGE=$W/range
fi
MARK=$KEEP/beside.started
# the pinned files: the new reader and alpha-rows, this file and its rows; C's alpha-rows for the gate
[ "$(grep -c . "$HERE/beside-pins.md5")" -eq 4 ] || no "beside-pins.md5 does not name four files"
(cd "$BIN" && grep -E ' (alpha-look-dump|alpha-rows)$' "$HERE/beside-pins.md5" | md5sum -c --quiet) || no "not the pinned binaries"
(cd "$HERE" && grep -E ' (beside.sh|beside-rows.txt)$' beside-pins.md5 | md5sum -c --quiet) || no "not the pinned script or rows"
(cd "$CBIN" && grep -E ' alpha-rows$' "$HERE/pins.md5" | md5sum -c --quiet) || no "not C's pinned alpha-rows"
# C's word: written, keep or better at 4 ms, and pushed
[ -e "$D/read/done" ] || no "C is not read ($D/read/done)"
grep -qE $'^word\t[^\t]*\tC \\[send\\]\t(keep|near|twice)(\t|$)' "$D/read/rows.tsv" || no "C's word at 4 ms is not keep, near or twice"
[ -s "$D/word.pushed" ] || no "C's word is not pushed ($D/word.pushed)"
# once
[ ! -e "$O/done" ] || no "B was read once ($O)"
[ ! -s "$O/rows.part" ] || no "a read died with figures in $O/rows.part"
[ -z "$new" ] || [ ! -e "$MARK" ] || { [ "$(cut -f3 "$MARK")" = "$D" ] && [ ! -e "$O/rows.tsv" ]; } || no "these days were read once ($MARK)"
# C's inputs as sealed: the order lists and the lot tables are among them
(cd "$D" && sha256sum --quiet -c seal.sha256) || no "the seal of $D does not hold"
grep -q ' v/sn/p0/blow-orders.tsv$' "$D/seal.sha256" || no "the order lists are not sealed"
grep -q " tables/lots-${FROM}_${TO}-4ms.tsv.zst\$" "$D/seal.sha256" || no "the sealed tables are not of $FROM .. $TO"
[ -n "${DRY:-}" ] || (cd "$W" && sha256sum --quiet -c seal.sha256) || no "the seal of $W does not hold"
s=$(date +%s); mkdir -p "$O"; rm -rf "${O:?}/sends"; mkdir "$O/sends"
# the sent orders, from the sealed lists, by the later reader; a remainder in its count stops it
"$BIN/alpha-look-dump" "${open[@]}" assembly --range "$RANGE" "$FROM" "$TO" "$D/v" 0 0 0 --sends --stick-cells 4:8504:8704 \
  --tape "$STORE" --threads 3 --out "$O/sends" > "$O/sends.log" 2>&1 || { tail -20 "$O/sends.log"; exit 1; }
grep -E '^sends' "$O/sends.log"
# stops on a lot no sent order matches (not_sent, other_fill); a filled order the tables hold no lot of (not_a_lot, one on the
# seen days: `robot-room.md`) is said and holds its room as an unfilled one, so the program's own exit code is not the gate
"$BIN/alpha-rows" --threads 3 --check-sends "$D/tables" "$O/sends" > "$O/check.tsv" 2> "$O/check.err" || true
cat "$O/check.tsv"
awk -F'\t' '$1=="check" && $2!="range"{n++; if($8!=0 || $9!=0) bad=1} END{exit !(n==3 && !bad)}' "$O/check.tsv" ||
  { tail -5 "$O/check.err"; no "a lot without its sent order"; }
# the gate: `beside` and `resting` off, C and version 4 as the pinned program reads them
grep -vE '^#|resting=|beside=|first=' "$HERE/beside-rows.txt" > "$O/gate.rows"
"$CBIN/alpha-rows" --threads 3 --extra --rows "$O/gate.rows" "$D/tables" > "$O/gate-pinned.tsv" 2> "$O/gate.err" || { tail -5 "$O/gate.err"; exit 1; }
"$BIN/alpha-rows" --threads 3 --extra --rows "$O/gate.rows" "$D/tables" > "$O/gate-new.tsv" 2>> "$O/gate.err" || { tail -5 "$O/gate.err"; exit 1; }
[ -s "$O/gate-pinned.tsv" ] && cmp -s "$O/gate-pinned.tsv" "$O/gate-new.tsv" || { echo "STOP: gate DIFFER"; exit 3; }
echo "gate EQUAL $(wc -l < "$O/gate-new.tsv") lines"
# B, once
if [ -n "$new" ]; then mkdir -p "$KEEP"; printf '%s\t%s\t%s\n' "$(date -u +%FT%TZ)" "$CARD" "$D" > "$MARK"; sync; fi
marks=()
for x in 'B|C rest' 'B first|C first'; do
  a=${x%|*}; b=${x#*|}
  marks+=(--mark "$a [send]|$b [send]|$a cut [send]|$b cut [send]")
done
"$BIN/alpha-rows" --threads 3 --extra --blows "$D/v" --rows "$HERE/beside-rows.txt" "${marks[@]}" \
  --print "$D/tables/print" --print "$O/sends" "$D/tables" "$O/sends" > "$O/rows.part" 2> "$O/read.err" || { tail -5 "$O/read.err"; exit 1; }
mv "$O/rows.part" "$O/rows.tsv"
[ -z "$new" ] || cp "$O/rows.tsv" "$KEEP/beside-rows.tsv"
touch "$O/done"
# the `word` lines and the mark lines' word column are C's rule and say nothing of B: beside.md's marks are read off the figures
grep -E $'^mark\t|^row\t[^\t]*\t[^\t]*\tall\t' "$O/rows.tsv"
echo -e "wall\tbeside\t$(( $(date +%s) - s ))"
echo DONE
