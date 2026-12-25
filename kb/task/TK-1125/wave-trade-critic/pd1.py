# Glue: months and speed at the verifier's own price per lot (his perlot.tsv, levels of the book); no tape, no sign of H-555 here. Nothing rests on it.
import pandas as pd, numpy as np
P=pd.read_csv("/data/tk1125/mark-fade/verify/perlot.tsv",sep="\t"); P["day"]=P.s//86400000; P["blk"]=(P.day-20727)//3; P["cd"]=P.coin+"_"+P.day.astype(str); P["mo"]=pd.to_datetime(P.s,unit="ms").dt.month; r=np.random.default_rng(3); print(P.cell.unique()); print(P.groupby("cell")[[c for c in P.columns if c.startswith(("his","book","cut","first","s50","s100","a50","a100","moved"))]].mean().round(3).to_string())
def band(d,c):
    o=[]
    for k in ("cd","blk"): g=d.groupby(k)[c].agg(["sum","count"]).dropna().values; i=r.integers(0,len(g),(4000,len(g))); x=g[i].sum(1); o.append(np.percentile(x[:,0]/x[:,1],[2.5,97.5]))
    o=np.array(o); return "[%+.2f; %+.2f]"%(o[:,0].min(),o[:,1].max())
for c0 in ("1/1O1","1O1","2O1"):
    d=P[P.cell==c0]
    if len(d)==0: continue
    for c in ("first_after","moved_s50","moved_s100","moved_a50","moved_a100"):
        print(c0,c,"all %+.3f"%d[c].mean(),band(d,c),*("| %s n %d %+.2f %s"%(n,len(q),q[c].mean(),band(q,c)) for n,q in (("Oct",d[d.mo==10]),("Nov",d[d.mo==11]),("Dec",d[d.mo==12]),("Nov+Dec",d[d.mo>10]))))
