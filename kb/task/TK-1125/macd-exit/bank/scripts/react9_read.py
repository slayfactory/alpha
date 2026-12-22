# TK-1125: reading of batch 27. (B) books: $ a phase, every variant against the static ladder replayed by the same exit and the same 5 % stop; (A) entry on a blow, $ in all
import pandas as pd,numpy as np,sys
rng=np.random.default_rng(1); D0=lambda t:((t+14400000)//86400000)//3
def tools(t): g=np.arange(D0(t).min(),D0(t).max()+1); I=rng.integers(0,len(g),(4000,len(g))); return (lambda z,c="usd":z.groupby(D0(z.t0))[c].sum().reindex(g,fill_value=0).values),(lambda v:np.percentile(v[I].sum(1),[2.5,97.5]))
B=pd.read_pickle("react9b.pkl"); B=B[B.usd.notna()]; ser,bd=tools(B.t0); J=sorted(B.job.unique())
def line(nm,z,dv,ref=None):
    v=ser(z)/dv; lo,hi=bd(v); m=z.groupby("job").usd.sum().reindex(J,fill_value=0)/dv; s=z.groupby("sd").usd.sum()/dv; o=f"{nm:26s} n {len(z)/dv:5.0f} {v.sum():+6.0f} [{lo:+.0f}..{hi:+.0f}] ("+" ".join(f"{x:+.0f}" for x in m)+f") L {s.get(1,0):+.0f} S {s.get(-1,0):+.0f} | lots {z.n.mean():.2f}, $ a lot {z.usd.sum()/z.n.sum():+.2f} | MPP {z.mfe.mean()/100:.2f} MPU {z.mae.mean()/100:.2f} w5% {z.mae.quantile(.05)/100:.2f} | 6+ {z.usd[z.n>=6].sum()/dv:+.0f}, <= -50 $ {(z.usd<=-50).sum()/dv:.0f}, worst {z.usd.min():+.0f}"
    if ref is not None: d=v-ref; dl,dh=bd(d); o+=f" | minus static {d.sum():+.0f} [{dl:+.0f}..{dh:+.0f}]"
    print(o); return v
if "a" not in sys.argv:
    for ce in (4034,4350):
        for ex in [e for e in ("p6","p12","flow") if len(B[(B.cell==ce)&(B.ex==e)])]:
            q=B[(B.cell==ce)&(B.ex==ex)]; print(f"\n## book {ce}, exit {ex}; stored result {q[(q.kind=='static')&(q.N==99)].base.sum()/4:+.0f}"); ref=None
            for N in (99,5,3,2,1): v=line(f"static, at most {N}",q[(q.kind=="static")&(q.N==N)],4,ref); ref=v if ref is None else ref
            for k in ("bounce","first too"):
                for (Z,N),z in q[q.kind==k].groupby(["Z","N"]): line(f"{k} {Z:.1%} N {N}",z,4,ref)
A=pd.read_pickle("react9a.pkl"); ser,bd=tools(A.t0)
print("\n# entry on a blow of 4 %")
for (ex,ln,Z,N),z in A.groupby(["ex","life","Z","N"]): line(f"{ex} life {ln} {Z:.1%} N {N}",z,1)
