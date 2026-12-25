# Glue: exact binomial sums for the record (chance and power); reads no market data
function lf(n, i,s){s=0;for(i=2;i<=n;i++)s+=log(i);return s}
function b(k,n,p){return exp(lf(n)-lf(k)-lf(n-k)+k*log(p)+(n-k)*log(1-p))}
function up(k,n,p, i,s){s=0;for(i=k;i<=n;i++)s+=b(i,n,p);return s}
# a yes: share at least 45 of 100 and share - z * se over 36 of 100
function pw(n,p,z, k,s,q){s=0;for(k=1;k<n;k++){q=k/n;if(q>=.45&&q-z*sqrt(q*(1-q)/n)>.36)s+=b(k,n,p)}return s}
function pd(n,a,c,z, i,j,s,x,y){s=0;for(i=0;i<=n;i++)for(j=0;j<=n;j++){x=i/n;y=j/n;if(x-y>=.15&&x-y-z*sqrt((x*(1-x)+y*(1-y))/n)>0)s+=b(i,n,a)*b(j,n,c)}return s}
BEGIN{printf "won by the title, up 8 of 12 against 1/3: %.4f; by the market, 9 of 15: %.4f; from h + 10 s 4 of 15: %.2f\n",up(8,12,1/3),up(9,15,1/3),up(4,15,1/3)
printf "h + 30 s, 10 / 5, paid 11 of 16 against 0.36: %.4f\n",up(11,16,.36)
print "power of «at least 45, band over 36»: pairs; z 1.96 (one word), 2.24 (first of two), 2.39 (first of three); true share 45 50 55 60 69"
split("20 23 30 40 60 75 90",N," ");split("45 50 55 60 69",P," ");for(i=1;i<=7;i++){o=N[i]":";for(z=1;z<=3;z++){o=o" |";for(j=1;j<=5;j++)o=o sprintf(" %3.0f",100*pw(N[i],P[j]/100,z==1?1.96:z==2?2.24:2.39))}print o}
printf "false yes at a true 36: 75 pairs %.1f of 100, 25 pairs %.1f\n",100*pw(75,.36,1.96),100*pw(25,.36,1.96)
printf "word 3, 45 pairs a half, z 2.39: true 48 / 33: %.0f; 55 / 25: %.0f; 50 pairs of both kinds a half, 48 / 33: %.0f of 100\n",100*pd(45,.48,.33,2.39),100*pd(45,.55,.25,2.39),100*pd(50,.48,.33,2.39)}
