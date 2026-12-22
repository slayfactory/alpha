import pandas as pd,numpy as np
D=pd.read_pickle("react6.pkl"); D["mae"]*=D.sd; D["mfe"]*=D.sd; J=sorted(D.job.unique()); rng=np.random.default_rng(1); f=lambda x:" ".join(f"{v:+.0f}" for v in x.groupby("job").usd.sum().reindex(J,fill_value=0))
print("(1) sums, $: rows = entry, columns = exit; stop 3 % / 5 % / none")
for (X,kind,Z,H),G in D.groupby(["X","kind","Z","H"]):
    s=G.groupby(["ex","Y"]).usd.sum(); n=len(G)//30; print(f"X {X:.0%} {'clock' if kind=='T' else f'bounce {Z:.2%} life {H:.0%}':22s} n {n:4d} | "+" | ".join(f"{e} {s[e,.03]:+.0f}/{s[e,.05]:+.0f}/{s[e,9.]:+.0f}" for e in ("p12","p6","flow","w3","h10","h20")))
print("\n(2) in full, stop 3 % and 5 %")
for (X,kind,Z,H),G in D[D.H.isin([0,1.])].groupby(["X","kind","Z","H"]):
    for e in ("p12","flow"):
        for Y in (.03,.05):
            x=G[(G.ex==e)&(G.Y==Y)]; u=x.usd; b=u.groupby(((x.t0+14400000)//86400000)//3).sum().values; lo,hi=np.percentile(rng.choice(b,(2000,len(b))).sum(1),[2.5,97.5]); print(f"X {X:.0%} {'clock' if kind=='T' else f'bounce {Z:.2%}':14s} {e:4s} stop {Y:.0%} | {len(x)} {u.mean():+.2f} $ wr {(u>0).mean():.0%} | {u.sum():+.0f} [{lo:+.0f}..{hi:+.0f}] | {f(x)} | L {u[x.sd==1].sum():+.0f} S {u[x.sd==-1].sum():+.0f} | MPP {x.mfe.mean()/100:.1f} % MPU {x.mae.mean()/100:.1f} %, worst {u.min():.0f} $")
