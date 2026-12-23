# the engine's own gate at a moment: inside a window (2 h after a known wick) and the coin's hour rank 1..25
import numpy as np,pandas as pd
C="/data/tk1125/retune-v3/ctx/one"; T0=20434*86400000; H=3600000; rk={};wn={}
for b in ("2026-10","2026-11","2026-12"):
    for l in open(f"{C}/{b}/rank.tsv"): s,v=l.rstrip("\n").split("\t"); rk[s]=np.array(v.split(","),int)
    for s,g in pd.read_csv(f"{C}/{b}/windows.tsv",sep="\t").groupby("sym"): wn.setdefault(s,[]).append(g[["D","wend"]].values)
wn={s:np.concatenate(v) for s,v in wn.items()}
def gate(c,t):
    x=rk.get(c); q=wn.get(c); h=(t-T0)//H
    return x is not None and q is not None and 0<=h<len(x) and 1<=x[h]<=25 and bool(((q[:,0]<=t)&(q[:,1]>t)).any())
def tag(D): U=D[["coin","t0"]].drop_duplicates(); U["gate"]=[gate(c,t) for c,t in U.itertuples(index=False)]; return D.merge(U,on=["coin","t0"],how="left")
