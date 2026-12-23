import pandas as pd,numpy as np; from gtag import tag
D=tag(pd.read_pickle("react4.pkl")); D=D[D.gate]; J=sorted(D.job.unique()); D["b"]=(D.t0+4*3600000)//86400000//3; bs=sorted(D.b.unique()); ix=np.random.default_rng(1).integers(0,len(bs),(2000,len(bs)))
def line(nm,x,k):
    v=x[k]; f=v.groupby(x.b).sum().reindex(bs,fill_value=0).values; q=np.quantile(f[ix].sum(1),(.025,.975)); s=lambda m:v[m].sum(); print(f"{nm:44s} | {len(x):5d} {v.mean():+.2f} $ wr {(v>0).mean():.0%} | {v.sum():+6.0f} [{q[0]:+.0f}..{q[1]:+.0f}] | "+" ".join(f"{s(x.job==j):+.0f}" for j in J)+f" | L {s(x.sd>0):+.0f} S {s(x.sd<0):+.0f} | MPU 1 % {x.mae.quantile(.01)/100:.0f} %")
for X in (.03,.04):
    print(f"\n## X {X:.0%}")
    for nm,x in D[D.X==X].groupby("nm",sort=False):
        if len(x)>=60: line(nm,x,"usd")
    for nm in ("bid 50 ms -0.5%","bid 100 ms -0.5%","bid 50 ms -1.0%","bid 250 ms -0.5%"):
        x=D[(D.X==X)&(D.nm==nm)]
        for g in (.25,.5,.75,1.): line(f"{nm}, resting target {g:.0%} back",x,f"usd{g}")
