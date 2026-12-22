# the half-way limit as a real order: price rounded to the tick away from us, filled only by a print strictly beyond it, $ beyond it in the next second against the whole position
import sys,numpy as np,pandas as pd,time
from multiprocessing import Pool
sys.path.insert(0,"/data/tk1125/idea-scan-critic"); from sig import rd,DAY
D="/data/tk1125/idea-scan-critic/"
def one(a):
    (c,d),g=a; d=int(d); parts=[x for x in (rd(c,d),rd(c,d+1) if g.t_in_ms.max()+400000>(d+1)*DAY else None) if x is not None]; out=[]
    if not parts: return out
    t,p,q,bm=[np.concatenate(x) for x in zip(*parts)]; ui=np.unique(np.round(p*1e8).astype(np.int64)); tk=np.diff(ui).min(); P=np.round(p*1e8).astype(np.int64); u=p*q
    for x in g.itertuples():
        sd=x.sd; L=(x.p_in+.5*(x.centre-x.p_in))*1e8; L=int(np.ceil(L/tk-1e-6)*tk) if sd>0 else int(np.floor(L/tk+1e-6)*tk); i0=np.searchsorted(t,x.t_in_ms+4,"right"); ie=np.searchsorted(t,x.t_in_ms+300000,"right"); z=sd*(P[i0:ie]-L)
        r=dict(i=x.Index,y=1e4*sd*(L/1e8/x.p_in-1)-2.8)
        for n,m in(("touch",z>=0),("thru",z>0)): h=np.flatnonzero(m); r["t_"+n]=t[i0+h[0]] if len(h) else 10**15
        if r["t_thru"]<10**15: k=np.searchsorted(t,r["t_thru"]+1000,"right"); k0=np.searchsorted(t,r["t_thru"],"left"); r["usd1s"]=u[k0:k][(sd*(P[k0:k]-L)>0)&(bm[k0:k]==(sd<0))].sum()
        out.append(r)
    return out
if __name__=="__main__":
    T0=time.time(); X=pd.read_pickle(D+"lots.pkl").reset_index(drop=True); X["d"]=X.t_in_ms//DAY; X["usd"]=(1e4*X.net_usd/X.net_bps).replace([np.inf,-np.inf],np.nan).fillna(500).clip(0,500.01); R=[]
    with Pool(4) as pool:
        for a in pool.imap_unordered(one,[(k,g) for k,g in X.groupby(["coin","d"])],chunksize=4): R+=a
    Q=pd.DataFrame(R).set_index("i").sort_index(); Q.to_pickle(D+"tgt.pkl"); B=250; PA=np.load(D+"path.npy",mmap_mode="r"); S=pd.read_pickle(D+"sig.pkl"); Z=pd.read_pickle(D+"sig2A.pkl").join(pd.read_pickle(D+"sig2B.pkl").drop(columns=["tg","dep"])); Z["s_T"]=S.s_T_zero
    pin,sd,t0=X.p_in.values,X.sd.values,X.t_in_ms.values; day=(t0+4*3600000)//86400000; ts,pst,tick=S.ts.values,S.pst.values,S.tick.values; U=X.usd.values/1e4; bk=X.net_usd.values; J=X.job.values; rg=np.random.default_rng(3); pu=X.groupby(["phase","job","coin","pos","sd"]).usd.transform("sum").values; cg=pd.factorize(X.coin)[0]; o0=np.argsort(cg,kind="stable")
    def val(h,mode):
        k=np.clip(np.round(h/B).astype(int),0,PA.shape[1]-1); st=(ts-t0)<h; pe=np.where(st,pst,PA[np.arange(len(PA)),k]); y=1e4*sd*((pe-sd*2*tick)/pin-1)-4.9
        if mode=="none": return y
        tg=Q["t_touch" if mode=="touch" else "t_thru"].values-t0; ok=tg<np.minimum(h,ts-t0)
        if mode=="vol": ok&=(Q.usd1s.fillna(0).values>=pu)
        return np.where(ok,Q.y.values,y)
    ci=lambda z:(lambda g:(lambda b:f"{g.sum():.0f} [{np.percentile(b,5):.0f}..{np.percentile(b,95):.0f}]")(g[rg.integers(0,len(g),(3000,len(g)))].sum(1)))(pd.Series(z).groupby(day).sum().values/4); mo=lambda z:(pd.Series(z).groupby(J).sum()/4).round().astype(int).tolist()
    def shuf(h): v=np.empty(len(h)); v[o0]=h[np.lexsort((rg.random(len(h)),cg))]; return v
    for n in("s_hump0","s_hump30","s_cvd30","s_cvd50","s_intens","s_absorb","s_T"):
        h=np.minimum((Z[n].values-t0).astype(float),300000.); a={m:val(h,m)*U for m in("none","touch","thru","vol")}; c=np.mean([val(shuf(h),"vol")*U for _ in range(6)],0); v=a["vol"]; L=pd.Series(v).groupby([X[c_].values for c_ in("phase","job","coin","pos","sd")]).sum(); P0=val(np.minimum((Z.s_hump0.values-t0).astype(float),300000.),"vol")*U
        print(f"{n[2:]:8s}",{m:round(x.sum()/4) for m,x in a.items()},f"| vol: loss {L[L<0].sum()/4:.0f} w50 {np.sort(L.values)[:200].sum()/4:.0f} mo {mo(v)} -book {ci(v-bk)} {mo(v-bk)} | -(MACD break + same limit) {ci(v-P0)} {mo(v-P0)} | -own holds in coin {ci(v-c)} {mo(v-c)}")
    print("s",round(time.time()-T0))
