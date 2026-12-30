#!/bin/bash
# Glue: TK-1125, the gate of the joined `alpha-rows` on srv, on the sixteen tables. Computes nothing: the program does, this
# compares its lines with stored ones. (a) C and version 4 at 4 ms on the four ranges: its lines = those of
# `bin/alpha-rows.93ef1d7aa` and of the stored send tables; (b) `judge=fill` = the stored reader's rows (`totals.tsv`, and the
# program's own `--gate` against `double-set.md`); (c) `--against` = 519 lots, 1 872 $.
# usage: gate.sh <program> <dir with send-rows.tsv totals.tsv send-72days-4-3ms.tsv>
set -euo pipefail
export LC_ALL=C
B=$1; K=$2
T=/dev/shm/tk1125-rows/bin/alpha-rows.93ef1d7aa; D=/tmp/tk1125-dd/tables; F=/dev/shm/tk1125-rows/tables; G=/tmp/tk1125-dd/gate
mkdir -p $G
fj4="$F/lots-2026-02-01_2026-07-31-4ms.tsv.zst"; oct4="$F/lots-2026-10-01_2026-12-18-4ms.tsv.zst"
od4="$D/lots-2026-08-01_2026-09-30-4ms.tsv.zst $D/lots-2026-12-19_2026-12-29-4ms.tsv.zst"
od="$D/lots-*-[34]ms.tsv.zst"
printf 'version 4, 4ms: v4 road=4\nC, 4ms: d4 life=40 caps=300 room=500 road=4\n' > $G/a.rows
# (row, range, month, $) of the whole side of a table
usd() { awk -F'\t' '($1=="row" || $1=="month") && $4=="all"{print $3"|"$2"|"$5"|"$10}' "$@"; }

$B --rows $G/a.rows $fj4 $oct4 $od4 > $G/a.new 2> $G/a.err
$T --rows $G/a.rows $fj4 $oct4 $od4 > $G/a.theirs 2>> $G/a.err
$B --one-deposit --rows $G/a.rows $od4 > $G/a.od 2>> $G/a.err
n=$(diff $G/a.new $G/a.theirs | grep -c '^[<>]' || true)
# every $ of the stored send tables (C in `double-set`, C and version 4 in this branch's 72 days) found again, to the cent
miss() { comm -23 <(usd "$1" | grep -E '^(C|version 4), 4ms \[send\]\|' | sort) <(usd "$2" | sort) | wc -l; }
had() { usd "$1" | grep -cE '^(C|version 4), 4ms \[send\]\|'; }
S=$K/send-rows.tsv; P=$K/send-72days-4-3ms.tsv
awk -F'\t' '$2!="all ranges"' $S > $G/ds.tsv
c() { awk -F'\t' -v r="$2" -v n="$3" '$1=="row" && $2==r && $3==n && $4=="all"{print $10}' $1; }
C='C, 4ms [send]'; V='version 4, 4ms [send]'; J='2026-08-01_2026-12-29 one deposit'
echo "gate a: merged vs 93ef1d7aa $n lines differ of $(wc -l < $G/a.new); C FJ $(c $G/a.new 2026-02-01_2026-07-31 "$C") \$, Oct-18 Dec $(c $G/a.new 2026-10-01_2026-12-18 "$C") \$, 72 days C $(c $G/a.od "$J" "$C") vs version 4 $(c $G/a.od "$J" "$V") \$; stored \$ not found again: $(miss $G/ds.tsv $G/a.new) of $(had $G/ds.tsv) (double-set), $(miss $P $G/a.od) of $(had $P) (72 days)"

: > $G/b.rows
for ms in 3 4; do
  for x in 'version 4=v4' 'D4=d4' 'D4, life 40 ms=d4 life=40' 'f=f'; do
    echo "${x%%=*};$ms ms: ${x#*=} road=$ms judge=fill" >> $G/b.rows
  done
done
$B --rows $G/b.rows $od > $G/b.ranges 2> $G/b.err
$B --one-deposit --rows $G/b.rows $od > $G/b.od 2>> $G/b.err
# the reader: range road row side fall_pct fall_usd risk_reward usd; the program: row range name side month fall_usd fall_pct .. usd
got=$(awk -F'\t' 'FNR==1 && NR!=1 && FILENAME!=ARGV[1]{}
  NR==FNR{ if ($1!="range") { u[$1"|"$3";"$2"|"$4]=$8; f[$1"|"$3";"$2"|"$4]=$5 } next }
  $1=="row" { r=$2; if (FILENAME ~ /b\.od$/) r="both"; else if (r=="all ranges") next
    name=$3; sub(/ \[fill\]$/, "", name); k=r"|"name"|"$4
    if (!(k in u)) next
    n++; a=$10-u[k]; b=$7-f[k]; if (a>0.05 || a<-0.05 || b>0.005 || b<-0.005) { bad++; print "DIFF " k " program " $10 " " $7 " reader " u[k] " " f[k] > "/dev/stderr" } }
  END { printf "%d %d %d", n, bad, length(u) }' $K/totals.tsv $G/b.ranges $G/b.od)
$B --gate $fj4 $oct4 > $G/b.gate 2>> $G/b.err && own=met || own=NOT
read -r cmp bad have <<< "$got"
echo "gate b: judge=fill vs the reader's rows: $cmp of $have compared, $bad differ; the program's own gate on Feb-Jul and Oct-18 Dec: $(grep -c 'ok$' $G/b.gate) ok, $(grep -c 'MISS$' $G/b.gate) miss ($own)"

grep -E '^(version 4|C), 4ms:' $G/a.rows > $G/c.rows
$B --one-deposit --against --rows $G/c.rows $fj4 $oct4 $od4 > $G/c.tsv 2> $G/c.err
echo "gate c: $(awk -F'\t' '$4=="-"{printf "--against, all dates: version 4 lots lost to the coin already held %.1f, %.1f $; to a full room %.1f, %.1f $", $8, $9, $10, $11}' $G/c.tsv)"
