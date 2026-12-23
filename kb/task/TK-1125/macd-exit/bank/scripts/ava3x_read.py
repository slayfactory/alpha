# TK-1125 batch 29, reading: the switch at the start of an avalanche against the stored ladder; by the stored number of lots, months, sides
import pandas as pd,numpy as np
rng=np.random.default_rng(1); D0=lambda t:((t+14400000)//86400000)//3
B=pd.read_pickle("ava3x.pkl"); g=np.arange(D0(B.t0).min(),D0(B.t0).max()+1); I=rng.integers(0,len(g),(4000,len(g))); J=sorted(B.job.unique()); K=["phase","coin","job","pos","sd","t0"]
f=lambda q,c:q.groupby(D0(q.t0))[c].sum().reindex(g,fill_value=0).values/4; bd=lambda v:np.percentile(v[I].sum(1),[2.5,97.5]); cl=lambda n:np.where(n>=6,"6+",np.where(n>=3,"3-5",n.astype(str)))
for ce in (4034,4350):
    q=B[B.cell==ce]; s=q[q.kind=="static"]; b=s.drop_duplicates(K).set_index(K).usd; v0=f(s,"usd"); print(f"\n## {ce}: stored ladder {v0.sum():+.0f}, lots {s.n.sum()/4:.0f}, <= -50 $ {(s.usd<=-50).sum()/4:.0f}, worst {s.usd.min():+.0f}, 6+ {s.usd[s.lots>=6].sum()/4:+.0f}")
    for (kd,k,W,Z,F,N),z in q[q.kind!="static"].groupby(["kind","k","W","Z","F","N"]):
        v=f(z,"usd"); d=v-v0; lo,hi=bd(d); a,c=bd(v); m=z.groupby("job").usd.sum().reindex(J,fill_value=0)/4; sg=z.groupby("sd").usd.sum()/4; dd=z.usd.values-b.reindex(pd.MultiIndex.from_frame(z[K])).values; cc=cl(z.lots.values); t=pd.Series(dd).groupby(cc).sum()/4; sw=(z.ts>=0).mean() if kd=="switch" else np.nan
        print(f"{kd:6s} k {k} in {W:4d} ms, bounce {'none' if Z>1 else f'{Z:.1%}'} flight {F:3d}: {v.sum():+.0f} [{a:+.0f}..{c:+.0f}] ("+" ".join(f"{x:+.0f}" for x in m)+f") L {sg[1]:+.0f} S {sg[-1]:+.0f} | vs ladder {d.sum():+.0f} [{lo:+.0f}..{hi:+.0f}] | 1: {t.get('1',0):+.0f}, 2: {t.get('2',0):+.0f}, 3-5: {t.get('3-5',0):+.0f}, 6+: {t.get('6+',0):+.0f} | lots {z.n.sum()/4:.0f}, <= -50 $ {(z.usd<=-50).sum()/4:.0f}, worst {z.usd.min():+.0f}, MPU {z.mae.mean()/100:.2f}, switched {sw:.0%}")
