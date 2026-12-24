# Glue: review tables over stored lots; no tape, no book, no rule rests on it.
from base import *
L=pd.read_pickle(P+"lots4.pkl"); k=["phase","coin","sd","t_in_ms"]
m=pd.concat([pd.read_csv(P+f"x/x1/p{p}/macd-shape.tsv",sep="\t",low_memory=False) for p in (0,250,500,750)]); L=L.merge(m[k+[c for c in m.columns if c.startswith("mx_")]].drop_duplicates(k),on=k,how="left")
q=L[L.how==30]
for c in ("mx_hold_s","mx_lag_pb_s","mx_lag_fav_s","mx_giveback_bps","mx_capture","mx_bars"): 
    v=pd.to_numeric(q[c],errors="coerce"); print(c,v.notna().sum()/4,v.quantile([.05,.25,.5,.75,.95]).round(2).tolist())
h=(q.t_out_ms-q.t_in_ms)/1000; tb=h-pd.to_numeric(q.mx_lag_pb_s,errors="coerce"); print("time of the best price after the fill, s",tb.quantile([.05,.25,.5,.75,.95]).round(2).tolist(),"best by 5 s: %.0f of 100"%(100*(tb<=5).mean()))
print("## fill 250 ms and more after a 1%+ row"); a=L.fill_since1.between(50,249); b=L.fill_since1>=250; print("50-249",mb(L[a])); print("250+",mb(L[b])); print("diff",diff(L[a],L[b])); print("250+ against all the rest",diff(L[~b],L[b]))
old=b&(L.t_in_ms-L.fill_since1>L.t_arr)&(L.fill_since1>=254); print("order stood before the row, filled 254 ms+ after it (a taking back at the row could catch)",mb(L[old])); new=b&~old; print("order came after the row",mb(L[new]))
def dd4(q): return round(np.mean([dd(g) for _,g in q.groupby("phase")]),1)
print("without 'old': $",L.usd[~old].sum()/4,"dd",dd4(L[~old]))
print("## stop cost in crowded hours"); s=L[L.how==4]; c=s.hc>=20; print(mb(s[c]),"\n",mb(s[~c]),"\n",diff(s[c],s[~c])); x=s[c]; hh=pd.to_datetime(x.hr*3600,unit="s"); print((x.groupby([hh,"coin"]).R.agg(["size","mean"])).round(2).to_string())
print("## worst single lots",L.drop_duplicates(["coin","t_in_ms"]).sort_values("usd")[["coin","t_in_ms","usd","hc","r_pct"]].head(8).round(2).to_string())
print("won of 100 by month",L.groupby("mo").usd.apply(lambda v:round(100*(v>0).mean(),1)).to_dict())
