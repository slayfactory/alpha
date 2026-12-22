# critic look, analysis only: signal exits against a hold-shuffled control of the same exit; one setting each; seen days
import sys,numpy as np,pandas as pd,time,datetime as dt
from multiprocessing import Pool
from scipy.signal import lfilter
sys.path.insert(0,"/data/tk1125/code-master-check/tk1125"); import wick_trades_export as W
DAY=86400000; TS="/data/p42-tk599/tick-store"; B=250; NB=1200; WU=1200
def rd(c,d):
    r=W.read_day_full(f"{TS}/{c}/{c}-{dt.date(1970,1,1)+dt.timedelta(days=int(d))}.tk",int(d))
    return None if r is None else (r[0],r[1]/1e8,r[2]/10.0**r[4],r[3])
def ema(x,n): a=2/(n+1); return lfilter([a],[1,-(1-a)],x-x[0])+x[0]
OFF={0:125,250:187,500:0,750:62}
def one(a):
    (c,d),g=a; d=int(d); parts=[x for x in (rd(c,d-1) if g.t_in_ms.min()-d*DAY<900000 else None,rd(c,d),rd(c,d+1) if g.t_in_ms.max()+400000>(d+1)*DAY else None) if x is not None]
    if not parts: return []
    t,p,q,bm=[np.concatenate(x) for x in zip(*parts)]; u=p*q; cu=np.concatenate([[0],np.cumsum(u)]); cs=np.concatenate([[0],np.cumsum(u*bm)]); ui=np.unique(np.round(p*1e8).astype(np.int64)); tick=np.diff(ui).min()/1e8 if len(ui)>1 else 0
    out=[]; I=np.arange(NB)
    for x in g.itertuples():
        t0=x.t_in_ms; sd=x.sd; o=OFF[x.phase]; k0=(t0-o)//B+1; tb=np.arange(k0-WU,k0+NB)*B+o
        j=np.searchsorted(t,tb,"left"); pc=p[np.maximum(j-1,0)]; m=ema(pc,6)-ema(pc,52); h=sd*(m-ema(m,21)); hh=h[WU-1:]; P=pc[WU:]; T=tb[WU:]; jj=j[WU:]
        def flow(ms):
            n=np.searchsorted(t,T-ms,"left"); v=cu[jj]-cu[n]; s=cs[jj]-cs[n]; return v,np.where(v>0,(v-s if sd>0 else s)/np.maximum(v,1e-9),.5)
        v1,f1=flow(1000); v2,f2=flow(2000)
        i10=np.searchsorted(t,t0+10000,"right"); ie=np.searchsorted(t,t0+NB*B,"right"); a0=np.searchsorted(t,t0-120000,"left"); w=p[a0:i10]; L=(w.min() if sd>0 else w.max())*(1-sd*.001); hs=np.flatnonzero(sd*(p[i10:ie]-L)<=0); ts=t[i10+hs[0]] if len(hs) else 10**15
        ext=np.minimum.accumulate(np.minimum(sd*P,sd*x.p_in)); bo=1e4*(sd*P-ext)/x.p_in; mx=np.maximum.accumulate(bo); dep=1e4*sd*(x.centre/x.p_in-1)
        z=hh[1:]; zp=hh[:-1]; arm=np.flatnonzero((z>0)&(zp<=0)); a_=arm[0] if len(arm) else NB; aft=I>a_; brk=aft&(z<zp); hm=np.maximum.accumulate(np.where(I>=a_,z,-1e18)); pk=np.maximum.accumulate(v1); r={}
        F={"P":brk,"P_flow":brk&(f1<.5),"P_hump30":aft&(z<.7*hm),"T_zero":aft&(z<=0),"trail50":(mx>=.2*dep)&(bo<=.5*mx),"trail33":(mx>=.2*dep)&(bo<=.67*mx),"flow_turn":(np.maximum.accumulate(f2)>=.6)&(f2<.4)&(I>=8),"energy":(v1<.1*pk)&(I>=4),"P_energy":brk&(v1<.25*pk)}
        for n,ff in F.items():
            i=np.flatnonzero(ff); r["s_"+n]=T[i[0]] if len(i) else T[-1]
        r.update(i=x.Index,ts=ts,tick=tick,path=p[np.maximum(np.searchsorted(t,t0+100+np.arange(0,NB+8)*B,"right")-1,0)],pst=p[max(np.searchsorted(t,ts+100,"right")-1,0)] if ts<10**15 else np.nan); out.append(r)
    return out
if __name__=="__main__":
    T0=time.time(); X=pd.read_pickle("/data/tk1125/idea-scan-critic/lots.pkl").reset_index(drop=True); X["d"]=X.t_in_ms//DAY; X["usd"]=(1e4*X.net_usd/X.net_bps).replace([np.inf,-np.inf],np.nan).fillna(500).clip(0,500.01); R=[]
    with Pool(4) as pool:
        for a in pool.imap_unordered(one,[(k,g) for k,g in X.groupby(["coin","d"])],chunksize=4): R+=a
    R=pd.DataFrame(R).set_index("i").sort_index(); PA=np.stack(R.path.values); X=X.loc[R.index]; pin=X.p_in.values; sd=X.sd.values; t0=X.t_in_ms.values; day=((t0+4*3600000)//DAY); rg=np.random.default_rng(5); ts=R.ts.values; pst=R.pst.values; tick=R.tick.values
    R.drop(columns="path").to_pickle("/data/tk1125/idea-scan-critic/sig.pkl"); np.save("/data/tk1125/idea-scan-critic/path.npy",PA)
    def val(hold): k=np.clip(np.round(hold/B).astype(int),0,PA.shape[1]-1); st=(ts-t0)<hold; pe=np.where(st,pst,PA[np.arange(len(PA)),k]); return 1e4*sd*((pe-sd*2*tick)/pin-1)-4.9
    U=X.usd.values/1e4; bk=X.net_usd.values; print("book",round(bk.sum()/4),"stored hold med",np.median((X.t_out_ms-X.t_in_ms)/1e3).round(2),"P within 0.3 s of the stored exit:",(np.abs(R.s_P.values+100-X.t_out_ms.values)<=300).mean().round(3))
    ks=[X[c].values for c in("phase","job","coin","pos","sd")]; j=X.job.values; mo=lambda z:(pd.Series(z).groupby(j).sum()/4).round().astype(int).tolist()
    def ci(z): g=pd.Series(z).groupby(day).sum().values/4; b=g[rg.integers(0,len(g),(3000,len(g)))].sum(1); return f"{g.sum():6.0f} [{np.percentile(b,5):.0f}..{np.percentile(b,95):.0f}]"
    for n in [c for c in R if c.startswith("s_")]:
        h=(R[n].values-t0).astype(float); y=val(h)*U; ctl=np.mean([val(rg.permutation(h))*U for _ in range(8)],0); s=pd.Series(y).groupby(ks).sum()
        print(f"{n:11s} hold med {np.median(np.minimum(h,ts-t0))/1e3:5.1f} net {y.sum()/4:6.0f} loss {s[s<0].sum()/4:7.0f} w50 {np.sort(s.values)[:200].sum()/4:6.0f} mo {mo(y)} | - book {ci(y-bk)} | - own holds shuffled {ci(y-ctl)} mo {mo(y-ctl)} stop {((ts-t0)<h).mean():.2f}")
    print("s",round(time.time()-T0))
