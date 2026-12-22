import pandas as pd,numpy as np
C=[4000,4002,4004,4005,4006,4014,4041,4042,4043,4050,4030,4034]
A=[]
for p in (0,250,500,750):
    d=f"/data/tk1125/two-set/p{p}/"
    for c in pd.read_csv(d+"fills.tsv",sep="\t",usecols=["cell","phase","job","coin","sd","t_in_ms","net_bps","net_usd","mfe_bps","mae_bps"],chunksize=300000):
        A.append(c[c.cell.isin(C)])
a=pd.concat(A);a["b"]=a.t_in_ms//86400000//3
n=pd.read_csv("/data/tk1125/state-exit/cells.md",sep="|",nrows=1) if 0 else None
R=np.random.default_rng(1)
for c in C:
    g=a[a.cell==c]
    for s in (1,-1):
        q=g[g.sd==s]
        print(c,"long " if s==1 else "short","lots",len(q)//4,"$ %+.0f"%(q.net_usd.sum()/4),"bps %+.1f"%q.net_bps.mean(),"MFE %.0f MAE %.0f"%(q.mfe_bps.mean(),q.mae_bps.mean()),
          "months",["%+.0f"%(v/4) for v in q.groupby("job").net_usd.sum()],"phases",["%+.0f"%v for v in q.groupby("phase").net_usd.sum()])
    t=g.assign(l=np.where(g.sd==1,g.net_bps,0),L=(g.sd==1)*1,s=np.where(g.sd==-1,g.net_bps,0),S=(g.sd==-1)*1).groupby("b")[["l","L","s","S"]].sum().values
    x=t[R.integers(0,len(t),(4000,len(t)))].sum(1);d=x[:,0]/x[:,1]-x[:,2]/x[:,3]
    print("   long-short bps %+.1f"%(t.sum(0)[0]/t.sum(0)[1]-t.sum(0)[2]/t.sum(0)[3]),"95%% [%.1f .. %.1f]"%tuple(np.quantile(d,(.025,.975))),"short alone [%.1f .. %.1f]"%tuple(np.quantile(x[:,2]/x[:,3],(.025,.975))))
