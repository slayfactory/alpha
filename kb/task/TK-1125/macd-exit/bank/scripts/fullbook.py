# TK-1125 hypothesis bank, batch 6: what the real book does around our blows (free first-of-month full days: best quotes and 25 levels, exchange time in us). 68 events of the stored book, side-normalised: «near» = the side the blow eats (bids for our long), «far» = the other
import pandas as pd,numpy as np,glob,os
W="/data/tk1125/micro/win"; F=pd.read_pickle("feat3.pkl"); L=[pd.read_csv(f"/data/tk1125/two-set/p{p}/fills.tsv",sep="\t").assign(phase=p) for p in (0,250,500,750)]; L=pd.concat(L); L=L[L.cell==4034]; g=L.groupby(["phase","job","coin","pos"]); L["t0"]=g.t_in_ms.transform("min"); L["n1"]=(L.t_in_ms-L.t0<=1000).groupby([L[c] for c in ["phase","job","coin","pos"]]).transform("sum")
rows=[]; OFF=(-5000,-1000,-300,-100,-50,-20,-10,-5,-2,-1,0,1,2,3,5,8,12,20,35,50,75,100,200,300,500,1000,3000,10000)
for f in sorted(glob.glob(W+"/book_ticker-*.csv")):
    b=os.path.basename(f)[12:-4]; c,day=b.split("-",1); k=pd.read_csv(f); s=pd.read_csv(f"{W}/book_snapshot_25-{b}.csv"); kt=k.timestamp.values/1e3; st=s.timestamp.values/1e3; bp,ap=k.bid_price.values,k.ask_price.values
    AP=s[[f"asks[{i}].price" for i in range(25)]].values; AQ=s[[f"asks[{i}].amount" for i in range(25)]].values; BP=s[[f"bids[{i}].price" for i in range(25)]].values; BQ=s[[f"bids[{i}].amount" for i in range(25)]].values
    d0=(pd.Timestamp(day)-pd.Timestamp(0)).days; x=L[(L.coin==c)&(L.t0//86400000==d0)].groupby(["t0","sd"]).agg(n1=("n1","max"),usd=("net_usd","sum"),nph=("phase","nunique"),p1=("p_in","first")).reset_index()
    if not len(x): x=L[(L.coin.str.replace("USDT","")==c.replace("USDT",""))&(L.t0//86400000==d0)].groupby(["t0","sd"]).agg(n1=("n1","max"),usd=("net_usd","sum"),nph=("phase","nunique"),p1=("p_in","first")).reset_index()
    for t0,sd,n1,usd,nph,p1 in x.itertuples(index=False):
        i=np.searchsorted(kt,t0-1000,"right")-1; m0=(bp[i]+ap[i])/2
        for o in OFF:
            i=np.searchsorted(kt,t0+o+.999 if o>=0 else t0+o,"right")-1; j=np.searchsorted(st,t0+o+.999 if o>=0 else t0+o,"right")-1
            r=dict(coin=c,day=day,t0=t0,sd=sd,n1=n1,usd=usd/nph,off=o,age=t0+o-kt[i],near=1e4*sd*((bp if sd>0 else ap)[i]/m0-1),far=1e4*sd*((ap if sd>0 else bp)[i]/m0-1),spread=1e4*(ap[i]/bp[i]-1))
            N,NQ,Z,ZQ=(BP,BQ,AP,AQ) if sd>0 else (AP,AQ,BP,BQ)
            for lab,P,Q in (("n",N,NQ),("f",Z,ZQ)):
                r[lab+"span"]=1e4*abs(P[j,-1]/P[j,0]-1); 
                for lv in (.005,.01,.02): r[f"{lab}{lv*100:g}"]=(P[j]*Q[j])[np.abs(P[j]/P[j,0]-1)<=lv].sum()
            rows.append(r)
D=pd.DataFrame(rows); D.to_pickle("fullbook.pkl"); print(D.groupby(["coin","day"]).t0.nunique().to_dict()); print("events",D[["coin","t0","sd"]].drop_duplicates().shape[0],"6+",(D[D.off==0].n1>=6).sum())
q=lambda c,v:np.nanquantile(v,c)
print("\noffset ms | near quote vs mid 1 s before, bps med | far quote med | spread med / 75 / 90 / max | $ within .5 % near, far (25 levels) med | 25 levels reach near, far bps")
for o in OFF:
    x=D[D.off==o]; print(f"{o:6d} | {x.near.median():7.0f} | {x.far.median():7.0f} | {x.spread.median():5.0f} {q(.75,x.spread):5.0f} {q(.9,x.spread):5.0f} {x.spread.max():5.0f} | {x['n0.5'].median():7.0f} {x['f0.5'].median():7.0f} | {x.nspan.median():4.0f} {x.fspan.median():4.0f} | quote age {x.age.median():.1f} ms")
