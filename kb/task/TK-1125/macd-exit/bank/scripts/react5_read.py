import pandas as pd,numpy as np
D=pd.read_pickle("react5.pkl"); J=sorted(D.job.unique()); rng=np.random.default_rng(1)
for X in (.03,.04,.05):
    print(f"\n## X {X:.0%}")
    for kind in "AB":
        for K in (1000,5000,20000):
            for W in sorted(D.W.unique()):
                for dp in sorted(D[D.kind==kind].dp.unique()):
                    x=D[(D.X==X)&(D.kind==kind)&(D.W==W)&(D.dp==dp)&(D.wt<=K)]
                    if len(x)<40: continue
                    b=x.usd.groupby(((x.t0+14400000)//86400000)//3).sum().values; lo,hi=np.percentile(rng.choice(b,(2000,len(b))).sum(1),[2.5,97.5]); m=x.groupby("job").usd.sum().reindex(J,fill_value=0)
                    print(f"{kind} W {W:4d} ms -{dp:.2%} stands {K//1000:2d} s| {len(x):4d} {x.usd.mean():+.2f} $ wr {(x.usd>0).mean():.0%} | {x.usd.sum():+6.0f} [{lo:+.0f}..{hi:+.0f}] | "+" ".join(f"{v:+.0f}" for v in m)+f" | L {x.usd[x.sd==1].sum():+.0f} S {x.usd[x.sd==-1].sum():+.0f} | MPU 1 % {x.mae.quantile(.01)/100:.0f} %")
