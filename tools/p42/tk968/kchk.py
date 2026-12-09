import csv,json,math,numpy as np,collections
M=[json.loads(l) for l in open("/data/tk955/win/meta.jsonl")]
K={int(r["i"]):r for r in csv.DictReader(open("/data/tk968/fix/scan.tsv"),delimiter="\t")}
c=collections.Counter(); bad=[]
for i,r in K.items():
    if r["k"] in ("","None") or int(r["k"])==1: continue
    m=M[i]; k=int(r["k"]); g=float(r["tick"]); L=float(m["L"])
    try: z=np.load("/data/tk955/win/n/%s-%s.npz"%(m["sym"],m["anchor"]))
    except Exception: c["nofile"]+=1; continue
    n=z["norm1"].shape[1]; Df=math.ceil(0.01*L/g)+2; Dc=math.ceil(0.01*L/(k*g))+2
    n1=z["norm1"][:, :10*k]
    off=[d for d in range(1,n1.shape[1]) if d%k]
    zero=float((n1[:, off]==0).mean()) if off else float("nan")
    grp="fine" if abs(n-1-Df)<=1 else "coarse" if abs(n-1-Dc)<=1 else "other"
    c[grp]+=1
    if grp!="fine": bad.append((i,m["sym"],m["day"],m["ev"],m["out"],k,g,n,Df,Dc,round(zero,2)))
    else: c[("fine, off-grid zero share < 0.9", zero<0.9)]+=1
print(c)
for b in bad: print(b)
