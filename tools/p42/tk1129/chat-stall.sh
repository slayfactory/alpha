#!/bin/bash
# Glue: TK-1129 chat-checks item 3: does our machine stall at a fixed second of the minute or minute of the hour? Counts the
# bot's own `lines-` (per second and line) and `minutes-` files; usage: chat-stall.sh <dir with them>
cd "$1"
# one row a second: day time second worst_sock_max worst_sock_p99 prints
for f in lines-*.tsv; do d=${f#lines-}; awk -F'\t' -v d=${d%.tsv} 'FNR>1 { k=$1; if ($15+0>m[k]) m[k]=$15; if ($14+0>p[k]) p[k]=$14; n[k]+=$5 }
  END { for (k in m) { split(k,t,":"); printf "%s %s %d %d %d %d\n", d, k, t[3], m[k], p[k], n[k] } }' $f; done > sec.txt
q() { sort -n | awk -v f=$1 '{a[NR]=$1} END{print a[int(NR*f)]}'; }
tm=$(cut -d' ' -f4 sec.txt | q 0.99); tp=$(cut -d' ' -f5 sec.txt | q 0.99); tn=$(cut -d' ' -f6 sec.txt | q 0.99)
echo "seconds $(wc -l < sec.txt); top 1 %: sock_max > $tm us, sock_p99 > $tp us, prints > $tn"
# by second of the minute: how often it is in the top 1 %, z against the all-seconds share (60 tries: z > 3.3 = beyond chance)
awk -v tm=$tm -v tp=$tp -v tn=$tn '{s=$3; N[s]++; A++; if($4>tm){x[s]++;X++} if($5>tp){y[s]++;Y++} if($6>tn){w[s]++;W++}}
 END{ p=X/A; q=Y/A; r=W/A; for(s=0;s<60;s++){
   zx=(x[s]-N[s]*p)/sqrt(N[s]*p*(1-p)); zy=(y[s]-N[s]*q)/sqrt(N[s]*q*(1-q)); zw=(w[s]-N[s]*r)/sqrt(N[s]*r*(1-r))
   if(zx>3.3||zy>3.3||zw>3.3) printf "second %02d: n %d, sock_max top %d (z %.1f), sock_p99 top %d (z %.1f), prints top %d (z %.1f)\n",s,N[s],x[s],zx,y[s],zy,w[s],zw }
   printf "expected per second: %.0f %.0f %.0f\n", A/60*p, A/60*q, A/60*r }' sec.txt
awk '{print $3, $4}' sec.txt | sort -k1,1n -k2,2n | awk '{v[$1,++c[$1]]=$2} END{for(s=0;s<60;s++) print v[s,int(c[s]/2)], s}' | sort -n | sed -n '1p;58,60p' | tr '\n' ';'; echo
for f in minutes-*.tsv; do awk -F'\t' 'FNR>1{split($1,t,":"); printf "%d %s %s\n", t[2], $12, $14}' $f; done > min.txt
a=$(cut -d' ' -f2 min.txt | q 0.95); b=$(cut -d' ' -f3 min.txt | q 0.95)
echo "minutes $(wc -l < min.txt); top 5 %: inside_p99 > $a us, inside_max > $b us"
awk -v a=$a -v b=$b 'function tail(k,n,p,   i,c,t){ if(k<1) return 1; c=(1-p)^n; t=c; for(i=1;i<k;i++){c*=(n-i+1)/i*p/(1-p); t+=c} return 1-t}
 {N[$1]++; A++; if($2>a){x[$1]++;X++} if($3>b){y[$1]++;Y++}}
 END{mu=mv=2; for(m=0;m<60;m++){u=tail(x[m],N[m],X/A); v=tail(y[m],N[m],Y/A); if(u<mu){mu=u;um=m} if(v<mv){mv=v;vm=m}}
   printf "smallest p of 60 minutes: p99 %.4f (minute %d, %d of %d), max %.4f (minute %d, %d of %d); needed < %.4f\n",mu,um,x[um],N[um],mv,vm,y[vm],N[vm],0.05/60}' min.txt
for at in 02:41 03:50; do
  c=$((10#${at%:*}*60+10#${at#*:}))
  for side in before after; do
    if [ $side = before ]; then lo=$((c-30)); hi=$((c-1)); else lo=$((c+1)); hi=$((c+30)); fi
    awk -v lo=$lo -v hi=$hi '$1=="2027-01-02"{split($2,t,":"); k=t[1]*60+t[2]; if(k>=lo&&k<=hi) print $4, $5}' sec.txt > S.txt
    awk -F'\t' -v lo=$lo -v hi=$hi 'FNR>1{split($1,t,":"); k=t[1]*60+t[2]; if(k>=lo&&k<=hi) print $12, $14}' minutes-2027-01-02.tsv > M.txt
    echo "$at $side (n $(wc -l < S.txt)/$(wc -l < M.txt)): sock_max p50 $(cut -d' ' -f1 S.txt | q 0.5) p90 $(cut -d' ' -f1 S.txt | q 0.9), sock_p99 p50 $(cut -d' ' -f2 S.txt | q 0.5), inside_p99 p50 $(cut -d' ' -f1 M.txt | q 0.5), inside_max p50 $(cut -d' ' -f2 M.txt | q 0.5)"
  done
done
