# Glue: part A of the review at the verifier's price, over the stored lots of the trade (lots.tsv) and the stored live lots; no tape, no book, no sign of the page H-555; no rule rests on it.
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

V=pd.read_csv("/data/tk1125/mark-fade/verify/perlot.tsv",sep="\t")
def mine(X,c): q=V[V.cell==c][["coin","s","first_after"]].drop_duplicates(["coin","s"]); Y=X.merge(q,on=["coin","s"],how="inner"); Y["money"]=Y.first_after; return Y
W=mine(W,"1O1"); Z=mine(Z,"2O1"); print("matched",len(W),W.money.sum().round(0),len(Z),Z.money.sum().round(0))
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
table({"1":W,"2":Z}[sys.argv[1]],{"1":"named","2":"2 pushes O1"}[sys.argv[1]]+", the verifier's price")
