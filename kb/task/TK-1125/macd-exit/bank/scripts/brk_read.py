import pandas as pd,numpy as np
A=pd.read_pickle("brk.pkl"); A["b"]=(A.t0+4*3600000)//86400000//3; J=sorted(A.job.unique()); rng=np.random.default_rng(1)
def row(nm,x,dv):
    if len(x)<30*dv: return
    v=x.net; f=v.groupby(x.b).sum().values/dv; q=np.quantile(f[rng.integers(0,len(f),(2000,len(f)))].sum(1),(.025,.975)); s=lambda m:v[m].sum()/dv
    print(f"  {nm:46s} {len(x)/dv:5.0f} pos {v.mean():+6.2f} $ wr {(v>0).mean():.0%} | {v.sum()/dv:+6.0f} [{q[0]:+.0f}..{q[1]:+.0f}] | "+" ".join(f"{s(x.job==j):+.0f}" for j in J)+f" | L {s(x.sd>0):+.0f} S {s(x.sd<0):+.0f} | 6+ {(x.n1>=6).sum()/dv:.0f}: {s(x.n1>=6):+.0f}")
for src,cell,dv in (("book",4034,4),("book",4350,4),("book",4352,4),("react",3,1),("react",4,1)):
    x=A[(A.src==src)&(A.cell==cell)]; print(f"\n#### {src} {cell}"); row("all",x,dv)
    for N in (60,240,1440):
        a=x[f"with{N}_age"]; r=x[f"with{N}_run"]; aa=x[f"anti{N}_age"]; h=f"{N//60} h"
        row(f"no breakout of {h} the blow's way in 8 h",x[a.isna()],dv)
        for lo,hi in ((1,5),(6,15),(16,60),(61,240),(241,480)): row(f"breakout of {h} the blow's way, {lo}-{hi} min old",x[a.between(lo,hi)],dv)
        row(f"  … and price still beyond the level",x[a.notna()&(r>0)],dv); row(f"  … and price back behind the level",x[a.notna()&(r<=0)],dv)
        for lo,hi in ((0,300),(300,1000),(1000,3000),(3000,9e9)): row(f"  run from the {h} level {lo/100:g}-{min(hi,99900)/100:g} %",x[a.notna()&r.between(lo,hi)],dv)
        rl=x[f"with{N}_rel"]
        for lo,hi in ((0,.5),(.5,1),(1,2),(2,1e9)): row(f"  run / range before the {h} break {lo}-{hi if hi<9 else '..'}",x[a.notna()&rl.between(lo,hi)],dv)
        for lo,hi in ((1,15),(16,60),(61,480)): row(f"breakout of {h} AGAINST the blow, {lo}-{hi} min old",x[aa.between(lo,hi)],dv)
        by=x[f"beyond{N}"]; row(f"the blow itself makes a new {h} extreme",x[by>0],dv); row(f"the blow stays inside the {h} range",x[by<=0],dv)
