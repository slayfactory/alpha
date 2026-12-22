import pandas as pd,numpy as np
R="/data/tk1125/top-loss/"; l=pd.read_csv(R+"lots.csv"); p=pd.read_csv(R+"pos.csv"); print(len(l),len(p),round(p.net.sum()),p.coin.eq("LYNUSDT").sum())
l=l.merge(p[["job","coin","pos","sd","te"]],on=["job","coin","pos","sd"],how="left"); print("no exit",l.te.isna().sum())
e=pd.concat([pd.DataFrame(dict(t=l.t_in,d=500)),pd.DataFrame(dict(t=l.te,d=-500))]).sort_values(["t","d"]); e["x"]=e.d.cumsum()
print("peak filled $",e.x.max(),pd.to_datetime(e.t[e.x.idxmax()].max() if hasattr(e.t[e.x.idxmax()],'max') else e.t[e.x.idxmax()],unit="ms"))
dt=e.t.shift(-1)-e.t; 
print("share of time in a position %.2f%%"%(100*dt[e.x>0].sum()/(e.t.max()-e.t.min())))
pk=e.assign(day=e.t//86400000).groupby("day").x.max(); print("daily peak quantiles",pk.quantile([.5,.75,.9,.95,1]).to_dict())
print("coin peak",l.groupby(["job","coin","pos","sd"]).size().max()*500)
q=p.sort_values("te"); c=q.net.cumsum(); dd=(c-c.cummax()); print("trade-level dd",round(dd.min()),"net",round(c.iloc[-1]),"by month",p.groupby("job").net.sum().round().to_dict(),"worst pos",round(p.net.min()),"days",(p.te.max()-p.t0.min())/864e5)
d=p.groupby((p.te+4*3600000)//86400000).net.sum(); print("worst day",round(d.min()))
