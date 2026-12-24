# Glue: H-538 look, R a lot of the stored live lots by the state of the order; joins stored tables, decides only whether a Rust pass is worth it
D=/data/tk1125/thin-window/run-db
awk -F'\t' '
FILENAME ~ /days.tsv/ {st[$2" "$3]=$5; next}
FILENAME ~ /blow-orders/ { if($1==1504 && $11=="filled") o[$2" "$4" "$10" "$5]=$23" "($10-$9)" "$22" "$9-$8; next}
$2==1504 && $5!="LYNUSDT" { k=$3" "$5" "$10" "$8; m++; if(!(k in o)){miss++; next}
  split(o[k],x," "); day=int($10/86400000)-1; s=st[$5" "day]; if(s=="") s=st[$5" "day+1];
  fine=(s!="" && s/1e8/$11<0.0001); r=$23/5;
  c=(x[1]==1)?(x[2]<=4?"1 old, <=4 ms":"2 old, later"):(x[3]>0?"3 at the extreme, after a refusal":"4 at the extreme, first");
  q=(x[1]==1)?c:(x[2]<=4?"5 at the extreme <=4":"6 at the extreme later");
  for(z=0;z<=fine;z++){ t=(z?"FINE ":"ALL  "); for(w=1;w<=3;w++){ g=t (w==1?c:(w==2?"T total":"S split " q)); if(w==3&&x[1]==1)continue; n[g]++; a[g]+=r; b[g]+=r*r; if(r>0)win[g]++; if($12-$10<=1000&&r<0)qs[g]++; mo[g" "int(($10-1790812800000)/86400000/31)]+=r; cd[g" "$5]+=r }}
}
END{print "lots",m/4,"no order",miss/4; for(g in n){ mean=a[g]/n[g]; sd=sqrt(b[g]/n[g]-mean*mean); best=0; for(y in cd){ if(index(y,g" ")==1 && cd[y]>best)best=cd[y]}; printf "%s | lots %.1f | R %.1f | a lot %.2f | naive se %.2f | won %.0f%% | quick stops %.0f%% | without best coin %.1f\n", g, n[g]/4, a[g]/4, mean, sd/sqrt(n[g]/4), 100*win[g]/n[g], 100*qs[g]/n[g], (a[g]-best)/4}}' /data/tk1125/blow-elsewhere/days.tsv $D/p0/blow-orders.tsv $D/p250/blow-orders.tsv $D/p500/blow-orders.tsv $D/p750/blow-orders.tsv /data/tk1125/reject/read/walk.tsv | sort
