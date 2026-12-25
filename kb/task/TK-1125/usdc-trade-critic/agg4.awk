# Glue: my own fills.tsv sorted by time: how many come together, how they lie in days, the pierced orders without a print, the windows over the limit
BEGIN{FS=OFS="\t"; while((getline l < "coins.txt")>0){rk[l]=++nr}; while((getline l < "w10.tsv")>0){split(l,a,"\t"); for(i=2;i<=8;i++)w[a[1],i]=a[i]}}
$1!=z||$16==1{next}
$5=="T1"{key=$2 $4; if($3-lt[key]>1000||!(key in lt)){te++; tk[key]=te; ts[te]=$3; tc[te]=key; tb[te]=$8; day=int($3/86400000)-20726; td[day]++} if($8<tb[tk[key]])tb[tk[key]]=$8; lt[key]=$3; tl[tk[key]]=$3; next}
$5!="F"||$11>1000{next}
{n++; key=$2 $4; ff[key]=ff[key] " " $3; st=($9>-0.125&&$9<0.125&&$10>-0.125&&$10<0.125); bad=($9<=-0.25); if(n>1&&$3-pt<=8&&$2!=pc)tog++; if(int($3/1000)!=ps){sec++; if(bad)fb++; if(st)fs++} ps=int($3/1000); pt=$3; pc=$2; b8[int($3/8)]++; s1[ps]++;
 d=int($3/86400000)-20726; bl=int((d+2)/3); Bn[bl]++; Dn[d]++; Cd[$2,d]++; Cn[$2]++; if(st){Bs[bl]++; Ds[d]++; Cs[$2]++}
 tt=int($3/10000); for(i=2;i<=8;i++){lim=300; if((i==5&&rk[$2]>20)||(i==6&&rk[$2]>10)||(i==7&&rk[$2]>5)||(i==8&&rk[$2]>3))continue; nn[i]++; ns[i]+=st; nb[i]+=bad; if(w[tt,i]>lim){wn[i]++; wss[i]+=st; wb[i]+=bad}}}
function neff(a,  k,s,q,mx){s=q=mx=0; for(k in a){s+=a[k];q+=a[k]*a[k]; if(a[k]>mx)mx=a[k]} return sprintf("%.1f (largest %d of %d)",s*s/q,mx,s)}
END{print "fills",n,"seconds",sec,"first of its second: stood",fs,"gone .25+",fb,"come within 8 ms after another coin's",tog; for(k in s1)if(s1[k]>m1)m1=s1[k]; for(k in b8)if(b8[k]>m8)m8=b8[k]; print "most in one 8 ms",m8,"in one second",m1;
 print "worth of blocks",neff(Bn),"days",neff(Dn),"coin-days",neff(Cd),"coins",neff(Cn); print "stood: blocks",neff(Bs),"days",neff(Ds),"coins",neff(Cs);
 for(e=1;e<=te;e++){h=0; q=split(ff[tc[e]],v," "); for(i=1;i<=q;i++)if(v[i]>=ts[e]-1000&&v[i]<=tl[e]+1000){h=1;break} if(h)wp++; else{np++; se+=tb[e]; if(tb[e]<-0.25)np25++; if(tb[e]<-0.5)np5++}} print "pierced by over .1 %, episodes a coin and side 1 s apart",te,"with a print fill within 1 s",wp+0,"without",np,"their first/worst depth mean %",se/np,"over .25",np25+0,"over .5",np5+0;
 split("x all .1|all .2|all .1 spaced 8 ms|top 20 spaced|top 10 spaced|top 5 spaced|top 3 spaced",nm,"|"); for(i=2;i<=8;i++)print "set",nm[i-1],"fills",nn[i],"stood",ns[i],"gone",nb[i],"| in 10 s over 300: fills",wn[i]+0,"stood",wss[i]+0,"gone",wb[i]+0}
