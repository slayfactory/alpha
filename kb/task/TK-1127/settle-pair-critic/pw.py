# critic: what the page's word can see (stored seen sums only; own bound, x 3 %, $ per T); model, not a result
import random, math
from math import comb
random.seed(7)
def tail(n,k,p): return sum(comb(n,i)*p**i*(1-p)**(n-i) for i in range(k,n+1))
for n,k in ((36,27),(36,24),(48,36),(48,31),(48,44)):
    print(n,k,'chance at a half %.4f'%tail(n,k,.5),'seen when the true share is',{p:round(tail(n,k,p),2) for p in (.7,.72,.75,.8,.85,.9)})
sets={'x3 all 7 T':[224,-10,49,13,33,41,-65],'x3 without the BOB/PUMP T':[-10,49,13,33,41,-65],
      'x8 all 7 T':[313,15,84,38,-2,9,-10],'x8 without the BOB/PUMP T':[15,84,38,-2,9,-10]}
T={18:1.740,36:1.690,48:1.678}
for name,v in sets.items():
    for n in (18,36,48):
        c=[0,0,0,0,0]; N=5000
        for _ in range(N):
            s=[random.choice(v) for _ in range(n)]
            tot=sum(s); m=tot/n; sd=math.sqrt(sum((z-m)**2 for z in s)/(n-1))
            a=tot-max(s)>0; b=sum(z>0 for z in s)>=math.ceil(.75*n); d=m-T[n]*sd/math.sqrt(n)>0
            c[0]+=a; c[1]+=b; c[2]+=d; c[3]+=a and b and d; c[4]+=a and d
        print(name,'n',n,'mean %.0f'%(sum(v)/len(v)),'(1) %.2f (2) %.2f (3) %.2f  all three %.2f  (1)+(3) %.2f'%tuple(z/N for z in c))
