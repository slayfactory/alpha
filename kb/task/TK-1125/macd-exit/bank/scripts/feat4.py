# TK-1125 hypothesis bank, batch 4: the book's depth before the blow (Binance bookDepth, a snapshot every 30 s: $ resting within 0.2 / 1 / 2 / 3 / 5 % of the price), open interest (5 min) and premium (1 min). All taken at least 1 s before the first fill (premium: the last closed minute)
import numpy as np,pandas as pd,datetime as dt,os,zipfile
from multiprocessing import Pool
O="/data/tk1125/micro"; DAY=86400000; D=lambda k:str(dt.date(1970,1,1)+dt.timedelta(days=int(k)))
def rd(kind,c,d,**k):
    L=[]
    for x in (d-1,d):
        f=f"{O}/{kind}/{c}-{D(x)}.zip"
        if os.path.exists(f): z=zipfile.ZipFile(f); L.append(pd.read_csv(z.open(z.namelist()[0]),**k))
    return pd.concat(L,ignore_index=True) if L else None
def one(a):
    (c,d),g=a; d=int(d); b=rd("bookDepth",c,d); m=rd("metrics",c,d); r=rd("premium",c,d); O_=[]
    if b is not None:
        b["t"]=(pd.to_datetime(b.timestamp)-pd.Timestamp(0)).dt.total_seconds()*1000; b=b.pivot_table(index="t",columns="percentage",values="notional",aggfunc="last"); bt=b.index.values; bc=[float(x) for x in b.columns]; B=b.values
    if m is not None: m["t"]=(pd.to_datetime(m.create_time)-pd.Timestamp(0)).dt.total_seconds()*1000; m=m.sort_values("t")
    if r is not None: r=r.sort_values("open_time")
    for ix,t0,sd in zip(g.index,g.t0,g.sd):
        f={}; T=t0-1000
        if b is not None:
            k=np.searchsorted(bt,T)-1; s=-1 if sd>0 else 1          # the side the blow eats: bids for our long
            if k>=0 and T-bt[k]<=180000:
                col=lambda x:bc.index(x); f["d_age"]=(T-bt[k])/1000
                for l in (.2,1,2,3,5):
                    if s*l in bc: f[f"d{l}"]=B[k,col(s*l)]
                    if -s*l in bc: f[f"o{l}"]=B[k,col(-s*l)]
                f["imb1"]=f.get("d1",np.nan)/max(f.get("d1",0)+f.get("o1",0),1); f["imb5"]=f.get("d5",np.nan)/max(f.get("d5",0)+f.get("o5",0),1); f["shape"]=f.get("d5",np.nan)/max(f.get("d1",np.nan),1)
                k0=np.searchsorted(bt,T-86400000); h=B[k0:k+1,col(s*1)]; h5=B[k0:k+1,col(s*5)]; f["d1rel"]=f["d1"]/max(np.nanmedian(h),1); f["d5rel"]=f["d5"]/max(np.nanmedian(h5),1)
                for n,l in ((300000,"5m"),(3600000,"1h")): j=max(np.searchsorted(bt,bt[k]-n,"right")-1,0); f["dd5_"+l]=B[k,col(s*5)]/max(B[j,col(s*5)],1); f["dd1_"+l]=B[k,col(s*1)]/max(B[j,col(s*1)],1)
                k2=k+1+int(np.searchsorted(bt[k+1:],t0+1500)); 
                if k2<len(bt) and bt[k2]-t0<60000: f["a_dafter"]=B[k2,col(s*5)]/max(B[k,col(s*5)],1)
        if m is not None and len(m):
            i=np.searchsorted(m.t.values,T)-1
            if i>=0:
                oi=m.sum_open_interest.values; ov=m.sum_open_interest_value.values; f["oi"]=ov[i]; g1=lambda n:max(np.searchsorted(m.t.values,m.t.values[i]-n,"right")-1,0); f["oi1h"]=oi[i]/max(oi[g1(3600000)],1e-9)-1; f["oi24h"]=oi[i]/max(oi[g1(86400000)],1e-9)-1; f["ls"]=m.count_long_short_ratio.values[i]
                if "d5" in f: f["oi_d5"]=ov[i]/max(f["d5"],1)
        if r is not None and len(r):
            i=np.searchsorted(r.close_time.values,T)-1
            if i>=0: pc=r.close.values.astype(float); w=-sd; f["prem"]=w*1e4*pc[i]; f["prem5m"]=w*1e4*(pc[i]-pc[max(i-5,0)]); f["premrng"]=1e4*np.ptp(pc[max(i-60,0):i+1])
        O_.append((ix,f))
    return O_
if __name__=="__main__":
    F=pd.read_pickle("feat3.pkl")[["coin","sd","t0","vol24h"]]; F["d"]=F.t0//DAY; X={}
    with Pool(6) as P:
        for a in P.imap_unordered(one,[(k,g) for k,g in F.groupby(["coin","d"])]):
            for ix,f in a: X[ix]=f
    G=F[["coin","sd","t0"]].join(pd.DataFrame.from_dict(X,orient="index")); G["d5vol"]=G.d5/F.vol24h.clip(lower=1)*1e4; G["d1vol"]=G.d1/F.vol24h.clip(lower=1)*1e4; G.to_pickle("feat4.pkl"); print("done",len(G),G.notna().mean().round(2).to_dict())
