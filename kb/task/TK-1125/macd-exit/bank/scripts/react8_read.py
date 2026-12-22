# TK-1125: reading of batch 26 (react8): entry without a ladder x exit by state; blow 4 %, life 5 s; $ with one 500 $ order (two orders = 1000 $ at most)
import pandas as pd,numpy as np
D=pd.read_pickle("react8.pkl"); D=D[D.wt<=5000]; rng=np.random.default_rng(1); D["blk"]=((D.t0+14400000)//86400000)//3; G=np.arange(D.blk.min(),D.blk.max()+1); I=rng.integers(0,len(G),(4000,len(G))); bd=lambda v:np.percentile(v[I].sum(1),[2.5,97.5]); ser=lambda z:z.groupby("blk").usd.sum().reindex(G,fill_value=0).values
for X in (.04,):
  for O in (0,.005):
    for Y in (.05,9.,.03):
        q=D[(D.X==X)&(D.D==O)&(D.Y==Y)]; b=q[q.ex=="p6"]; print(f"## blow {X:.0%}, second order {O:.1%}, stop {'none' if Y>1 else f'{Y:.0%}'}")
        for k in ("p6","p12","flow","w3","p6+flow","p6+w3","p6+p12","w3+flow","h10","h20"):
            z=q[q.ex==k]; v=ser(z); lo,hi=bd(v); d=v-ser(b); dl,dh=bd(d); m=z.groupby("job").usd.sum(); s=z.groupby("sd").usd.sum(); t=z.usd.sort_values()
            print(f"{k:8s} n {len(z)} {z.usd.sum():+6.0f} [{lo:+.0f}..{hi:+.0f}] ("+" ".join(f"{x:+.0f}" for x in m)+f") L {s.get(1,0):+.0f} S {s.get(-1,0):+.0f} win {np.mean(z.usd>0):.0%} led {z.ho.mean():.0%} | minus p6 {d.sum():+.0f} [{dl:+.0f}..{dh:+.0f}] | MPP {(z.mfe*z.sd).mean()/100:+.2f}% MPU {(z.mae*z.sd).mean()/100 if 0 else z.mae.mul(1).mean()/100:+.2f}% worst 5% {np.quantile(z.mae,.05)/100:+.2f}% hold med {((z.te-z.t0)/1e3).median():.0f}s | worst 5 {t.head(5).sum():+.0f} best 5 {t.tail(5).sum():+.0f}")
