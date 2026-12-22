# TK-1125: batch 27 with every exit walked through the vendor's real book (frozen feed > 2 s or unknown: the model price stays); no overlaps; bounce lots against static rungs, and the entry on a blow by a bounce
import pandas as pd,numpy as np,bookpx as K
rng=np.random.default_rng(1); D0=lambda t:((t+14400000)//86400000)//3
b=pd.concat([pd.read_pickle(f) for f in ("obq-out.pkl","obq5-out.pkl","obqs-out.pkl","obq9-out.pkl")]).drop_duplicates(["coin","T"]); s=b.age>2000; b.loc[s,[c for c in b.columns if c not in("coin","T")]]=np.nan; K.B=b.set_index(["coin","T"]); print("moments",len(b),"frozen",int(s.sum()))
def real(z):
    z=z.copy(); p=K.px(K.book(z.coin.values,z.te.values.astype("int64")+100),z.sd.values,z.coins.values); ok=np.isfinite(p); z["real"]=np.where(ok,z.usd+z.sd*(p-z.pout)*z.coins,z.usd); z["ok"]=ok; return z
def keep(z):
    z=z.sort_values(["phase","coin","sd","t0"]); k=np.ones(len(z),bool); pk=None; e=0
    for i,(a,b,c,t,x,f) in enumerate(zip(z.phase,z.coin,z.sd,z.t0,z.te,z.tf)):
        if (a,b,c)!=pk: pk=(a,b,c); e=0
        if (f if f else t)<=e+100: k[i]=False
        else: e=x
    return z[k]
A=pd.read_pickle("react9ra.pkl"); B=pd.read_pickle("react9rb.pkl"); B=B[B.usd.notna()]; g=np.arange(D0(B.t0).min(),D0(B.t0).max()+1); I=rng.integers(0,len(g),(4000,len(g))); J=sorted(B.job.unique())
def line(z,nph,ref=None):
    f=lambda c,q=z:q.groupby(D0(q.t0))[c].sum().reindex(g,fill_value=0).values/nph; v=f("real"); lo,hi=np.percentile(v[I].sum(1),[2.5,97.5]); m=z.groupby("job").real.sum().reindex(J,fill_value=0)/nph; sd=z.groupby("sd").real.sum()/nph; t=f"trades {len(z)/nph:.0f} lots {z.n.sum()/nph:.0f} known {z.ok.mean():.1%} | model {z.usd.sum()/nph:+.0f} -> real {v.sum():+.0f} [{lo:+.0f}..{hi:+.0f}] ("+" ".join(f"{x:+.0f}" for x in m)+f") L {sd.get(1,0):+.0f} S {sd.get(-1,0):+.0f} | <= -50 $ {(z.real<=-50).sum()/nph:.0f}, worst {z.real.min():+.0f}, 6+ lots {z.real[z.n>=6].sum()/nph:+.0f}, MPP {z.mfe.mean()/100:.2f} MPU {z.mae.mean()/100:.2f} w5% {z.mae.quantile(.05)/100:.2f}"
    if ref is not None: d=v-ref; dl,dh=np.percentile(d[I].sum(1),[2.5,97.5]); t+=f" | vs own static {d.sum():+.0f} [{dl:+.0f}..{dh:+.0f}]"
    return t,v
for ce,own in ((4034,"p6"),(4350,"p12")):
    print(f"\n## book {ce}"); ref=None
    for ex in (own,"flow"):
        for k,Z,N in (("static",0.,99),("static",0.,5),("static",0.,3),("bounce",.005,3),("bounce",.005,5),("bounce",.01,3),("bounce",.01,5),("first too",.005,3),("first too",.01,3)):
            z=real(keep(B[(B.cell==ce)&(B.ex==ex)&(B.kind==k)&(B.Z==Z)&(B.N==N)])); t,v=line(z,4,ref)
            if ref is None: ref=v
            print(f"{ex:4s} {k:9s} {Z:.1%} N {N:2d}: {t}")
print("\n## entry on a blow of 4 %, the order after a bounce")
for ex in ("p12","flow"):
    for lf in ("5.3s","e6"):
        for Z in (.005,.01,.02,.03):
            for N in (1,3):
                z=real(A[(A.ex==ex)&(A.life==lf)&(A.Z==Z)&(A.N==N)].drop_duplicates(["coin","sd","t0"])); print(f"{ex:4s} life {lf:4s} bounce {Z:.1%} N {N}: {line(z,1)[0]}")
