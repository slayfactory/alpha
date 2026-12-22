# the split of the ladder's money by the speed of the last 200 ms; stored exits in the model, and stop 5 % awake through the vendor's real book
import os,sys; os.chdir("/data/tk1125/critic-blow"); sys.path.insert(0,"/data/tk1125/critic-blow")
import pandas as pd,numpy as np
src=open("/data/tk1125/top-loss/lastbook.py").read().split("for nm,p,cell in")[0]; exec(src); band0=band
from bk import *
B=load(["ob-out.pkl"]); RR=pd.read_pickle("/data/tk1125/top-loss/react9rb.pkl")
def K(coin,t,sd,p1,at):
    b=o.reindex(pd.MultiIndex.from_arrays([coin,t+at])).reset_index(drop=True); s=np.asarray(sd); return np.where(b.age<=2000,s*(np.where(s==1,b.bid,b.ask)/np.asarray(p1)-1)*100,np.nan)
def out(nm,w,u,t,job,sd):
    d=(t//86400000//3).values
    for X in (.5,.75,1):
        for lab,m in (("nearer",w<X),("further",w>=X)):
            v=np.where(m,u,0); print(f"{nm} | {lab} than {X} %: n {m.sum()/4:.0f} {band0(v,d)} each {u[m].mean():+.2f} months {[round(v[(job==j)].sum()/4) for j in sorted(set(job))]} L {v[sd==1].sum()/4:+.0f} S {v[sd==-1].sum()/4:+.0f}")
for nm,p,cell,ex in (("4034","/data/tk1125/two-set/p%d/fills.tsv",4034,"p6"),("4350","/data/tk1125/ladder/p%d/fills.tsv",4350,"p12")):
    f=pos(p,cell); w=K(f.coin,f.t,f.sd,f.p1,-200); out(nm+" stored, model",w,f.usd.values,f.t,f.job.values,f.sd.values)
    q=RR[(RR.cell==cell)&(RR.ex==ex)&(RR.kind=="static")&(RR.N==99)&RR.usd.notna()].reset_index(drop=True); px,_,_,_=walk(B,q.coin.values,q.te.values.astype("int64")+100,q.sd.values,q.coins.values); ok=np.isfinite(px); u=np.where(ok,q.usd+q.sd*(px-q.pout)*q.coins,q.usd)
    m=q.merge(f[["phase","coin","sd","t","p1"]].drop_duplicates(["phase","coin","sd","t"]),how="left",left_on=["phase","coin","sd","t0"],right_on=["phase","coin","sd","t"]); print("known",ok.mean().round(3),"matched",m.p1.notna().mean().round(3),"total real",round(u.sum()/4)); w=K(q.coin,q.t0,q.sd,m.p1,-200); out(nm+" stop 5 %, real book",w,u,q.t0,q.job.values,q.sd.values)
