#!/bin/bash
# Glue: TK-1125 week 19 - 25.12, the gate before any new day is read: the engine's lots entered before 19.12.2026 00:00 UTC, line by line
# against the stored runs. Prints counts and the first differing lines of the seen days only. usage: gate.sh step|line|lots
set -eu
W=/data/tk1125/week1225; cd $W
CUT=1797638400000
old() { awk -F'\t' -v cut=$CUT 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; print; next} $h["t_in_ms"]<cut' "$1"; }
check() { # <name> <stored file> <new file>
  [ -f "$2" ] || { echo "$1: no stored file $2"; return; }
  old "$2" > g.a; old "$3" > g.b
  if cmp -s g.a g.b; then echo "$1: $(( $(wc -l < g.a) - 1 )) lots equal"
  else echo "$1: DIFFER stored $(( $(wc -l < g.a) - 1 )) new $(( $(wc -l < g.b) - 1 )), lines $(diff g.a g.b | grep -c '^[<>]')"; diff g.a g.b | head -4 | cut -c1-300; fi
}
if [ $1 = step ]; then
  for p in 0 500 250 750; do
    mkdir -p stored/s3404; awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) if($i=="cell") c=i; print; next} $c==3404' stored/tk1125-reject-sn/p$p/fills.tsv > stored/s3404/p$p.tsv
    check "3404 1x grid $p" stored/s3404/p$p.tsv x1/p$p/fills.tsv
    awk -F'\t' 'BEGIN{OFS="\t"} NR==1{print; next} $1==1504{$1=3404; print}' stored/tk1125-reject-run/p$p/rr-lots.tsv > stored/s3404/rr.tsv
  done
  check "3404 2x grid 0" /data/tk1125/one-clock/x2/p0/fills.tsv x2/p0/fills.tsv
elif [ $1 = lots ]; then
  # the reader's lots (key, entry, stop, exit, size and $) of each book, sorted by key: stored `lots.tsv` against the new one
  pick() { awk -F'\t' -v cut=$CUT 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; next} $h["t_in_ms"]<cut{print $h["phase"]"|"$h["job"]"|"$h["coin"]"|"$h["pos"]"|"$h["lot"]"|"$h["sd"]"|"$h["t_in_ms"]"\t"$h["p_in"]"\t"$h["stop_px"]"\t"$h["t_out_ms"]"\t"$h["how"]"\t"$h["p_out"]"\t"$h["exit_known"]"\t"$h["size_usd"]"\t"$h["usd_real"]}' "$1" | sort; }
  lots() { # <name> <stored> <new>
    pick "$2" > g.a; pick "$3" > g.b
    # a row differs when a text differs or a number differs by more than 1e-6 of itself
    awk -F'\t' 'NR==FNR{a[$1]=$0; next} {if(!($1 in a)){extra++; next} split(a[$1],o,"\t"); d=0; for(i=2;i<=NF;i++){x=$i+0; y=o[i]+0; t=(x<0?-x:x); if($i!=o[i] && ((x-y)>1e-6*(t+1) || (y-x)>1e-6*(t+1))) d=d" "i} if(d!="0"){n++; known[$7]++; cols[d]++} else eq++; delete a[$1]}
      END{for(k in a) gone++; printf "equal %d, differ %d (exit_known 0: %d), only stored %d, only new %d", eq, n, known[0], gone, extra; for(c in cols) printf " | columns%s: %d", substr(c,2), cols[c]; print ""}' g.a g.b | sed "s#^#$1: #"
  }
  for k in f1 f2 r1/last r2/last; do lots "3404 $k" /data/tk1125/one-clock/out/$k/lots.tsv out/$k/lots.tsv; done
  lots "504" /data/tk1125/site-whole/lots.tsv site-whole/lots.tsv
else
  for p in 0 250 500 750; do check "wait run grid $p" /data/tk1125/line-wait/run/p$p/fills.tsv line-wait/run/p$p/fills.tsv; done
fi
rm -f g.a g.b
