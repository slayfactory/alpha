# TK-1125: batch 28 (one exit for every ladder position, stop 5 % at once) with every exit walked through the vendor's real book (frozen feed > 2 s or unknown: the model price stays); books 4030 and 4034, overlapping later positions dropped
import pandas as pd,numpy as np,bookpx as K
rng=np.random.default_rng(1); D0=lambda t:((t+14400000)//86400000)//3
b=pd.concat([pd.read_pickle(f) for f in ("obq-out.pkl","obq5-out.pkl","obqs-out.pkl","obq9-out.pkl","obq10-out.pkl")]).drop_duplicates(["coin","T"]); s=b.age>2000; b.loc[s,[c for c in b.columns if c not in("coin","T")]]=np.nan; K.B=b.set_index(["coin","T"]); print("moments",len(b),"frozen",int(s.sum()))
B=pd.read_pickle("flowallr.pkl"); B=B[(B.Y<1)&B.cell.isin([4030,4034])]; g=np.arange(D0(B.t0).min(),D0(B.t0).max()+1); I=rng.integers(0,len(g),(4000,len(g))); J=sorted(B.job.unique()); EX=["price 6/52/21","price 12/104/42","flow 16/64/21","flow 16/64/14","hold 10 s"]
def keep(z):
    z=z.sort_values(["phase","coin","sd","t0"]); k=np.ones(len(z),bool); pk=None; e=0
    for i,(a,b,c,t,x) in enumerate(zip(z.phase,z.coin,z.sd,z.t0,z.te)):
        if (a,b,c)!=pk: pk=(a,b,c); e=0
        if t<=e+100: k[i]=False
        else: e=x
    return z[k].copy()
f=lambda q,c:q.groupby(D0(q.t0))[c].sum().reindex(g,fill_value=0).values/4; bd=lambda v:np.percentile(v[I].sum(1),[2.5,97.5]); KY=["phase","coin","job","pos","sd","t0"]
for ce in (4030,4034):
    print(f"\n## book {ce}"); ref=None; p6=B[(B.cell==ce)&(B.ex==EX[0])].drop_duplicates(KY).set_index(KY).usd
    for ex in EX:
        z=keep(B[(B.cell==ce)&(B.ex==ex)]); p=K.px(K.book(z.coin.values,z.te.values.astype("int64")+100),z.sd.values,z.coins.values); ok=np.isfinite(p); z["real"]=np.where(ok,z.usd+z.sd*(p-z.pout)*z.coins,z.usd); v=f(z,"real"); lo,hi=bd(v); m=z.groupby("job").real.sum().reindex(J,fill_value=0)/4; sd=z.groupby("sd").real.sum()/4; ref=v if ref is None else ref; d=v-ref; dl,dh=bd(d); mi=p6.reindex(pd.MultiIndex.from_frame(z[KY])).values<=0
        print(f"{ex:16s} known {ok.mean():.1%} | model {z.usd.sum()/4:+.0f} -> real {v.sum():+.0f} [{lo:+.0f}..{hi:+.0f}] ("+" ".join(f"{x:+.0f}" for x in m)+f") L {sd[1]:+.0f} S {sd[-1]:+.0f} | vs 6/52/21 {d.sum():+.0f} [{dl:+.0f}..{dh:+.0f}] | positions in minus at the 6/52/21 exit {z.real[mi].sum()/4:+.0f}, in plus {z.real[~mi].sum()/4:+.0f} | MPU {z.mae.mean()/100:.2f}")
