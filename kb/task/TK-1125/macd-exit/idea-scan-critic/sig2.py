# critic look 2, analysis only. argv1 = A (titration of the hump and the energy exits) | B (dollar-clock MACD, signed-flow MACD, absorption, intensity ratio)
import sys,numpy as np,pandas as pd,time
from multiprocessing import Pool
sys.path.insert(0,"/data/tk1125/idea-scan-critic"); from sig import rd,ema,OFF,DAY,B,NB,WU
MODE=sys.argv[1] if len(sys.argv)>1 else "A"
def one(a):
    (c,d),g=a; d=int(d); parts=[x for x in (rd(c,d-1) if g.t_in_ms.min()-d*DAY<900000 else None,rd(c,d),rd(c,d+1) if g.t_in_ms.max()+400000>(d+1)*DAY else None) if x is not None]
    if not parts: return []
    t,p,q,bm=[np.concatenate(x) for x in zip(*parts)]; u=p*q; cu=np.concatenate([[0],np.cumsum(u)]); cs=np.concatenate([[0],np.cumsum(u*bm)]); cn=np.arange(len(t)+1); out=[]; I=np.arange(NB)
    def hump(h,T,ks,nm,r):      # h[0] = the bar before the first bar after the fill
        z=h[1:]; zp=h[:-1]; n=len(z); J=np.arange(n); arm=np.flatnonzero((z>0)&(zp<=0)); a_=arm[0] if len(arm) else n; aft=J>a_; hm=np.maximum.accumulate(np.where(J>=a_,z,-1e18))
        for k in ks:
            f=aft&((z<zp) if k==0 else (z<(1-k)*hm)); i=np.flatnonzero(f); r[f"s_{nm}{int(k*100)}"]=T[i[0]] if len(i) else 10**15
    for x in g.itertuples():
        t0=x.t_in_ms; sd=x.sd; o=OFF[x.phase]; k0=(t0-o)//B+1; tb=np.arange(k0-WU,k0+NB)*B+o; j=np.searchsorted(t,tb,"left"); T=tb[WU:]; jj=j[WU:]; pc=p[np.maximum(j-1,0)]; r=dict(i=x.Index)
        dep=1e4*sd*(x.centre/x.p_in-1); i0=np.searchsorted(t,t0,"right"); ie=np.searchsorted(t,t0+NB*B,"right"); hh=np.flatnonzero(1e4*sd*(p[i0:ie]/x.p_in-1)>.5*dep+1e-9); r["tg"]=t[i0+hh[0]] if len(hh) else 10**15; r["dep"]=dep
        n1=np.searchsorted(t,T-1000,"left"); v1=cu[jj]-cu[n1]; pk=np.maximum.accumulate(v1)
        if MODE=="A":
            m=ema(pc,6)-ema(pc,52); h=sd*(m-ema(m,21))[WU-1:]; hump(h,T,(0,.1,.2,.3,.4,.5,.7),"hump",r)
            for k in(.05,.1,.2,.3): i=np.flatnonzero((v1<k*pk)&(I>=4)); r[f"s_energy{int(k*100)}"]=T[i[0]] if len(i) else 10**15
        else:
            V=max(cu[i0]-cu[np.searchsorted(t,t0-5000,"left")],1.)/20          # at the speed of the impulse one bar = 0.25 s
            e=cu[i0]+V*np.arange(-600,1201); k=np.searchsorted(cu,e,"left")-1; ok=(k>=0)&(k<len(t)); k=k[ok]; n=np.arange(-600,1201)[ok]; z0=int(np.argmax(n>=1)); P=p[k]; m=ema(P,6)-ema(P,52); h=sd*(m-ema(m,21))[z0-1:]; hump(h,t[k][z0:],(0,.3,.5),"dollar",r)
            sv=np.diff(cu[j],prepend=cu[j[0]])-2*np.diff(cs[j],prepend=cs[j[0]]); cvd=np.cumsum(sv); m=ema(cvd,6)-ema(cvd,52); h=sd*(m-ema(m,21))[WU-1:]; hump(h,T,(0,.3,.5),"cvd",r)
            s1=cs[jj]-cs[n1]; f1=np.where(v1>0,(v1-s1 if sd>0 else s1)/np.maximum(v1,1e-9),.5); PP=pc[WU:]; P4=pc[WU-4:-4]; bo=1e4*(sd*PP-np.minimum.accumulate(np.minimum(sd*PP,sd*x.p_in)))/x.p_in
            i=np.flatnonzero((f1>=.6)&(sd*(PP-P4)<=0)&(bo>=.1*dep)&(I>=4)); r["s_absorb"]=T[i[0]] if len(i) else 10**15
            ct=np.diff(cn[j],prepend=cn[j[0]]).astype(float); rr=(ema(ct,6)/np.maximum(ema(ct,52),1e-9))[WU:]; i=np.flatnonzero((np.maximum.accumulate(rr)>1.2)&(rr<.8)&(I>=4)); r["s_intens"]=T[i[0]] if len(i) else 10**15
        out.append(r)
    return out
