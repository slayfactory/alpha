# Glue: part A of the review, over the stored lots of the trade (lots.tsv) and the stored live lots; no tape, no book, no sign of the page H-555; no rule rests on it.
import pandas as pd, numpy as np, sys
sys.path.insert(0,"/data/tk1125/critic-recheck"); from lib import *
T="/data/tk1125/mark-fade/trade/lots.tsv"; D=pd.read_csv(T,sep="\t"); D["day"]=D.fill//86400000; D["blk"]=(D.day-B0)//3; D["cd"]=D.coin+"_"+D.day.astype(str); D["mo"]=pd.to_datetime(D.fill,unit="ms").dt.month
OPEN=[1,2,3,5,6,8,10,11,12,17,21,23,26,27]; days=[B0+3*(b-1)+i for b in OPEN for i in range(3) if B0+3*(b-1)+i<=B0+78]; print("open days",len(days),pd.Series(pd.to_datetime(days,unit="D").month).value_counts().to_dict())
N="stop 1 push, O1"; W=D[D.cell==N].copy(); Z=D[D.cell=="stop 2 pushes, O1"].copy(); print(D.cell.unique(),len(W),W.money.sum().round(1),dd(W.rename(columns={"at":"t_out_ms"}),"money").round(1))
def two(d,v="money",draws=4000):
    o=[]
    for key in ("cd","blk"):
        s=d.groupby(key)[v].agg(["sum","size"]).values; r=np.random.default_rng(1); i=r.integers(0,len(s),(draws,len(s))); q=s[i].sum(1); o.append(np.percentile(q[:,0]/q[:,1],[2.5,97.5]))
    return "n %d $ %.0f a lot %+.3f cd [%+.2f;%+.2f] blk [%+.2f;%+.2f] blocks %d won %.0f"%(len(d),d[v].sum(),d[v].mean(),*o[0],*o[1],d.blk.nunique(),100*(d[v]>0).mean())
print("## months")
for nm,X in ((N,W),("2 pushes O1",Z)):
    for k,q in (("Oct",X[X.mo==10]),("Nov",X[X.mo==11]),("Dec",X[X.mo==12]),("Nov+Dec",X[X.mo>10]),("Oct without 23-24",X[(X.mo==10)&~X.day.isin([B0+22,B0+23])])): print(nm,k,two(q),"$ a day %.1f"%(q.money.sum()/sum(1 for d in days if (pd.Timestamp(d,unit="D").month in ([10] if k.startswith("Oct") else [11] if k=="Nov" else [12] if k=="Dec" else [11,12])))))
    for c in ("money_50","money_100"): print("  Nov+Dec",c,two(X[X.mo>10],c),"| Oct",two(X[X.mo==10],c))
print("## block by block $",W.groupby("blk").money.sum().round(0).to_dict()); print("   2 pushes",Z.groupby("blk").money.sum().round(0).to_dict())
print("## true risk a lot"); 
for nm,X in ((N,W),("2 pushes O1",Z)):
    pl=X.usd*((X.stop/X.entry_before-1).abs()+.0007); X["plan"]=pl; s=X[X.how=="Stop"]; print(nm,"ways",X.how.value_counts().to_dict(),"planned $ 10/50/90",pl.quantile([.1,.5,.9]).round(2).tolist(),"stops: planned",s.plan.mean().round(2),"paid",(-s.money.mean()).round(2),"paid/plan 50/75/90/95/99",(-s.money/s.plan).quantile([.5,.75,.9,.95,.99]).round(2).tolist(),"$ paid 50/90/95/99/max",(-s.money).quantile([.5,.9,.95,.99,1]).round(2).tolist())
    lo=X[X.money<-5.5]; print("  over 5.5 $",len(lo),lo.money.mean().round(2),lo.how.value_counts().to_dict(),"mean of all lost",X.money[X.money<0].mean().round(2),"mean won",X.money[X.money>0].mean().round(2),"stops at full 5 $ plan (>=4.9)",(s.plan>=4.9).sum(),"paid",-s.money[s.plan>=4.9].mean().round(2)); print("  distance to stop % 10/50/90",(100*(X.stop/X.entry_before-1).abs()).quantile([.1,.5,.9]).round(2).tolist(),"lots at 500 $ %.0f of 100"%(100*(X.usd>=499.9).mean()))
