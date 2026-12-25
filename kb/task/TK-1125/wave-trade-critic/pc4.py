# Glue: BLIND power of the two signs offered in place of B and H (held row; the spot's own part from tapes): $ meets only signs dealt out at random between coin-days or blocks. No rule rests on it.
import pandas as pd, numpy as np, sys
PART=int(sys.argv[1])
S=pd.read_pickle("S3.pkl"); S["T"]=S.sp60/S.f60; S["rT"]=S.f60-S.sp60; N=S[S.named].copy(); L=pd.read_csv("/data/tk1125/mark-fade/trade/lots.tsv",sep="\t",usecols=["cell","coin","s","money"]); L=L[L.cell=="stop 1 push, O1"]; L["cd"]=L.coin+"_"+(L.s//86400000).astype(str); L["blk"]=(L.s//86400000-20727)//3; m=L.money.values; r=np.random.default_rng(2)
def deal(col,key,n=1000):
    Q=N[N[col].notna()]; pool=[g.values.astype(float) for _,g in Q[col].groupby(Q[key])]; ids=L.groupby(key).indices; ks=list(ids); o=[]
    for _ in range(n):
        z=np.empty(len(m)); 
        for k,j in zip(ks,r.integers(0,len(pool),len(ks))): p=pool[j]; z[ids[k]]=np.resize(np.roll(p,r.integers(len(p))),len(ids[k]))
        o.append(z)
    return o
def grp(o): 
    x=[]; c=[]
    for z in o:
        k=z>0
        if 20<k.sum()<len(z)-20: x.append(m[k].mean()-m[~k].mean()); c.append(k.sum())
    return np.std(x),np.mean(c)
G=(("held row",lambda d:d.cap),("spot made under 0.5 of the way (tape rows)",lambda d:(d["T"]<.5).astype(float).where(d["T"].notna())),("spot made under 0.8",lambda d:(d["T"]<.8).astype(float).where(d["T"].notna())),("index in its row 2 % and more",lambda d:(d.irow>=2).astype(float)))
for nm,f in ([G[0],G[3]] if PART==0 else [G[1],G[2]] if PART==1 else []):
    N["k"]=f(N); Q=N[N.k.notna()]; a=grp(deal("k","cd")); b=grp(deal("k","blk")); s=max(a[0],b[0])*np.sqrt(a[1]/max(1,Q.k.sum())); print(nm,"| lots",int(Q.k.sum()),"of",len(Q),"coins",Q.coin[Q.k>0].nunique(),"coin-days",Q.cd[Q.k>0].nunique(),"blocks",Q.blk[Q.k>0].nunique(),"months",Q[Q.k>0].groupby("mo").size().to_dict(),"| SE of the difference %.2f, seen at 80 of 100: %.2f $, Holm over two %.2f $"%(s,2.8*s,3.1*s))
def slope(o):
    x=[]
    for z in o: k=pd.Series(z).rank(pct=True).values; k=k-k.mean(); x.append((k*m).sum()/(k*k).sum())
    return np.std(x)
for c in (("T","rT") if PART==2 else ()): n=N[c].notna().sum(); s=max(slope(deal(c,"cd")),slope(deal(c,"blk")))*np.sqrt(len(m)/n); print("slope on ranks,",c,"lots",n,"SE %.2f seen at %.2f $"%(s,2.8*s))
if PART<2: sys.exit()
K=N[N.cap>0]; print("held: owed yet by the mark, % along (index/mark now against 60 s before)",(-(K.off-K.off60)*1).abs().quantile([.1,.5,.9]).round(2).tolist(),"not held",(N[N.cap==0].off-N[N.cap==0].off60).abs().quantile([.1,.5,.9]).round(2).tolist(),"| held with T known",K["T"].notna().sum(),"T",K["T"].quantile([.1,.5,.9]).round(2).tolist(),"not held",N[N.cap==0]["T"].quantile([.1,.5,.9]).round(2).tolist())
print("push: held",K.push.quantile([.1,.5,.9]).round(2).tolist(),"not",N[N.cap==0].push.quantile([.1,.5,.9]).round(2).tolist(),"| f60 held",K.f60.quantile([.1,.5,.9]).round(1).tolist(),"not",N[N.cap==0].f60.quantile([.1,.5,.9]).round(1).tolist())
so=pd.read_csv("/data/tk1125/mark-spot/sources.tsv",sep="\t"); print(so[so.coin.isin(["IRYSUSDT","AGTUSDT","QUSDT","IDOLUSDT"])][["coin","venue","name","weight"]].to_string(index=False)); T=pd.read_csv("spot.tsv",sep="\t"); print("known by venue",T.assign(k=T.sp60.notna()).groupby("venue").k.agg(["size","sum"]).to_dict("index")); print("tape rows by month",N[N["T"].notna()].groupby("mo").size().to_dict(),"top coins",N[N["T"].notna()].coin.value_counts().head(5).to_dict())
