import csv,json,math,numpy as np,collections
M=[json.loads(l) for l in open("/data/tk955/win/meta.jsonl")]
K={int(r["i"]):r for r in csv.DictReader(open("/data/tk968/fix/scan.tsv"),delimiter="\t")}
I={}
for l in open("/data/tk968/full/info.jsonl"):
    r=json.loads(l); I[r["i"]]=r
c=collections.Counter(); rows=[]
for i,r in K.items():
    if r["k"] in ("","None") or i not in I or "err" in I[i]: continue
    m=M[i]; k=int(r["k"]); g=float(r["tick"]); L=float(m["L"])
    z=np.load("/data/tk955/win/n/%s-%s.npz"%(m["sym"],m["anchor"]))
    n=z["norm1"].shape[1]; De=0.01*L/g+2
    ratio=(n-1)/De
    dc=(n-1)//k  # coarse distances available
    grp=("k=1" if k==1 else "k>1", m["day"][:4])
    c[grp+("all",)]+=1
    if ratio<0.5: c[grp+("D<half",)]+=1
    if dc<10: c[grp+("<10 coarse dist",)]+=1; rows.append((i,m["sym"],m["day"],m["ev"],m["out"],k,n,round(ratio,2),dc))
for k_,v in sorted(c.items()): print(k_,v)
for r in rows: print(r)
