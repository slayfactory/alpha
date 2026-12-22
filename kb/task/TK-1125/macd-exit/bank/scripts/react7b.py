import pandas as pd,numpy as np
D=pd.read_pickle("react7.pkl"); J=sorted(D.job.unique()); rng=np.random.default_rng(1); D=D[(D.wt<=5000)]
print("second order, the first one lives 5 s, stop from the average price awake at once")
for X in (.04,.05):
    for ex in ("p12","p6","flow"):
        for Y in (.03,.05):
            for d in (0,.005,.01,.02,.03):
                x=D[(D.X==X)&(D.ex==ex)&(D.Y==Y)&(D.D==d)]; u=x.usd; b=u.groupby(((x.t0+14400000)//86400000)//3).sum().values; lo,hi=np.percentile(rng.choice(b,(2000,len(b))).sum(1),[2.5,97.5]); m=u.groupby(x.job).sum().reindex(J,fill_value=0); print(f"X {X:.0%} {ex:4s} stop {Y:.0%} second {d:.1%} | {len(x)} (two {x.two.sum()}) | {u.sum():+.0f} [{lo:+.0f}..{hi:+.0f}] | "+" ".join(f"{v:+.0f}" for v in m)+f" | L {u[x.sd==1].sum():+.0f} S {u[x.sd==-1].sum():+.0f} | worst {u.min():.0f} $")
