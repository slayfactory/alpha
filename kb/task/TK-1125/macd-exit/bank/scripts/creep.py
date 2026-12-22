# TK-1125: the slow touch: where the price stood 50 / 200 / 500 / 1000 ms before the first fill, in % from the first limit. Rule: the ladder is taken away when the price has come nearer than X % and has not filled us for W ms
import pandas as pd,numpy as np
src=open("/data/tk1125/top-loss/lastbook.py").read().split("for nm,p,cell in")[0]; exec(src)
for nm,p,cell in (("4034","/data/tk1125/two-set/p%d/fills.tsv",4034),("4350","/data/tk1125/ladder/p%d/fills.tsv",4350)):
    f=pos(p,cell); d=(f.t//86400000//3).values; print(f"\n## {nm}: {len(f)/4:.0f} positions a phase, {f.usd.sum()/4:+.0f} $"); lo=(f.sd==1).values; K={}
    for at in (-50,-200,-500,-1000):
        b=o.reindex(pd.MultiIndex.from_arrays([f.coin,f.t+at])).reset_index(drop=True); K[at]=np.where(b.age<=2000,f.sd*(np.where(lo,b.bid,b.ask)/f.p1-1)*100,np.nan)
    w=K[-200]; B=pd.cut(w,[-99,.1,.2,.3,.5,.75,1,1.5,2,99]); t=f.assign(b=B).groupby("b",observed=True).agg(n=("usd","size"),usd=("usd","sum")); t["each"]=(t.usd/t.n).round(2); t[["n","usd"]]=(t[["n","usd"]]/4).round(); print("distance to the first limit 200 ms before the fill, %"); print(t.T.to_string())
    for W in (-200,-500,-1000):
        for X in (.1,.2,.3,.5):
            m=(K[W]<=X)
            if W<-200: m=m&(K[-200]<=X)
            if W==-1000: m=m&(K[-500]<=X)
            u=np.where(m,-f.usd.values,0); mo=[round(u[(f.job==j).values].sum()/4) for j in sorted(f.job.unique())]
            print(f"nearer than {X} % for {-W} ms -> taken away: positions {m.sum()/4:4.0f}  avoided {band(u,d)}  months {mo}  L {u[lo].sum()/4:+.0f} S {u[~lo].sum()/4:+.0f}  6+ lots {(m&(f.n>=6).values).sum()/4:.0f}")
