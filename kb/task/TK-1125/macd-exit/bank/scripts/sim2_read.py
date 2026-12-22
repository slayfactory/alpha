import numpy as np,pandas as pd
A=pd.read_pickle("sim2a.pkl"); B=pd.read_pickle("sim2b.pkl"); rng=np.random.default_rng(1)
def line(D,x,bs,ix):
    f=D.groupby(x.b).sum().reindex(bs,fill_value=0).values/4; q=np.quantile(f[ix].sum(1),(.025,.975)); s=lambda m:D[m].sum()/4
    return f"{s(D==D):+6.0f} [{q[0]:+.0f}..{q[1]:+.0f}] | "+" ".join(f"{s(x.job==j):+.0f}" for j in sorted(x.job.unique()))+f" | L {s(x.sd>0):+.0f} S {s(x.sd<0):+.0f} | ph "+" ".join(f"{D[x.phase==p].sum():+.0f}" for p in (0,250,500,750))
for z in (A,B): z["b"]=(z.t0+4*3600000)//86400000//3
bs=sorted(A.b.unique()); ix=rng.integers(0,len(bs),(2000,len(bs)))
print("(A) leaving by a resting order at the exit signal: gain against leaving by market"); V=[c for c in A if "|" in c]
for ce in (4034,4005):
    x=A[A.cell==ce]; print(f"\ncell {ce}: {len(x)/4:.0f}, book {x.base.sum()/4:+.0f} | spread at the exit, bps, median {x.half.median():.1f} | how:",x.how.value_counts().div(4).round().to_dict())
    for v in V: D=x[v]-x.base; print(f"  {v:14s} {line(D,x,bs,ix)} | 6+ {D[x.n1>=6].sum()/4:+.0f}")
print("\n(B) entries, one 500 $ order an event; events",len(B)/4); names=[c for c in B if "|" in c and not c.endswith("hold") and c.endswith("|6")]
for n in names:
    b=n[:-2]
    for s in ("6","12"):
        c=f"{b}|{s}"; x=B[B[c].notna()]; w=x[c]; print(f"  {b:55s} MACD {s:2s} {len(x)/4:5.0f} trades, {w.mean():+.3f} $ each, wr {(w>0).mean():.0%}, worst 1 % {w.quantile(.01):+.1f} | {line(w,x,bs,ix)} | after 6+ blows {w[x.n1>=6].sum()/4:+.0f} ({(x.n1>=6).sum()/4:.0f})")