print("## the live side on the open days"); G=pd.read_pickle("/data/tk1125/critic-mark/lots4.pkl"); G["d2"]=G.t_in_ms//86400000; L=G[G.d2.isin(days)]; print("live $",L.usd.sum()/4,"dd",np.mean([dd(g) for _,g in L.groupby("phase")]).round(1),"lots",len(L)/4)
def fall(t,u): o=np.argsort(t,kind="stable"); c=np.r_[0,np.cumsum(np.asarray(u)[o])]; return (np.maximum.accumulate(c)-c).max()
def beside(X,v="money",shift=0.):
    out=[]
    for p,g in L.groupby("phase"):
        a,b=g.t_in_ms.values,g.t_out_ms.values; k=np.array([not ((a<=x)&(b>=x)).any() for x in X.fill]); w=X[k]; out.append((g,w.assign(m=w[v]-shift)))
    return out
idx=np.array([OPEN[i]-1 for i in range(14)]); r=np.random.default_rng(1); draws=r.integers(0,14,(2000,14))
def table(X,nm,shift=0.,cut=0.):
    P=beside(X,shift=shift); print("##",nm,"wave lots beside",np.mean([len(w) for _,w in P]),"$ %.0f"%np.mean([w.m.sum() for _,w in P]))
    # paths by block for the redraws
    B={}
    for j,(g,w) in enumerate(P):
        for b in idx: lg=g[(g.d2-B0)//3==b]; lw=w[w.blk==b]; B[j,b]=(lg.t_out_ms.values,lg.usd.values-cut,lw["at"].values,lw.m.values)
    def path(bs,j,wl,ww):
        c=[0.]
        for b in bs:
            t1,u1,t2,u2=B[j,b]; t=np.r_[t1,t2]; u=np.r_[u1*wl,u2*ww]; c.append(u[np.argsort(t,kind="stable")])
        c=np.r_[0,np.concatenate([np.atleast_1d(x) for x in c[1:]])].cumsum(); return c[-1],(np.maximum.accumulate(c)-c).max()
    dl=pd.DataFrame({"l":[np.mean([g.usd[g.d2==d].sum()-cut*(g.d2==d).sum() for g,_ in P]) for d in days],"w":[np.mean([w.m[w.day==d].sum() for _,w in P]) for d in days]})
    base=None
    for wl,ww in ((1,0),(0,1),(1,.25),(1,.36),(1,.5),(1,.75),(1,1)):
        s=[path(idx,j,wl,ww) for j in range(4)]; q=np.array([path(idx[draws[i]],i%4,wl,ww) for i in range(1200)]); y=dl.l*wl+dl.w*ww; m=np.mean([a for a,_ in s]); f=np.mean([b for _,b in s]); ef=q[:,1].mean(); 
        if base is None: base=(m,f,ef,y.mean()/y.std())
        print("  live x %.2f wave x %.2f: $ %.0f fall %.0f | redrawn: fall mean %.0f p95 %.0f | mean/SD %.2f | $ at the live's seen fall %.0f, at its redrawn fall %.0f, at its SD %.0f"%(wl,ww,m,f,ef,np.percentile(q[:,1],95),y.mean()/y.std(),m*base[1]/f,m*base[2]/ef,y.mean()/y.std()/base[3]*base[0]))
    # band of the gain at an equal SD, whole blocks redrawn
    dl["b"]=[(d-B0)//3 for d in days]; g=[dl[dl.b==b][["l","w"]].values for b in idx]
    for ww in (.36,.5,1):
        z=[]
        for i in range(2000): a=np.concatenate([g[k] for k in draws[i]]); l=a[:,0]; y=l+ww*a[:,1]; z.append(y.mean()/y.std()/(l.mean()/l.std())-1)
        print("   wave x %.2f: gain at an equal SD of the day, %% of the live's $: middle %+.0f [%+.0f; %+.0f], above 0 in %.0f of 100"%(ww,*(100*np.percentile(z,[50,2.5,97.5])),100*np.mean(np.array(z)>0)))
table(W,"named, as read"); table(W,"named, expected (0.8 of 0.41 = 0.33 a lot; live 500/948 of its $)",shift=W.money.mean()-.33,cut=(1-500/948)*L.usd.sum()/len(L)); table(Z,"2 pushes O1, as read")
