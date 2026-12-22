import pandas as pd,numpy as np
A=[]
for p in (0,250,500,750):
    for c in pd.read_csv(f"/data/tk1125/two-set/p{p}/fills.tsv",sep="\t",usecols=["cell","phase","job","coin","sd","rung","t_in_ms","t_out_ms","net_bps","net_usd"],chunksize=300000): A.append(c[c.cell.isin([4030,4034])])
a=pd.concat(A)
R=np.random.default_rng(1)
for cell in (4034,4030):
    g=a[a.cell==cell].sort_values(["phase","coin","sd","t_in_ms","rung"]).reset_index(drop=True)
    k=g.phase.astype(str)+g.coin+g.sd.astype(str)
    prev=g.groupby(k).t_out_ms.transform(lambda s:s.cummax().shift())
    g["P"]=(prev.isna()|(g.t_in_ms>=prev)).cumsum()
    g["i"]=g.groupby("P").cumcount()+1; g["n"]=g.groupby("P").i.transform("max")
    P=g.groupby("P").agg(n=("n","first"),u=("net_usd","sum"),ph=("phase","first"),job=("job","first"),t=("t_in_ms","first"),sd=("sd","first"))
    P["b"]=P.t//86400000//3
    print("\nCELL",cell,"positions",len(P)/4,"net %.0f"%(P.u.sum()/4))
    P["B"]=pd.cut(P.n,[0,1,2,3,4,5,6,7,8,9,10,99])
    def ln(n,q):
        t=q.groupby("b").u.sum().reindex(P.b.unique(),fill_value=0).values/4
        bb=np.quantile(t[R.integers(0,len(t),(3000,len(t)))].sum(1),(.025,.975))
        print(n,"pos %.0f"%(len(q)/4),"net %+.0f [%.0f..%.0f]"%(q.u.sum()/4,*bb),"loss %.0f win %+.0f"%(q.u[q.u<0].sum()/4,q.u[q.u>0].sum()/4),"wr %.0f"%(100*(q.u>0).mean()),"avg %+.1f worst %.0f"%(q.u.mean(),q.u.min()),"months",[round(v/4) for v in q.groupby("job").u.sum()],"phases",[round(v) for v in q.groupby("ph").u.sum()],"L/S",[round(v/4) for v in q.groupby("sd").u.sum()][::-1])
    for b,q in P.groupby("B",observed=True): ln(b,q)
    ln("<=5",P[P.n<=5]); ln(">5",P[P.n>5])
    print("by order of the lot in the position (net, bps)")
    for i,q in g.groupby(g.i.clip(upper=11)): print(i,len(q)//4,"%+.0f"%(q.net_usd.sum()/4),"%+.1f"%q.net_bps.mean(),"months",[round(v/4) for v in q.groupby("job").net_usd.sum()])
    print("cap N lots a position:",{N:(round(g[g.i<=N].net_usd.sum()/4),[round(v/4) for v in g[g.i<=N].groupby("job").net_usd.sum()],round(g[g.i<=N].groupby("P").net_usd.sum().min())) for N in (1,2,3,4,5,6,7,8,10)})
    q=g[g.n>5]; print("inside >5-lot positions: lots 1-5 %+.0f, lots 6+ %+.0f"%(q[q.i<=5].net_usd.sum()/4,q[q.i>5].net_usd.sum()/4))
