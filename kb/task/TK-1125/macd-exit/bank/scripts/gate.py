# TK-1125: the ladder-free entry on all coins, split by what the engine's selector knew at that second: inside a window (2 h after a known wick), hour rank of the coin 1..25, a known wick in the last 24 h
import pandas as pd,numpy as np,sys
T0=int(sys.argv[1]); H=3600000; D=pd.read_pickle("react3.pkl"); J=sorted(D.job.unique()); C="/data/tk1125/retune-v3/ctx/one"; rk={};tk={};wn={}
for b in ("2026-10","2026-11","2026-12"):
    for l in open(f"{C}/{b}/rank.tsv"): s,v=l.rstrip("\n").split("\t"); rk[s]=np.array(v.split(","),int)
    for l in open(f"{C}/{b}/tk.tsv"): s,v=l.rstrip("\n").split("\t"); tk[s]=np.unique(np.r_[tk.get(s,np.zeros(0,np.int64)),np.array(v.split(","),np.int64)])
    w=pd.read_csv(f"{C}/{b}/windows.tsv",sep="\t")
    for s,g in w.groupby("sym"): wn.setdefault(s,[]).append(g[["D","wend"]].values)
wn={s:np.concatenate(v) for s,v in wn.items()}; U=D[["coin","t0"]].drop_duplicates().reset_index(drop=True); r=[]
for c,t in U.itertuples(index=False):
    h=(t-T0)//H; x=rk.get(c); rank=int(x[h]) if x is not None and 0<=h<len(x) else -1; k=tk.get(c); w24=int(((k<=t)&(k>t-24*H)).sum()) if k is not None else -1; q=wn.get(c); win=bool(((q[:,0]<=t)&(q[:,1]>t)).any()) if q is not None else False; r.append((rank,w24,win))
r=np.array(r); U["rank"]=r[:,0]; U["w24"]=r[:,1]; U["win"]=r[:,2].astype(bool); D=D.merge(U,on=["coin","t0"]); D.to_pickle("react3g.pkl"); D["b"]=(D.t0+4*H)//86400000//3; bs=sorted(D.b.unique()); ix=np.random.default_rng(1).integers(0,len(bs),(2000,len(bs)))
def line(nm,x,k="12"):
    if len(x)<20: print(f"{nm:44s} | {len(x)}"); return
    v=x[k+"|usd"]; f=v.groupby(x.b).sum().reindex(bs,fill_value=0).values; q=np.quantile(f[ix].sum(1),(.025,.975)); s=lambda m:v[m].sum(); w=np.sort(v.values)[::-1]; bc=v.groupby(x.coin).sum().max()
    print(f"{nm:44s} | {len(x):5d} {v.mean():+.2f} $ wr {(v>0).mean():.0%} | {v.sum():+6.0f} [{q[0]:+.0f}..{q[1]:+.0f}] | "+" ".join(f"{s(x.job==j):+.0f}" for j in J)+f" | L {s(x.sd>0):+.0f} S {s(x.sd<0):+.0f} | w/o top 10 {w[10:].sum():+.0f}, w/o top coin {v.sum()-bc:+.0f} | coins {x.coin.nunique()} | MPU 1 % {x[k+'|mae'].quantile(.01)/100:.0f} %")
print("events tagged",len(U),"rank known",(U['rank']>0).mean().round(2),"in window",U.win.mean().round(2))
for X,la,dp in ((.03,50,.005),(.03,100,.01),(.04,50,.005),(.04,100,0),(.04,100,.005),(.04,100,.01),(.04,250,.005),(.05,100,.005)):
    x=D[(D.X==X)&(D.la==la)&(D.dp==dp)]; print(f"\n## X {X:.0%} delay {la} deeper {dp:.1%}"); a=x["rank"].between(1,25); line("inside a window and rank 1-25 (the gate)",x[x.win&a]); line("inside a window, rank worse",x[x.win&~a]); line("outside a window, rank 1-25",x[~x.win&a]); line("outside, rank worse or unknown",x[~x.win&~a])
    if (X,la,dp)==(.04,100,.005):
        for lo,hi in ((1,10),(11,25),(26,60),(61,150),(151,999),(-1,0)): line(f"   rank {lo}..{hi}",x[x["rank"].between(lo,hi)])
        for lo,hi in ((1,1),(2,3),(4,9),(10,999),(0,0),(-1,-1)): line(f"   known wicks in 24 h {lo}..{hi}",x[x.w24.between(lo,hi)])
