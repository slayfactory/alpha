import pandas as pd, numpy as np
D="/data/tk1125/retune-site-macd-p/dump/"
f=pd.read_csv(D+"fills.tsv",sep="\t"); s=pd.read_csv(D+"macd-shape.tsv",sep="\t")
k=["coin","pos","lot","sd","t_in_ms"]
d=f.merge(s[k+["mx_kind","mx_hold_s","mx_p_entry_fav","mx_p_nrun","mx_brk_new","mx_capture"]],on=k,validate="1:1")
d["gross"]=d.sd*(d.p_out-d.p_in)/d.p_in*1e4; d["fee"]=d.gross-d.net_bps
d["m"]=pd.to_datetime(d.t_in_ms+4*3600000,unit="ms").dt.strftime("%m")
L=d[d.net_usd<0]; W=d[d.net_usd>=0]
print("lots",len(d),"net",round(d.net_usd.sum()),"win",len(W),round(W.net_usd.sum()),"loss",len(L),round(L.net_usd.sum()),"fee bps",d.fee.median())
def tab(name,g,x=d):
    r=x.groupby(g,observed=True).agg(n=("net_usd","size"),usd=("net_usd","sum"),med=("net_bps","median"),loss=("net_usd",lambda v:v[v<0].sum()),winp=("net_usd",lambda v:100*(v>=0).mean())).round(1); print("\n"+name); print(r.to_string())
c=np.select([L.gross>=0,L.mfe_bps>=3*L.fee,L.mfe_bps>=L.fee],["1 move up, fee ate it","2 was >=3 fees in profit, gave back","3 was above fee, gave back"],"4 never above fee")
tab("losers by path",pd.Series(c,index=L.index),L); print(pd.crosstab(pd.Series(c,index=L.index),L.m,values=L.net_usd,aggfunc="sum").round(0).to_string())
tab("loss size bps",pd.cut(d.net_bps,[-1e5,-200,-100,-50,-20,0,1e5]))
tab("month",d.m); tab("side","sd"); tab("rung","rung"); tab("nth lot","lot") if d.lot.nunique()<15 else None
tab("hold",pd.cut(d.mx_hold_s,[0,2,3,4,5,6,8,10,1e4])); tab("entry colour in favour","mx_p_entry_fav"); tab("run bars before break",pd.cut(d.mx_p_nrun,[0,1,2,4,8,16,999])); tab("how","how"); tab("new high after exit","mx_brk_new")
tab("hour gmt+4",(pd.to_datetime(d.t_in_ms+4*3600000,unit="ms").dt.hour//4)*4)
q=d.groupby("coin").net_usd.sum().sort_values(); print("\ncoins",len(q),"neg",(q<0).sum(),round(q[q<0].sum())); print(q.head(10).round(0).to_dict()); print(q.tail(6).round(0).to_dict())
d["day"]=pd.to_datetime(d.t_in_ms+4*3600000,unit="ms").dt.date; q=d.groupby("day").net_usd.sum().sort_values(); print("days",len(q),"neg",(q<0).sum()); print({str(a):round(b) for a,b in q.head(6).items()}); print({str(a):round(b) for a,b in q.tail(4).items()})
p=d.groupby(["coin","pos","sd"]).agg(u=("net_usd","sum"),n=("net_usd","size")); tab("position lots",p.n.clip(upper=8),p.rename(columns={"u":"net_usd"}).assign(net_bps=p.u))
