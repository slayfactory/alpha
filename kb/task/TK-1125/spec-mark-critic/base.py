# Glue: joins stored lots with the stored neighbours of mark rows (near.rs); no tape, no book; review labels only, no rule or backtest rests on it.
import pandas as pd, numpy as np, sys
sys.path.insert(0,"/data/tk1125/critic-recheck"); from lib import *
P="/data/tk1125/critic-mark/"
L=pd.read_pickle(P+"lots.pkl"); N=pd.read_csv(P+"near.tsv",sep="\t"); B=pd.read_pickle(P+"blows.pkl")
def ev(k): return N[N.kind==k].drop(columns="kind").set_index("id").add_prefix(k+"_")
for k in ("blow","send","arr","fill","out"): L=L.join(ev(k),on="id")
L["R"]=L.usd/5; L["mo"]=pd.to_datetime(L.t_in_ms,unit="ms").dt.month; L["blk"]=(L.day-B0)//3; L["cd"]=L.coin+"_"+L.day.astype(str)
def mb(d,v="R",draws=4000):
    d=d[d[v].notna()]
    if len(d)<8: return "n %.1f"%(len(d)/4)
    o=[]
    for key in ("cd","blk"):
        s=d.groupby(key)[v].agg(["sum","size"]).values; r=np.random.default_rng(1); i=r.integers(0,len(s),(draws,len(s))); q=s[i].sum(1); o.append(np.percentile(q[:,0]/q[:,1],[2.5,97.5]))
    return "a grid %.1f | $ %.0f | %s a lot %+.2f coin-days [%+.2f;%+.2f] blocks [%+.2f;%+.2f] | cd %d"%(len(d)/4,d.usd.sum()/4,v,d[v].mean(),*o[0],*o[1],d.cd.nunique())
def diff(a,b,v="R",draws=4000):
    o=[]
    for key in ("cd","blk"):
        ks=sorted(set(a[key])|set(b[key])); f=lambda d:d.groupby(key)[v].agg(["sum","size"]).reindex(ks,fill_value=0).values; x,y=f(a),f(b); r=np.random.default_rng(1); i=r.integers(0,len(ks),(draws,len(ks))); p,q=x[i].sum(1),y[i].sum(1); o.append(np.nanpercentile(p[:,0]/p[:,1]-q[:,0]/q[:,1],[2.5,97.5]))
    return "%+.2f coin-days [%+.2f;%+.2f] blocks [%+.2f;%+.2f]"%(a[v].mean()-b[v].mean(),*o[0],*o[1])