if __name__=="__main__":
    T0=time.time(); D="/data/tk1125/idea-scan-critic/"; X=pd.read_pickle(D+"lots.pkl").reset_index(drop=True); X["d"]=X.t_in_ms//DAY; X["usd"]=(1e4*X.net_usd/X.net_bps).replace([np.inf,-np.inf],np.nan).fillna(500).clip(0,500.01); R=[]
    with Pool(3) as pool:
        for a in pool.imap_unordered(one,[(k,g) for k,g in X.groupby(["coin","d"])],chunksize=4): R+=a
    R=pd.DataFrame(R).set_index("i").sort_index(); R.to_pickle(D+f"sig2{MODE}.pkl"); S=pd.read_pickle(D+"sig.pkl").loc[R.index]; PA=np.load(D+"path.npy",mmap_mode="r"); assert len(PA)==len(R)==len(X)
    pin=X.p_in.values; sd=X.sd.values; t0=X.t_in_ms.values; day=(t0+4*3600000)//DAY; ts=S.ts.values; pst=S.pst.values; tick=S.tick.values; tg=R.tg.values-t0; dep=R.dep.values; rg=np.random.default_rng(5); U=X.usd.values/1e4; bk=X.net_usd.values; J=X.job.values; ks=[X[c].values for c in("phase","job","coin","pos","sd")]
    def val(h,tgt=False):
        k=np.clip(np.round(h/B).astype(int),0,PA.shape[1]-1); st=(ts-t0)<h; pe=np.where(st,pst,PA[np.arange(len(PA)),k]); y=1e4*sd*((pe-sd*2*tick)/pin-1)-4.9; return np.where(tg<np.minimum(h,ts-t0),.5*dep-2.8,y) if tgt else y
    F=((X.pre_s<=300)&(X.m5_lvl>=186.7)).values
    def ci(z): g=pd.Series(z).groupby(day).sum().values/4; b=g[rg.integers(0,len(g),(3000,len(g)))].sum(1); return f"{g.sum():6.0f} [{np.percentile(b,5):.0f}..{np.percentile(b,95):.0f}]"
    mo=lambda z:(pd.Series(z).groupby(J).sum()/4).round().astype(int).tolist()
    for n in [c for c in R if c.startswith("s_")]:
        h=np.minimum((R[n].values-t0).astype(float),300000.)
        for tgt in((False,True) if n in("s_hump30","s_energy10","s_dollar30","s_cvd30") else (False,)):
            y=val(h,tgt)*U; ctl=np.mean([val(rg.permutation(h),tgt)*U for _ in range(6)],0); s=pd.Series(y).groupby(ks).sum(); eh=np.minimum(h,ts-t0); eh=np.minimum(eh,tg) if tgt else eh
            print(f"{n[2:]+('+half' if tgt else ''):14s} hold {np.median(eh)/1e3:5.1f} net {y.sum()/4:6.0f} loss {s[s<0].sum()/4:7.0f} w50 {np.sort(s.values)[:200].sum()/4:6.0f} mo {mo(y)} | -book {ci(y-bk)} | -shuffled {ci(y-ctl)} mo {mo(y-ctl)} | filtered {y[F].sum()/4:.0f} (book {bk[F].sum()/4:.0f}) {mo(np.where(F,y,0))}")
    print("s",round(time.time()-T0))
