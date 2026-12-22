# TK-1125: batch 27 without overlaps: a stored position that would start while the replayed one of the same coin and side is still open (exit + 100 ms) is not taken; the lots at once in the market (one limit 500 $); by exit and kind
import pandas as pd,numpy as np
rng=np.random.default_rng(1); D0=lambda t:((t+14400000)//86400000)//3
B=pd.read_pickle("react9rb.pkl"); B=B[B.usd.notna()]; g=np.arange(D0(B.t0).min(),D0(B.t0).max()+1); I=rng.integers(0,len(g),(4000,len(g))); ser=lambda z:z.groupby(D0(z.t0)).usd.sum().reindex(g,fill_value=0).values/4; bd=lambda v:np.percentile(v[I].sum(1),[2.5,97.5]); J=sorted(B.job.unique())
def keep(z):
    z=z.sort_values(["phase","coin","sd","t0"]); k=np.ones(len(z),bool); pk=None; e=0
    for i,(a,b,c,t,x,f) in enumerate(zip(z.phase,z.coin,z.sd,z.t0,z.te,z.tf)):
        if (a,b,c)!=pk: pk=(a,b,c); e=0
        if (f if f else t)<=e+100: k[i]=False
        else: e=x
    return z[k]
for ce,own in ((4034,"p6"),(4350,"p12")):
    print(f"\n## book {ce}"); ref=None
    for ex in (own,"flow"):
        for k,Z,N in [("static",0.,99),("static",0.,5),("static",0.,3)]+[("bounce",a,b) for a in (.005,.01,.02) for b in (3,5,10)]+[("first too",a,b) for a in (.005,.01) for b in (3,)]:
            q=B[(B.cell==ce)&(B.ex==ex)&(B.kind==k)&(B.Z==Z)&(B.N==N)]; z=keep(q); v=ser(z); lo,hi=bd(v); m=z.groupby("job").usd.sum().reindex(J,fill_value=0)/4; s=z.groupby("sd").usd.sum()/4
            if ref is None: ref=v
            d=v-ref; dl,dh=bd(d); print(f"{ex:4s} {k:9s} {Z:.1%} N {N:2d}: all {q.usd.sum()/4:+.0f} -> {v.sum():+.0f} [{lo:+.0f}..{hi:+.0f}] ("+" ".join(f"{x:+.0f}" for x in m)+f") L {s.get(1,0):+.0f} S {s.get(-1,0):+.0f}, dropped {len(q)-len(z)} of {len(q)} ({(q.usd.sum()-z.usd.sum())/4:+.0f} $) | lots {z.n.sum()/4:.0f}, $ a lot {z.usd.sum()/z.n.sum():+.2f}, 6+ {z.usd[z.n>=6].sum()/4:+.0f}, <= -50 $ {(z.usd<=-50).sum()/4:.0f}, worst {z.usd.min():+.0f}, MPU {z.mae.mean()/100:.2f} w5% {z.mae.quantile(.05)/100:.2f} | vs {own} static {d.sum():+.0f} [{dl:+.0f}..{dh:+.0f}]")
