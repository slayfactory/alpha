# peresidka test: where the gain of later exits comes from (state at the plain MACD break), MFE / MAE of filters and exits; path sampled each 0.25 s
import numpy as np,pandas as pd,os
D="/data/tk1125/idea-scan-critic/"; X=pd.read_pickle(D+"lots.pkl").reset_index(drop=True); X["usd"]=(1e4*X.net_usd/X.net_bps).replace([np.inf,-np.inf],np.nan).fillna(500).clip(0,500.01); B=250; PA=np.load(D+"path.npy"); S=pd.read_pickle(D+"sig.pkl"); Z=pd.read_pickle(D+"sig2A.pkl").join(pd.read_pickle(D+"sig2B.pkl").drop(columns=["tg","dep"])); Q=pd.read_pickle(D+"tgt.pkl"); Z["s_T"]=S.s_T_zero
pin,sd,t0=X.p_in.values,X.sd.values,X.t_in_ms.values; day=(t0+4*3600000)//86400000; ts,pst,tick=S.ts.values,S.pst.values,S.tick.values; U=X.usd.values/1e4; bk=X.net_usd.values; J=X.job.values; rg=np.random.default_rng(3); N=len(X); G=(1e4*sd[:,None]*(PA/pin[:,None]-1)).astype(np.float32); up=np.maximum.accumulate(G,1); dn=np.minimum.accumulate(G,1); pu=X.groupby(["phase","job","coin","pos","sd"]).usd.transform("sum").values; K=[X[c].values for c in("phase","job","coin","pos","sd")]
hP=np.minimum((Z.s_hump0.values-t0).astype(float),300000.); kP=np.clip(np.round(hP/B).astype(int),0,PA.shape[1]-1); I=np.arange(N); gP=G[I,np.maximum(kP-1,0)]; plus=gP>4.9
def val(h,lim):
    k=np.clip(np.round(h/B).astype(int),0,PA.shape[1]-1); e=np.minimum(h,ts-t0); st=(ts-t0)<h; pe=np.where(st,pst,PA[I,k]); y=1e4*sd*((pe-sd*2*tick)/pin-1)-4.9
    if lim: tg=Q.t_thru.values-t0; ok=(tg<e)&(Q.usd1s.fillna(0).values>=pu); y=np.where(ok,Q.y.values,y); e=np.where(ok,tg,e)
    return y*U,e
ci=lambda z:(lambda g:(lambda b:f"{g.sum():.0f} [{np.percentile(b,5):.0f}..{np.percentile(b,95):.0f}]")(g[rg.integers(0,len(g),(3000,len(g)))].sum(1)))(pd.Series(z).groupby(day).sum().values/4); mo=lambda z:(pd.Series(z).groupby(J).sum()/4).round().astype(int).tolist()
def mm(e,m=slice(None)): k=np.clip((e/B).astype(int),0,PA.shape[1]-1); a=up[I,k][m]; b=dn[I,k][m]; w=X.usd.values[m]; return f"MFE {np.average(a,weights=w):.0f} MAE {np.average(b,weights=w):.0f} q95 {np.quantile(b,.05):.0f}"
print("lots in plus at the plain break",round(plus.mean(),2),"their book",round(bk[plus].sum()/4),"the rest",round(bk[~plus].sum()/4))
yP,eP=val(hP,False); print("plain break",round(yP.sum()/4),mm(eP))
T=lambda s:np.full(N,s*1000.)
for n,h,lim in(("timer10",T(10),0),("half,20s",T(20),1),("half,300s",T(300),1),("T_zero",None,0),("plain+limit",hP,1),("hump30",None,0),("hump30",None,1),("cvd30",None,0),("cvd30",None,1),("intens",None,0),("intens",None,1),("absorb",None,0)):
    if h is None: h=np.minimum((Z["s_"+("T" if n=="T_zero" else n)].values-t0).astype(float),300000.)
    y,e=val(h,lim); d=y-yP; h2=np.where(plus,h,np.minimum(h,hP)); y2,e2=val(h2,lim); L=pd.Series(y2).groupby(K).sum(); lat=e>eP
    print(f"{n+('+limit' if lim else ''):16s} net {y.sum()/4:.0f} gain over plain {d.sum()/4:.0f}: held longer, in plus {d[lat&plus].sum()/4:.0f}, in minus {d[lat&~plus].sum()/4:.0f}, closed earlier {d[~lat].sum()/4:.0f} | {mm(e)} || minus leaves at the plain break: net {y2.sum()/4:.0f} loss {L[L<0].sum()/4:.0f} w50 {np.sort(L.values)[:200].sum()/4:.0f} mo {mo(y2)} -plain {ci(y2-yP)} {mo(y2-yP)} {mm(e2)}")
f=X[X.lot==1].set_index(["phase","job","coin","pos","sd"]); a=X.join(f.pre.rename("z"),on=["phase","job","coin","pos","sd"]).z.values<=300; b=X.join(f.m5_fill.rename("z"),on=["phase","job","coin","pos","sd"]).z.values>=186.7; l=(X.pre_s<=300)&(X.m5_lvl>=186.7)
print("-- filters, engine's stored mfe_bps / mae_bps, $-weighted")
for n,m in(("book",a|True),("hour<=3% kept",a),("hour dropped",~a),("m5 kept",b),("m5 dropped",~b),("both kept",a&b),("both dropped",~(a&b)),("placement form kept",l.values),("placement dropped",~l.values)):
    x=X[m]; w=x.usd; av=lambda c:np.average(x[c],weights=w); print(f"{n:20s} lots {len(x)/4:5.0f} net bps {1e4*x.net_usd.sum()/w.sum():6.1f} MFE {av('mfe_bps'):5.0f} MAE {av('mae_bps'):5.0f} ratio {-av('mfe_bps')/av('mae_bps'):.2f} MAE q95 {x.mae_bps.quantile(.05):.0f} kept of MFE {1e4*x.net_usd.sum()/w.sum()/av('mfe_bps'):.2f} by month MFE/MAE {[round(-np.average(g.mfe_bps,weights=g.usd)/np.average(g.mae_bps,weights=g.usd),2) for _,g in x.groupby('job')]}")
