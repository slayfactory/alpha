import numpy as np, pandas as pd
F=pd.read_csv("mfe-fills.csv.gz"); G=pd.read_csv("mfe-feats.csv.gz"); F=F[F["var"]=="b"]
d=F.merge(G[["sym","D","sd","rung","t_in","mae","mfe","t_mfe","t_mae"]],on=["sym","D","sd","rung","t_in"])
d["coin"]=d.sym.str.replace("USDT",""); d["tin"]=pd.to_datetime(d.t_in,unit="ms")
d["per"]=np.where(d.tin>="2026-10-14","month","before")
d["v"]=d.unit/d.p_in*1e4; fi=np.where(d.vid>=2,3.5,1.4)
T=["AIN","BULLA","Q","PTB","UAI","ARIA","AGT","IRYS","ICNT","BR","EPIC","TRUTH"]
out={}
for nm,x in [("take 1 V",d.v),("take 2 V",2*d.v),("take 4 V",4*d.v),("take 0.5 %",50+0*d.v),("take 1 %",100+0*d.v),("take 2 %",200+0*d.v)]:
    hit=d.mfe>=x+5; d[nm]=np.where(hit,x-fi-1.4,d.net)*0.05
d["base"]=d.usd
cols=["base","take 1 V","take 2 V","take 4 V","take 0.5 %","take 1 %","take 2 %"]
pd.set_option("display.width",220)
for per in ["month","before"]:
    print("==",per); print(d[(d.per==per)&d.coin.isin(T)].groupby("coin")[cols].sum().reindex(T).round(0).to_string())
m=d[(d.per=="month")&d.coin.isin(T)]; print("median V, % of entry:", (m.groupby("coin").v.median()/100).round(2).reindex(T).to_dict())
l=m[m.net<=0]; print("losers: median MFE %, median t_mfe s:", {c:(round(g.mfe.median()/100,2), round(g.t_mfe.median()/1000,1)) for c,g in l.groupby("coin")})
