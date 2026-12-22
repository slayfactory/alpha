# TK-1125: our fills and exits against the REAL book on the free full days: (1) mark-out of every lot in real quotes; (2) the market exit walked through 25 real levels with the whole position's size against the model's price (last print - 2 ticks); (3) depth pulled before the blow or not
import pandas as pd,numpy as np,glob,os
W="/data/tk1125/micro/win"; L=[pd.read_csv(f"/data/tk1125/two-set/p{p}/fills.tsv",sep="\t").assign(phase=p) for p in (0,250,500,750)]; L=pd.concat(L,ignore_index=True); L=L[L.cell.isin([4034,4005])].reset_index(drop=True); k=["cell","phase","job","coin","pos"]; g=L.groupby(k); L["t0"]=g.t_in_ms.transform("min"); L["e"]=(L.t_in_ms-L.t0<=1000).astype(int); L["n1"]=L.groupby(k).e.transform("sum")
mo=[];ex=[];pl=[]
for f in sorted(glob.glob(W+"/book_ticker-*.csv")):
    b=os.path.basename(f)[12:-4]; c,day=b.split("-",1); q=pd.read_csv(f); s=pd.read_csv(f"{W}/book_snapshot_25-{b}.csv"); kt=q.timestamp.values/1e3; st=s.timestamp.values/1e3; bp,ap=q.bid_price.values,q.ask_price.values
    AP=s[[f"asks[{i}].price" for i in range(25)]].values; AQ=s[[f"asks[{i}].amount" for i in range(25)]].values; BP=s[[f"bids[{i}].price" for i in range(25)]].values; BQ=s[[f"bids[{i}].amount" for i in range(25)]].values
    d0=(pd.Timestamp(day)-pd.Timestamp(0)).days; x=L[(L.coin==c)&(L.t0//86400000==d0)]
    for r in x.itertuples():
        m={}
        for o in (0,1,2,3,5,8,12,20,50,100,300,1000,5000):
            i=np.searchsorted(kt,r.t_in_ms+o+.999,"right")-1; m[o]=1e4*r.sd*((bp if r.sd>0 else ap)[i]/r.p_in-1)
        mo.append({"cell":r.cell,"coin":c,"sd":r.sd,"n1":r.n1,**m})
    for (ce,ph,job,pos,to),z in x.groupby(["cell","phase","job","pos","t_out_ms"]):
        if z.t_out_ms.iloc[0]-z.t0.iloc[0]>29000: continue
        sd=z.sd.iloc[0]; j=np.searchsorted(st,to+.0,"right")-1; P,Q=(BP[j],BQ[j]) if sd>0 else (AP[j],AQ[j]); need=(500/z.p_in).sum(); cum=np.cumsum(Q); kk=np.searchsorted(cum,need); full=kk<25
        kk=min(kk,24); w=np.minimum(np.diff(np.concatenate([[0],np.minimum(cum,need)])),need); avg=(w*P).sum()/max(w.sum(),1e-12)
        ex.append(dict(cell=ce,coin=c,sd=sd,lots=len(z),n1=z.n1.iloc[0],how=z.how.iloc[0],dif=1e4*sd*(avg/z.p_out.iloc[0]-1),full=full,top=1e4*sd*(P[0]/z.p_out.iloc[0]-1),usd=sd*(avg/z.p_out.iloc[0]-1)*500*len(z),need=500*len(z),d25=(P*Q).sum(),stale=to-st[j]))
M=pd.DataFrame(mo); E=pd.DataFrame(ex); M.to_pickle("fb-mo.pkl"); E.to_pickle("fb-ex.pkl")
O=[0,1,2,3,5,8,12,20,50,100,300,1000,5000]
for ce in (4034,4005):
    m=M[M.cell==ce]; print(f"\n## cell {ce}: {len(m)} lots; real near quote against our fill price, bps (+ = we could leave at once with a gain), mean | median")
    for nm,h in (("all",m.n1>0),("1-2 limits",m.n1<=2),("3-5",m.n1.between(3,5)),("6+",m.n1>=6)):
        print(f"  {nm:10s} {h.sum():4d} lots | "+" ".join(f"{o}ms:{m[h][o].mean():+.0f}|{m[h][o].median():+.0f}" for o in O))
    e=E[E.cell==ce]; print(f"  exits by market: {len(e)}; walked book minus model price, bps:")
    for nm,h in (("1 lot",e.lots==1),("2",e.lots==2),("3-5",e.lots.between(3,5)),("6+",e.lots>=6)):
        y=e[h]; 
        if len(y): print(f"    {nm:6s} {len(y):4d} exits | best quote {y.top.mean():+.1f} | walked mean {y.dif.mean():+.1f} median {y.dif.median():+.1f} 5 % {y.dif.quantile(.05):+.1f} | deeper than 25 levels {1-y.full.mean():.0%} | $ in 25 levels med {y.d25.median():.0f} | sum {y.usd.sum()/4:+.0f} $ a phase of turnover {y.need.sum()/4:.0f}")
