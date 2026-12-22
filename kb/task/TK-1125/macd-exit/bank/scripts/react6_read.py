import pandas as pd,numpy as np
D=pd.read_pickle("react6.pkl"); J=sorted(D.job.unique()); rng=np.random.default_rng(1)
for (X,kind,Z,H),G in D.groupby(["X","kind","Z","H"]):
    print(f"\n## X {X:.0%} {'clock 300 ms, 5 s' if kind=='T' else f'bounce {Z:.2%}, lives to {H:.0%} back'}")
    for (ex,Y),x in G.groupby(["ex","Y"]):
        u=x.usd; b=u.groupby(((x.t0+14400000)//86400000)//3).sum().values; lo,hi=np.percentile(rng.choice(b,(2000,len(b))).sum(1),[2.5,97.5]); m=u.groupby(x.job).sum().reindex(J,fill_value=0)
        print(f"{ex:5s} stop {'none' if Y>1 else f'{Y:.0%}':5s}| {len(x):4d} {u.mean():+.2f} $ wr {(u>0).mean():.0%} | {u.sum():+6.0f} [{lo:+.0f}..{hi:+.0f}] | "+" ".join(f"{v:+.0f}" for v in m)+f" | L {u[x.sd==1].sum():+.0f} S {u[x.sd==-1].sum():+.0f} | MPP {x.mfe.mean()/100:.1f} % MPU {x.mae.mean()/100:.1f} % worst 1 % {x.mae.quantile(.01)/100:.0f} %, worst {u.min():.0f} $")
