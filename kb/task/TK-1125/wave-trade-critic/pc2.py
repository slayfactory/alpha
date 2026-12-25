# Glue: BLIND power of the page H-555: the lots' $ get signs dealt out at random between coin-days or blocks; the true pairing is never formed or printed. No rule rests on it.
import pandas as pd, numpy as np
S=pd.read_pickle("S.pkl"); L=pd.read_csv("/data/tk1125/mark-fade/trade/lots.tsv",sep="\t",usecols=["cell","coin","s","money"]); L=L[L.cell=="stop 1 push, O1"]; L["cd"]=L.coin+"_"+(L.s//86400000).astype(str); L["blk"]=(L.s//86400000-20727)//3; r=np.random.default_rng(1); m=L.money.values
print("SD of a lot",round(m.std(),2),"n",len(m))
def deal(v,key):
    Q=S[S.named&S[v].notna()]; rk=Q[v].rank(pct=True); pool=[g.values for _,g in rk.groupby(Q[key])]; ids=L.groupby(key).indices; ks=list(ids); out=[]
    for _ in range(3000):
        z=np.empty(len(m)); o=r.integers(0,len(pool),len(ks))
        for k,j in zip(ks,o): p=pool[j]; i=ids[k]; z[i]=np.resize(np.roll(p,r.integers(len(p))),len(i))
        z=pd.Series(z).rank(pct=True).values; zc=z-z.mean(); b=(zc*m).sum()/(zc*zc).sum(); h=m[z<=np.median(z)].mean()-m[z>np.median(z)].mean(); out.append((b,h))
    o=np.array(out); return o.std(0)
for v in ("B","H","Bs","age","gap"):
    a,b=deal(v,"cd"),deal(v,"blk"); s=np.maximum(a,b); n=S[S.named][v].notna().sum(); f=np.sqrt(len(m)/n); print(v,"known",n,"| SE of the slope by coin-days %.2f, blocks %.2f | seen at 80 of 100 (2.8 SE, Holm over two 3.1): slope %.2f / %.2f $ | halves apart %.2f / %.2f $"%(a[0],b[0],2.8*s[0]*f,3.1*s[0]*f,2.8*s[1]*f,3.1*s[1]*f))
# what a removal of half the lots does to the fall when it means nothing: lot by lot inside a day, and whole coin-days
L=pd.read_csv("/data/tk1125/mark-fade/trade/lots.tsv",sep="\t",usecols=["cell","coin","s","at","money"]); L=L[L.cell=="stop 1 push, O1"].sort_values("at").reset_index(drop=True); L["day"]=L.s//86400000; L["cd"]=L.coin+"_"+L.day.astype(str); L["ch"]=L.coin+"_"+(L.s//3600000).astype(str); u=L.money.values
def fall(x): c=np.r_[0,np.cumsum(x)]; return (np.maximum.accumulate(c)-c).max()
for nm,k in (("lot by lot",None),("whole coin-hours","ch"),("whole coin-days","cd")):
    o=[]
    for _ in range(1000):
        if k is None: keep=r.random(len(u))<.5
        else: g=L[k].unique(); t=set(g[r.random(len(g))<.5]); keep=L[k].isin(t).values
        x=np.where(keep,u,0); o.append((x.sum(),fall(x)))
    o=np.array(o); print("half out at random,",nm,"$ %.0f"%o[:,0].mean(),"fall middle %.0f, 5 - 95 of 100"%np.median(o[:,1]),np.percentile(o[:,1],[5,95]).round(0),"| $ over fall 5 - 95",np.percentile(o[:,0]/o[:,1],[5,50,95]).round(1),"(whole: %.1f)"%(u.sum()/fall(u)))
