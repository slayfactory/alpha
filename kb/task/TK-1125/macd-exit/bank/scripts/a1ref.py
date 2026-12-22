# TK-1125: reference trades of the entry without a ladder for the engine port
import pandas as pd
d=pd.read_pickle("react5.pkl"); a=d[(d.kind=="B")&(d.X==.04)&(d.dp==0)&(d.W==300)&(d.wt<=5000)].sort_values(["coin","t0"]); a.to_csv("a1-ref-sleep-stop.tsv",sep="\t",index=False); print("sleep stop",len(a),round(a.usd.sum()))
r=pd.read_pickle("react7.pkl"); r=r[(r.X==.04)&(r.wt<=5000)&r.D.isin([0,.005])&r.ex.isin(["p12","flow"])&r.Y.isin([.05,9.])].sort_values(["D","ex","Y","coin","t0"]); r.to_csv("a1-ref-avg-stop.tsv",sep="\t",index=False); print(r.groupby(["D","ex","Y"]).usd.agg(["size","sum"]).round(0)); print(list(a.columns)); print(a.head(2).to_string())
