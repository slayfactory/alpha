# Glue: review tables over stored orders and lots; no tape, no book, no rule rests on it.
from base import *
X=P+"x/x1"; o=pd.concat([pd.read_csv(f"{X}/p{p}/blow-orders.tsv",sep="\t",low_memory=False) for p in (0,250,500,750)]); o=o[o.coin!="LYNUSDT"].copy(); o["day"]=o.t_blow_ms//86400000
st=B[B.step_pct.notna()].assign(day=B.t0//86400000).groupby(["coin","day"]).step_pct.median(); o["st"]=[st.get((c,d),np.nan) for c,d in zip(o.coin,o.day)]
F=pd.read_pickle(O+"/fd.pkl"); fm=F.assign(day=F.t_in_ms//86400000).groupby(["coin","day"]).fine1.max(); o["f1"]=[fm.get((c,d),None) for c,d in zip(o.coin,o.day)]
x=o[o.f1.notna()]; print("orders",len(o)/4,"step known",o.st.notna().sum()/4,"agree with the lots' flag",((x.st<.01)==x.f1.astype(bool)).mean()); o["fine"]=np.where(o.f1.notna(),o.f1.fillna(False).astype(bool),o.st<.01)
for c in ("t_order_ms","t_gone_ms"): o[c]=pd.to_numeric(o[c],errors="coerce")
q=o[o.fine&o.t_order_ms.notna()&(o.gone!="not sent")].copy(); d=(q.extreme/q.ref_price-1).abs(); q["stop"]=(d*.25*100).clip(.3,5); q["size"]=(5/((q.stop+.049)/100)).clip(upper=500); print("fine orders sent a grid",len(q)/4,q.gone.value_counts().div(4).to_dict(),"rest ms",(q.t_gone_ms-q.t_order_ms).describe(percentiles=[.1,.5,.9]).round(0).to_dict())
D=pd.read_pickle(O+"/d954.pkl").reset_index(drop=True); D["phase"]=D.phase.astype(int); D["t_blow_ms"]=D.t_blow_ms.astype("int64"); k=["phase","coin","sd","t_blow_ms"]
q=q.merge(D[k+["t_in_ms","t_out_ms","size","usd"]].rename(columns={"size":"lot"}),on=k,how="left"); print("lots found",q.usd.notna().sum()/4,"of",len(D)/4)
q["end"]=np.where(q.usd.notna(),q.t_in_ms,q.t_gone_ms); print("size of the plan / of the lot",(q["size"]/q.lot).describe(percentiles=[.05,.5,.95]).round(3).to_dict())
res=[]
for p,g in q.groupby("phase"):
    g=g.sort_values("t_order_ms"); e=sorted([(a,1) for a in g.t_order_ms]+[(b,-1) for b in g.end]); n=mx=0; w=None
    for t,s in e:
        n+=s
        if n>mx: mx,w=n,t
    # the exchange at 1x: a resting order holds its size; an order is taken only while it fits
    held=[]; got=0.; cnt=0; ref=0; lost=0.
    for r in g.itertuples():
        held=[h for h in held if h[0]>r.t_order_ms]
        s=getattr(r,"size") if False else r.size
    res.append((p,mx,str(pd.Timestamp(w,unit="ms"))))
print("most orders resting at once",res)
def hold(g,cap):
    held=[]; out=[]
    for a,b,c,s,l,u in zip(g.t_order_ms,g.end,g.t_out_ms,g["size"],g.lot,g.usd):
        held=[h for h in held if h[0]>a]; now=0
        for h in held: now+= h[1]
        if now+s<=cap+1e-9:
            held.append((c if u==u else b,s)); out.append(u if u==u else 0.)
        else: out.append(np.nan)
    return np.array(out)
for cap in (500,1000,2500,1e9):
    v=[];ref=[];ddv=[]
    for p,g in q.groupby("phase"):
        g=g.sort_values("t_order_ms"); y=hold(g,cap); v.append(np.nansum(y)); ref.append((np.isnan(y).sum(),(np.isnan(y)&g.usd.notna().values).sum(),g.usd.values[np.isnan(y)&g.usd.notna().values].sum())); h=g.assign(u=y); h=h[h.usd.notna()&h.u.notna()].sort_values("t_out_ms"); c=np.r_[0,h.u.cumsum()]; ddv.append((np.maximum.accumulate(c)-c).max())
    print("resting orders hold their size, cap",cap,"$ a grid %.0f"%np.mean(v),"dd %.0f"%np.mean(ddv),"refused orders, of them lots, their $",np.mean(ref,axis=0).round(1).tolist())
mo=[]
for p,g in D.groupby("phase"):
    e=sorted([(a,1,s) for a,s in zip(g.t_in_ms,g["size"])]+[(b,-1,-s) for b,s in zip(g.t_out_ms,g["size"])],key=lambda r:(r[0],r[1])); n=u=mn=mu=0
    for _,a,s in e: n+=a;u+=s;mn=max(mn,n);mu=max(mu,u)
    mo.append((mn,round(mu)))
print("every fill taken: most open at once, $",mo)
near=[]
for p,g in q.groupby("phase"):
    t=np.sort(g.t_order_ms.values); i=np.searchsorted(t,t-10000); near.append(np.max(np.arange(len(t))-i+1))
print("most orders sent in 10 s",near)
