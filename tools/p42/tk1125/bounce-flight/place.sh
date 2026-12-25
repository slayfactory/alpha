#!/bin/bash
# Glue: TK-1125 H-582 (`kb/task/TK-1125/bounce-flight.md`), the place of the fill in the stick, both tips: `book stick-share` (H-571's build, as
# H-574's `life-flight/place.sh`) over the walked lots that read.sh left in /dev/shm, fine step and every contract. The lots are all walked
# ones, before the 500 $ limit. `live` = the 2 % bounce of the same flight. Computes nothing.
# systemd-run --unit=tk1125-bounce-flight-place --collect -p MemoryMax=24G bash /data/tk1125/bounce-flight/place.sh
set -eu
P=/data/tk1125/bounce-flight; W=/dev/shm/tk1125-bounce-flight; TICKS=/data/p42-tk599/tick-store
SHARE=/data/tk1125/mark-in-live/alpha-wickentry-tips.f1a0f103
md5sum $SHARE
specs=""
for d in 2 4 8 12 20; do
  for n in live:1504 b050:3001 b100:3002 b150:3003 b300:3004; do
    name=${n%:*}; id=${n#*:}
    for step in fine every; do
      out=$W/lots-$d-$name-$step.tsv
      awk -F'\t' -v id=$id -v step=$step 'BEGIN{OFS="\t"}
        FNR==NR{if(FNR>1) st[$2" "$3]=$5; next}
        FNR==1{for(i=1;i<=NF;i++) c[$i]=i; print "coin","sd","t_in_ms","t_out_ms","how","p_in","usd_real","phase"; next}
        $(c["cell"])==id{k=$(c["coin"])" "(int($(c["t_in_ms"])/86400000)-1); fine=(k in st) && st[k]/1e8/$(c["p_in"])<0.0001
          if(step=="fine" && !fine) next
          u=$(c["real_net_usd"]); if(u=="" || u=="NaN") {u=$(c["net_usd"]); miss++}
          print $(c["coin"]),$(c["sd"]),$(c["t_in_ms"]),$(c["t_out_ms"]),$(c["how"]),$(c["p_in"]),u,$(c["phase"])}
        END{if(miss) print id" "step": "miss" lots without a book price" > "/dev/stderr"}' /data/tk1125/blow-elsewhere/days.tsv $W/read/f$d/walk.tsv > $out
      specs="$specs --lots $step$d:$name:$out"
    done
  done
done
$SHARE book stick-share --sticks /data/tk1125/who-blow/marks25.tsv $specs --tape $TICKS --threads 6 --out $P/place
echo DONE
