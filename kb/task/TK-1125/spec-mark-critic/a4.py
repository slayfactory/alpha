# Glue: review tables over stored lots and the stored blow list; no tape, no book, no rule rests on it.
from base import *
B["dep"]=(B.ext/B.ref-1).abs()*100; B["day"]=B.t0//86400000; B["hr"]=B.t0//3600000
print("blow list days",B.day.min()-B0,B.day.max()-B0,"coins",B.coin.nunique(),"5%+",(B.dep>=5).sum(),"steps",B.step_pct.lt(.01).mean())
def crowd(dep,win,same=True):
    b=B[B.dep>=dep]; out=np.zeros(len(L),int)
    for w in (-1,1):
        x=b[b.way==w] if same else b; x=x.sort_values("t0"); t=x.t0.values; c=x.coin.values; m=np.where(-L.sd==w)[0]
        for i in m:
            z=L.t_arr.values[i]; a,e=np.searchsorted(t,[z-win,z]); s=set(c[a:e]); s.discard(L.coin.values[i]); out[i]=len(s)
    return out
for nm,dep,win in (("2.5%+ in 60 s",2.5,60000),("2.5%+ in 10 min",2.5,600000),("5%+ in 10 min",5,600000),("2.5%+ in 60 min",2.5,3600000)):
    L["c"]=crowd(dep,win); print("## other coins the same way,",nm,"known at the arrival")
    for a,b in ((0,1),(1,2),(2,4),(4,8),(8,16),(16,999)): print("  %d-%d"%(a,b-1),mb(L[(L.c>=a)&(L.c<b)]))
    L["c_"+nm]=L.c
print("## hours (UTC), the most coins with a 2.5%+ blow one way"); h=B.groupby(["hr","way"]).coin.nunique().unstack(fill_value=0); h["mx"]=h.max(axis=1); L["hr"]=L.t_in_ms//3600000; L["hc"]=L.hr.map(h.mx).fillna(0)
L["hu"]=L["size"]
top=h.sort_values("mx",ascending=False).head(14); g=L.groupby("hr").agg(lots=("R","size"),usd=("usd","sum"),coins=("coin","nunique")); g[["lots","usd"]]/=4
t=top.join(g).fillna(0); t.index=pd.to_datetime(t.index*3600,unit="s"); t.columns=["fall","rise","mx","lots","usd","coins"]; print(t.round(1).to_string())
for a,b in ((0,3),(3,5),(5,10),(10,20),(20,999)): q=L[(L.hc>=a)&(L.hc<b)]; print("hour of %d-%d coins"%(a,b-1),mb(q),"| hours",((h.mx>=a)&(h.mx<b)).sum(),"| lots with the move/ against %.1f"%(len(q)/4))
print("## furthest fall, grid by grid"); parts=[]
for p,q in L.groupby("phase"):
    q=q.sort_values("t_out_ms"); v=np.r_[0,q.usd.cumsum().values]; pk=np.maximum.accumulate(v); e=(pk-v).argmax(); s=v[:e+1].argmax(); z=q.iloc[s:e]; print(p,"fall %.1f"%((pk-v).max()),pd.Timestamp(z.t_out_ms.iloc[0],unit="ms"),pd.Timestamp(z.t_out_ms.iloc[-1],unit="ms"),"lots",len(z),"in hours of 5+/10+/20+ coins $",[round(z.usd[z.hc>=k].sum(),1) for k in (5,10,20)],"lots",[int((z.hc>=k).sum()) for k in (5,10,20)]); print("   ",z.groupby(["coin",pd.to_datetime(z.t_in_ms//3600000*3600,unit="s")]).usd.sum().sort_values().round(1).head(6).to_dict())
print("## 4 December"); q=L[(L.day==B0+64)]; print(mb(q)); x=q.groupby([pd.to_datetime(q.hr*3600,unit="s"),"coin","sd"]).agg(n=("R","size"),usd=("usd","sum")); x/=4; print(x.round(2).to_string())
print("worst days $",(L.groupby("day").usd.sum()/4).sort_values().head(8).round(1).rename(lambda d:str(pd.Timestamp(d,unit="D").date())).to_dict()); 
print("## open at once"); mxs=[]
for p,q in L.groupby("phase"):
    ev2=sorted([(a,1,s) for a,s in zip(q.t_in_ms,q["size"])]+[(b,-1,-s) for b,s in zip(q.t_out_ms,q["size"])],key=lambda r:(r[0],r[1])); n=u=0; mn=mu=0
    for _,a,s in ev2: n+=a; u+=s; mn=max(mn,n); mu=max(mu,u)
    mxs.append((mn,round(mu)))
print(mxs); L.drop(columns=["c"]).to_pickle(P+"lots4.pkl")
D=pd.read_pickle(O+"/d954.pkl"); k=["phase","coin","sd","t_in_ms"]; D["phase"]=D.phase.astype(int); r=D.merge(L[k+["R"]],on=k,how="left",suffixes=("","_g")); r=r[r.R.isna()] if "R" in D else r[r["R"].isna()]; r["hc"]=(r.t_in_ms//3600000).map(h.mx).fillna(0); print("refused by the deposit",len(r)/4,r.usd.sum()/4,"hours of 5+/10+/20+",[(int((r.hc>=k).sum())/4,round(r.usd[r.hc>=k].sum()/4,1)) for k in (5,10,20)])
