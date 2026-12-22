import pandas as pd,numpy as np,sys
D=pd.read_pickle("react.pkl"); J=sorted(D.job.unique()); D["b"]=(D.t0+4*3600000)//86400000//3; bs=sorted(D.b.unique()); ix=np.random.default_rng(1).integers(0,len(bs),(2000,len(bs)))
for X in sorted(D.X.unique()):
    for la in sorted(D.la.unique()):
        for dp in sorted(D.dp.unique()):
            for ke in (1000,3000):
                x=D[(D.X==X)&(D.la==la)&(D.dp==dp)&(D.wait<=ke)]
                if len(x)<50: continue
                for k in ("6","12","20"):
                    v=x[k+"|usd"]; f=v.groupby(x.b).sum().reindex(bs,fill_value=0).values; q=np.quantile(f[ix].sum(1),(.025,.975)); s=lambda m:v[m].sum()
                    w=np.sort(v.values)[::-1]
                    print(f"X {X:.0%} la {la:3d} deeper {dp:.1%} keep {ke//1000} s MACD {k:2s} | {len(x):5d} trades {v.mean():+.2f} $ wr {(v>0).mean():.0%} | {v.sum():+6.0f} [{q[0]:+.0f}..{q[1]:+.0f}] | "+" ".join(f"{s(x.job==j):+.0f}" for j in J)+f" | L {s(x.sd>0):+.0f} S {s(x.sd<0):+.0f} | no top 5: {w[5:].sum():+.0f} | worst {v.min():.0f} MPU 1 % {x[k+'|mae'].quantile(.01)/100:.0f} %")
