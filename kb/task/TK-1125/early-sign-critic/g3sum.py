import json,sys
R=[json.loads(l[5:]) for l in open(sys.argv[1]) if l.startswith("JSON")]
print(len(R),[len(r) for r in R])
from collections import defaultdict
for b in ("no part","limit part"):
  for sd in ("0","1","-1"):
    c=defaultdict(lambda:[0,0,0,0,0]); 
    for k,(d,f,s) in R[0].items():
        p=k.split("|")
        if p[0]!=b or p[1]!=sd: continue
        d2,f2,s2=R[1][k]; u=p[4]+" "+p[5] ; c[u][0]+=1; c[u][1]+=d>0; c[u][2]+=d2>0; c[u][3]+=(d>0 and d2>0); c[u][4]+=(d>0 and d2>0 and f<=0 and f2<=0)
    print("==",b,sd)
    for u,v in c.items(): print(f"  {u:32} rows {v[0]:3} | $ above: fj {v[1]:3} od {v[2]:3} both {v[3]:3} both and fall not larger {v[4]:3}")
    top=sorted((k for k in R[0] if k.split("|")[:2]==[b,sd]),key=lambda k:-min(R[0][k][0]/20,R[1][k][0]/8))[:12]
    for k in top: print("    ",k,R[0][k],R[1][k])
