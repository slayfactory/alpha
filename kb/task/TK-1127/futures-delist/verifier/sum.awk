BEGIN{FS="\t"} $1!="ROW"||$4>="2026"{next}
{ sh=($4=="2025-11-23"||$4=="2025-12-11"); if(sh){S[$2]+=$6;SN[$2]++;next}
  told=($4=="2025-01-15")?"up":$3; add("told " told,$2,$4,$6,$5); add("right " $3,$2,$4,$6,$5) }
function add(w,r,d,x,n, k){k=w SUBSEP r; if(!(k in c))ord[++o]=k; c[k]++; s[k]+=x; np[k]+=n; if(x>0)p[k]++; v[k,c[k]]=x; if(!(k in mx)||x>mx[k])mx[k]=x; if(!(k in mn)||x<mn[k])mn[k]=x; if(d<"2025-02"){a[k]+=x;an[k]++;if(x>0)ap[k]++}else{b[k]+=x;bn[k]++;if(x>0)bp[k]++}}
END{for(i=1;i<=o;i++){k=ord[i];split(k,q,SUBSEP);t=0;top=0;dp=0;bi=1;for(j=1;j<=c[k];j++){t+=v[k,j];if(t>top)top=t;if(t-top<dp)dp=t-top;x=v[k,j];y=v[k,bi];if((x<0?-x:x)>(y<0?-y:y))bi=j} m=t/c[k];e=0;for(j=1;j<=c[k];j++)e+=(v[k,j]-m)^2;
 printf "%-11s %-15s posts %2d pairs %2d mean %+.2f sum %+.2f above0 %d best %+.2f worst %+.2f fall %.2f wo.largest %+.2f t %+.2f | to Jan25 %d: %+.2f (%d) | after %d: %+.2f (%d)\n",q[1],q[2],c[k],np[k],m,t,p[k],mx[k],mn[k],dp,(t-v[k,bi])/(c[k]-1),m/sqrt(e/(c[k]-1)/c[k]),an[k],an[k]?a[k]/an[k]:0,ap[k],bn[k],bn[k]?b[k]/bn[k]:0,bp[k]}
 for(r in S)if(r~/page/)print "short hour",SN[r],S[r]/SN[r]}
