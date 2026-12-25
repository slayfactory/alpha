# Glue: BLIND power for H-560 and the two wider forms: the lots' $ (step (f)) meet only signs dealt out at random between coin-days or blocks; the true pairing is never formed. No rule rests on it.
import pandas as pd, numpy as np, sys
E=pd.read_pickle("E.pkl"); L=pd.read_csv("/data/tk1125/mark-fade/held/rows.tsv",sep="\t",usecols=["coin","s","ours"]).dropna(); L["day"]=L.s//86400000; L["cd"]=L.coin+"_"+L.day.astype(str); L["blk"]=(L.day-20727)//3; L=L.sample(frac=1,random_state=4).sort_values(["cd"],kind="stable").reset_index(drop=True); m=L.ours.values; r=np.random.default_rng(int(sys.argv[1])); part=int(sys.argv[1])
if part==0: print("lots",len(m),"SD",round(m.std(),2),"mean",round(m.mean(),2))
def deal(Q,col,key,n=700):
    pool=[g.values.astype(float) for _,g in Q[col].groupby(Q[key])]; ids=L.groupby(key).indices; ks=list(ids)
    for _ in range(n):
        z=np.empty(len(m))
        for k,j in zip(ks,r.integers(0,len(pool),len(ks))): p=pool[j]; z[ids[k]]=np.resize(np.roll(p,r.integers(len(p))),len(ids[k]))
        yield z
def group(Q,nm):
    k=int(Q.k.sum()); se=[]
    for key in ("cd","blk"):
        x=[];c=[]
        for z in deal(Q,"k",key):
            g=z>0
            if 10<g.sum()<len(z)-10: x.append(m[g].mean()-m[~g].mean()); c.append(1/g.sum()+1/(~g).sum())
        se.append(np.std(x)*np.sqrt((1/k+1/(len(Q)-k))/np.mean(c)))
    s=max(se); print("%s | %d of %d lots, coin-days %d | SE %.2f (coin-days %.2f, blocks %.2f) | seen at 80 of 100 %.2f $, Holm over two %.2f"%(nm,k,len(Q),Q.cd[Q.k>0].nunique(),s,*se,2.8*s,3.1*s))
def slope(Q,c,nm):
    se=[]
    for key in ("cd","blk"):
        x=[]
        for z in deal(Q,c,key): k=pd.Series(z).rank(pct=True).values; k=k-k.mean(); x.append((k*m).sum()/(k*k).sum())
        se.append(np.std(x))
    s=max(se)*np.sqrt(len(m)/len(Q)); print("%s slope end to end | %d lots | SE %.2f | seen %.2f $, Holm over two %.2f"%(nm,len(Q),s,2.8*s,3.1*s))
F=E[E.held==0]; Z=F[F.sp.notna()]; g=lambda Q,k:Q.assign(k=np.asarray(k).astype(float))
if part==0: group(g(E,E["T"]),"T against all"); group(g(E[E["T"]|(E.held>0)],E["T"][E["T"]|(E.held>0)]),"T against the held rows"); group(g(E,E["T"]&~E.L),"N against all")
if part==1: group(g(Z,Z.sp<.3),"spot owes under 0.3 (not held)"); slope(Z,"sp","spot owes")
if part==2: group(g(F,F.fu<.3),"futures' own under 0.3 (not held)"); slope(F,"fu","futures' own")
