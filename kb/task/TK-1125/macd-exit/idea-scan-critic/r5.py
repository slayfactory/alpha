import numpy as np,pandas as pd,time
D="/data/tk1125/idea-scan-critic/"; X=pd.read_pickle(D+"lots.pkl").reset_index(drop=True); X["usd"]=(1e4*X.net_usd/X.net_bps).replace([np.inf,-np.inf],np.nan).fillna(500).clip(0,500.01); B=250; PA=np.load(D+"path.npy"); S=pd.read_pickle(D+"sig.pkl"); R=pd.read_pickle(D+"sig2A.pkl").join(pd.read_pickle(D+"sig2B.pkl").drop(columns=["tg","dep"]))
pin,sd,t0=X.p_in.values,X.sd.values,X.t_in_ms.values; day=(t0+4*3600000)//86400000; ts,pst,tick,tg,dep=S.ts.values,S.pst.values,S.tick.values,R.tg.values-t0,R.dep.values; U=X.usd.values/1e4; bk=X.net_usd.values; J=X.job.values; rg=np.random.default_rng(7); K=[X[c].values for c in("phase","job","coin","pos","sd")]
def val(h,tgt=False,dl=0):
    k=np.clip(np.round((h+dl)/B).astype(int),0,PA.shape[1]-1); st=(ts-t0)<h; pe=np.where(st,pst,PA[np.arange(len(PA)),k]); y=1e4*sd*((pe-sd*2*tick)/pin-1)-4.9; return np.where(tg<np.minimum(h,ts-t0),.5*dep-2.8,y) if tgt else y
o=np.lexsort((t0,X.rung.values,sd,X.coin.values,X.phase.values)); gk=pd.factorize(pd.MultiIndex.from_arrays([X.phase,X.coin,X.sd,X.rung]))[0]
def keep(h):
    k=np.zeros(len(X),bool); end=-1; pg=-1
    for i in o:
        if gk[i]!=pg: pg=gk[i]; end=-1
        if t0[i]>end: k[i]=True; end=t0[i]+h[i]
    return k
ci=lambda z:(lambda g:(lambda b:f"{g.sum():.0f} [{np.percentile(b,5):.0f}..{np.percentile(b,95):.0f}]")(g[rg.integers(0,len(g),(3000,len(g)))].sum(1)))(pd.Series(z).groupby(day).sum().values/4)
mo=lambda z:(pd.Series(z).groupby(J).sum()/4).round().astype(int).tolist()
cg=pd.factorize(X.coin)[0]; o0=np.argsort(cg,kind="stable"); evn=pd.factorize(pd.MultiIndex.from_arrays(K))[0]
def shuf(h): v=np.empty(len(h)); v[o0]=h[np.lexsort((rg.random(len(h)),cg))]; return v
F=((X.pre_s<=300)&(X.m5_lvl>=186.7)).values; cut=pd.Timestamp("2026-11-15 20:00").value//10**6
for n,tgt in(("hump0",0),("hump30",0),("hump30",1),("cvd30",0),("cvd30",1),("cvd50",0),("absorb",0),("intens",0),("intens",1),("energy10",0)):
    h=np.minimum((R["s_"+n].values-t0).astype(float),300000.); y=val(h,tgt)*U; eh=np.minimum(h,ts-t0); eh=np.minimum(eh,tg) if tgt else eh; k=keep(eh); v=np.where(k,y,0); c=np.mean([val(shuf(h),tgt)*U for _ in range(8)],0); d=v-bk; dc=pd.Series(d).groupby(X.coin.values).sum()/4; dd=pd.Series(d).groupby(day).sum()/4; P=pd.Series(v).groupby(K).sum()
    ev=np.concatenate([[0]]); pk=0
    for ph in(0,250,500,750):
        m=k&(X.phase.values==ph); tt=np.concatenate([t0[m],t0[m]+eh[m]]); uu=np.concatenate([X.usd.values[m],-X.usd.values[m]]); q=np.lexsort((uu,tt)); pk=max(pk,np.cumsum(uu[q]).max())
    print(f"{n+('+half' if tgt else ''):11s} busy-rung net {v.sum()/4:.0f} loss {P[P<0].sum()/4:.0f} w50 {np.sort(P.values)[:200].sum()/4:.0f} WR {(P[P!=0]>0).mean():.2f} mo {mo(v)} | -book {ci(d)} mo {mo(d)} test {d[t0>=cut].sum()/4:.0f} w/o3coins {dc.sum()-dc.nlargest(3).sum():.0f} w/o3days {dd.sum()-dd.nlargest(3).sum():.0f} | -own holds inside coin {ci(y-c)} mo {mo(y-c)} | +250ms {np.sum(np.where(k,val(h,tgt,250)*U,0))/4:.0f} +500ms {np.sum(np.where(k,val(h,tgt,500)*U,0))/4:.0f} | filt {v[F].sum()/4:.0f} | peak {pk:.0f} worst {P.min():.0f} hold q90 {np.quantile(eh,.9)/1e3:.0f}s phases {(pd.Series(v).groupby(X.phase.values).sum()).round().astype(int).tolist()}")
