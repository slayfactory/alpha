# Glue: my own fills.tsv, D 1 % at 4 ms: what one account can take, by the windows of the step that this D uses (0.2 %); the distance at the fill
# w10.tsv of v4: 1 window 2 all .1 3 all .2 4 all .1 spaced 5 top20 .2 6 top10 .2 7 top5 .2 8 top3 .2 9 top20 .1 spaced
BEGIN{FS=OFS="\t"; while((getline l < "coins.txt")>0)rk[l]=++nr; while((getline l < W)>0){split(l,a,"\t"); a2[a[1]]=a[3]; t2[a[1]]=a[5]; t1[a[1]]=a[9]}}
$1!=4||$16==1||$5!="F"||$11>1000{next}
{n++; w=int($3/10000); m=($13<500?$13:500); g=($9>-0.5); if(a2[w]>300)oa++; if(rk[$2]<=20){k++; km+=m; ke+=m*$8/100; if(t2[w]>300)o2++; else{q++; qm+=m; qe+=m*$8/100; if($13>=500){if(g)qg++; else qb++} if(w!=lw)lone++; lw=w} if(t1[w]>300)o1++} L=($8<0.37)?1:($8<0.5)?2:($8<0.8)?3:4; c[L]++; cm[L]+=m; ce[L]+=m*$8/100; cg[L]+=g}
END{print "fills",n,"in crowded windows, 38 coins, step 0.2 %",oa; print "top 20:",k,"crowded at 0.2 %",o2+0,"left",q,"(at 0.1 % as I read it before:",o1,"crowded)","mean $",qm/q,"mean edge %",100*qe/qm,"500 $+: not gone",qg,"gone",qb; split("under .37|.37 - .5|.5 - .8|.8 and more",nm,"|"); for(i=1;i<=4;i++)print "edge",nm[i],c[i],"mean",100*ce[i]/cm[i],"$",cm[i],"not gone half of D",cg[i]}
