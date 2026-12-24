# Glue: H-539 look, R a lot by blow class and time to the fill; joins stored tables, decides only whether a Rust pass is worth it
D=/data/tk1125/recheck
awk -F'\t' '
FILENAME ~ /days.tsv/ {st[$2" "$3]=$5; next}
FILENAME ~ /blow-orders/ { if($1>=1700 && $1<=1702 && $11=="filled") o[$1" "$2" "$4" "$10" "$5]=$15" "($10-$9); next}
($2>=1700&&$2<=1702) && $5!="LYNUSDT" { k=$2" "$3" "$5" "$10" "$8; if(!(k in o)){miss++; next}
  split(o[k],x," "); day=int($10/86400000)-1; s=st[$5" "day]; if(s=="") s=st[$5" "day+1];
  fine=(s!="" && s/1e8/$11<0.0001); r=$23/5; b=x[1]<0?-x[1]:x[1];
  bc=(b<4)?"3-4":(b<5?"4-5":(b<7?"5-7":"7+")); d=x[2]<=4?"a<=4":(x[2]<=20?"b5-20":(x[2]<=1000?"c21-1000":"d>1000"));
  for(z=0;z<=fine;z++) for(w=0;w<2;w++){ g=$2" "(z?"FINE":"ALL ")" "(w?"3-5":bc)" "d; if(w&&b>=5)continue; if(w&&x[2]<=20)g=$2" "(z?"FINE":"ALL ")" 3-5 <=20";
    n[g]++; a[g]+=r; bb[g]+=r*r; if(r>0)win[g]++; cd[g"|"$5]+=r; if($8>0)L[g]+=r; dd[g"|"int($10/86400000)]+=r }
}
END{print "no order",miss+0; for(y in dd){split(y,q,"|"); if(dd[y]>bd[q[1]])bd[q[1]]=dd[y]; days[q[1]]++} for(y in cd){split(y,q,"|"); if(cd[y]>bc2[q[1]])bc2[q[1]]=cd[y]; coins[q[1]]++}
 for(g in n){ mean=a[g]/n[g]; sd=sqrt(bb[g]/n[g]-mean*mean); printf "%s | lots %.1f | R %.1f | a lot %.2f | naive se %.2f | won %.0f%% | no best coin %.1f, no best day %.1f | coins %d days %d | side+1 %.1f\n", g, n[g]/4, a[g]/4, mean, sd/sqrt(n[g]/4), 100*win[g]/n[g], (a[g]-bc2[g])/4, (a[g]-bd[g])/4, coins[g], days[g], L[g]/4}}' /data/tk1125/blow-elsewhere/days.tsv $D/run/p0/blow-orders.tsv $D/run/p250/blow-orders.tsv $D/run/p500/blow-orders.tsv $D/run/p750/blow-orders.tsv $D/walk.tsv | sort
