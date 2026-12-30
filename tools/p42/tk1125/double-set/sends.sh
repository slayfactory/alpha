#!/bin/bash
# Glue: TK-1125, the sticks' orders for the launch page, srv: the engine's stored order lists (H-633, `/tmp/tk1125-ss`,
# 4 ms). Cell 3504 = version 4, cell 3704 with a blow under 5 % = the sticks. A send = a row that was sent + its
# refusals; a fill makes at most 3 more new orders (take, stop limit, market), counted 8 ms after the send. `all` = every
# contract (an upper count), `list` = list coins only, both streams (still coins' orders left out: a lower count), `bound` = list coins both sides + every long off
# the list, still or not (all a robot of C can send: the upper count to read). No $.
# Lines: `n set range grid v4_sends stick_sends stick_fills stick_unfilled`, then
# `peak set range grid sticks_10s sticks_1min entries_10s entries_1min all_new_10s all_new_1min`.
set -euo pipefail
cd /tmp/tk1125-ss
ND=/data/tk1125/newdays
AWK='BEGIN { m = split(TICKS, F, " "); for (i = 1; i <= m; i++) while ((getline l < F[i]) > 0) { split(l, a, "\t"); step[a[1] SUBSEP a[2]] = a[3] } }
  $11 != "not sent" && (($1==3704 && $15<5) || $1==3504) && (set=="all" || (set=="bound" && $5>0) || (($4 SUBSEP int($7/86400000)) in step && step[$4, int($7/86400000)] / $12 < 0.0001)) {
    n = 1 + $22; filled = ($11=="filled" && $10-$9 <= ($1==3704 ? 40 : 1000))'
for set in all bound list; do
  for r in fj oct; do
    base=$ND/2026-02-01_2026-07-31; [ $r = fj ] || base=$ND/2026-10-01_2026-12-18-warm
    t=$(ls $base/ctx-db/*/ticks.tsv | tr '\n' ' ')
    for p in 0 250 500 750; do
      f=$r/pass2/p$p/blow-orders.tsv
      awk -F'\t' -v set=$set -v TICKS="$t" -v r=$r -v p=$p "$AWK"'
        if ($1==3704) { s+=n; got+=filled; un+=!filled } else v+=n }
        END { printf "n\t%s\t%s\t%d\t%d\t%d\t%d\t%d\n", set, r, p, v, s, got, un }' $f
      awk -F'\t' -v set=$set -v TICKS="$t" "$AWK"'
        printf "%.0f\t%d\t%d\t0\n", $8, ($1==3704 ? n : 0), n
        if (filled) printf "%.0f\t0\t0\t3\n", $8 + 8 }' $f | sort -n |
      awk -F'\t' -v set=$set -v r=$r -v p=$p '
        { k++; T[k]=$1+0; S[k]=$2; E[k]=$3; A[k]=$3+$4
          s1+=$2; s6+=$2; e1+=$3; e6+=$3; a1+=$3+$4; a6+=$3+$4
          while (T[i+1] <= T[k]-10000) { i++; s1-=S[i]; e1-=E[i]; a1-=A[i] }
          while (T[j+1] <= T[k]-60000) { j++; s6-=S[j]; e6-=E[j]; a6-=A[j] }
          if(s1>m1)m1=s1; if(s6>m2)m2=s6; if(e1>m3)m3=e1; if(e6>m4)m4=e6; if(a1>m5)m5=a1; if(a6>m6)m6=a6 }
        END { printf "peak\t%s\t%s\t%d\t%d\t%d\t%d\t%d\t%d\t%d\n", set, r, p, m1, m2, m3, m4, m5, m6 }'
    done
  done
done
# The most orders of one coin in a fixed 10-minute window (the exchange's ratio rules), `bound`, entries of both streams:
# `symbol bound range grid sends`.
for r in fj oct; do
  base=$ND/2026-02-01_2026-07-31; [ $r = fj ] || base=$ND/2026-10-01_2026-12-18-warm
  t=$(ls $base/ctx-db/*/ticks.tsv | tr '\n' ' ')
  for p in 0 250 500 750; do
    awk -F'\t' -v set=bound -v TICKS="$t" -v r=$r -v p=$p "$AWK"'
      c[$4, int($8/600000)] += n }
      END { for (k in c) if (c[k] > m) m = c[k]; printf "symbol\tbound\t%s\t%d\t%d\n", r, p, m }' $r/pass2/p$p/blow-orders.tsv
  done
done
