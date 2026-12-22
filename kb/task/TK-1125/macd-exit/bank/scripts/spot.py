# TK-1125 batch 9: does the coin's SPOT market confirm the blow? Binance spot aggTrades (days up to 2026-12-05). For every event with a spot pair: spot's own move over the same second, $ traded on spot in the last minute, futures premium over spot 1 s before and at the blow
import sys; sys.path.insert(0,"/data/tk1125/top-loss")
import storm as S,numpy as np,pandas as pd,zipfile,os,glob,datetime as dt
from multiprocessing import Pool
R="/data/spot/aggtrades"; DAY=86400000; DD=lambda k:str(dt.date(1970,1,1)+dt.timedelta(days=int(k)))
O_="/data/tk1125/micro/spot"; os.makedirs(O_,exist_ok=True)
def sp(c,d):
    import urllib.request,urllib.error,io
    for s in ([c] if not c.startswith("1000") else [c[4:],c]):
        if not os.path.isdir(f"{R}/{s}"): continue
        f=f"{O_}/{s}-{DD(d)}.zip"
        if not os.path.exists(f):
            try: b=urllib.request.urlopen(f"https://data.binance.vision/data/spot/daily/aggTrades/{s}/{s}-aggTrades-{DD(d)}.zip",timeout=60).read()
            except urllib.error.HTTPError: b=b""
            open(f,"wb").write(b)
        if not zipfile.is_zipfile(f): continue
        z=zipfile.ZipFile(f); x=pd.read_csv(z.open(z.namelist()[0]),header=None,low_memory=False)
        if str(x.iloc[0,0]).startswith("agg"): x=x.iloc[1:]
        t=x[5].astype("int64").values; t=t//1000 if t[0]>10**14 else t; return t,x[1].astype(float).values,x[2].astype(float).values
    return None
def one(a):
    (c,d),g=a; s=sp(c,d); O=[]
    if s is None: return O
    f=S.rd(c,d)
    if f is None: return O
    t,p,q=s; ft,fp=f[0],f[1]; cu=np.concatenate([[0],np.cumsum(p*q)]); k=np.median(fp[np.minimum(np.searchsorted(ft,t[::max(len(t)//2000,1)]),len(fp)-1)]/p[::max(len(t)//2000,1)]); sc=10**round(np.log10(k)); p=p*sc
    at=lambda m,tt,pp:pp[max(np.searchsorted(tt,m,"right")-1,0)]
    for ix,t0,sd in zip(g.index,g.t0,g.sd):
        w=-sd; i=np.searchsorted(t,t0-1000,"right")
        if i<5: continue
        s0=at(t0-1000,t,p); f0=at(t0-1000,ft,fp); fx=at(t0,ft,fp); r=dict(sage=t0-1000-t[i-1],sv1m=cu[i]-cu[np.searchsorted(t,t0-61000)],prem0=1e4*w*(f0/s0-1))
        for la in (0,50,300,1000): r[f"smv{la}"]=1e4*w*(at(t0+la,t,p)/s0-1); r[f"prem{la}"]=1e4*w*(at(t0+la,ft,fp)/at(t0+la,t,p)-1)
        r["sshare"]=r["smv0"]/max(1e4*w*(fx/f0-1),1); r["nsp1s"]=np.searchsorted(t,t0,"right")-i; O.append((ix,r))
    return O
if __name__=="__main__":
    A=pd.read_pickle("brk.pkl")[["src","cell","phase","job","coin","pos","sd","t0","n1","net"]]; U=A[["coin","sd","t0"]].drop_duplicates().reset_index(drop=True); U["d"]=U.t0//DAY; X={}
    with Pool(3) as P:
        for o in P.imap_unordered(one,[(k,g) for k,g in U.groupby(["coin","d"])],chunksize=2):
            for ix,r in o: X[ix]=r
    U=U.join(pd.DataFrame.from_dict(X,orient="index")); M=A.merge(U.drop(columns="d"),on=["coin","sd","t0"],how="left"); M.to_pickle("spot.pkl"); print("events with a spot pair",U.sage.notna().mean())
    M["b"]=(M.t0+4*3600000)//DAY//3; rng=np.random.default_rng(1); J=sorted(M.job.unique())
    for src,cell,dv in (("book",4034,4),("book",4350,4),("react",3,1),("react",4,1)):
        x=M[(M.src==src)&(M.cell==cell)]; print(f"\n#### {src} {cell}")
        def row(nm,y):
            if len(y)<25*dv: return
            f=y.groupby("b").net.sum().values/dv; q=np.quantile(f[rng.integers(0,len(f),(2000,len(f)))].sum(1),(.025,.975)); print(f"  {nm:44s} {len(y)/dv:5.0f} {y.net.mean():+6.2f} $ wr {(y.net>0).mean():.0%} | {y.net.sum()/dv:+6.0f} [{q[0]:+.0f}..{q[1]:+.0f}] | "+" ".join(f"{y.net[y.job==j].sum()/dv:+.0f}" for j in J)+f" | L {y.net[y.sd>0].sum()/dv:+.0f} S {y.net[y.sd<0].sum()/dv:+.0f}")
        row("no spot pair",x[x.sage.isna()]); y=x[x.sage.notna()]; row("spot pair",y)
        for c in ("sshare","smv50","smv300","prem0","prem50","sv1m","nsp1s"):
            qs=y[c].quantile([0,1/3,2/3,1]).values
            for k in range(3): row(f"  {c} {qs[k]:.3g}..{qs[k+1]:.3g}",y[(y[c]>=qs[k])&((y[c]<qs[k+1])|(k==2))])
