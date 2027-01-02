#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/stop-limit.md`, srv: prints what `stop-limit.sh` wrote, as shares and rows; computes no
# trading number. usage: stop-limit-read.sh s1|s2
cd /root/tk1129-stop
mode=$1
echo "== age of the extreme at version 4's bounce: span kind side n noblow, share <= 0 4 7 10 15 25 50 ms"
awk -F"\t" '$2=="age"{k=$1" "$3" "$4; a=$5+0; n=$6; if(a<0){no[k]+=n; next} t[k]+=n; if(a==0)c0[k]+=n; if(a<=4)c4[k]+=n; if(a<=7)c7[k]+=n; if(a<=10)c10[k]+=n; if(a<=15)c15[k]+=n; if(a<=25)c25[k]+=n; if(a<=50)c50[k]+=n}
  END{for(k in t){m=t[k]; printf "%s %d %d | %.1f %.1f %.1f %.1f %.1f %.1f %.1f\n",k,m,no[k],100*c0[k]/m,100*c4[k]/m,100*c7[k]/m,100*c10[k]/m,100*c15[k]/m,100*c25[k]/m,100*c50[k]/m}}' $mode-count.tsv | sort
echo "== sticks and plain outcomes"
awk -F"\t" '$2=="stick"||$2=="plain"{k=$1; for(i=2;i<=NF-3;i++)k=k" "$i; print k, $(NF-2)}' $mode-count.tsv
echo "== rows: arm span side fall% rr usd lots"
for f in g/*.tsv; do
  n=${f#g/}; n=${n%.tsv}
  case $mode in s1) case $n in m-*|s1-*|q-*|V*) ;; *) continue ;; esac ;; s2) case $n in s2-*) ;; *) continue ;; esac ;; esac
  awk -F"\t" -v n="${n%.*}" -v s="${n##*.}" '$1=="row"{print n, s, $4, $7, $9, $10, $12}' $f
done
