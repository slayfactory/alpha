# TK-1125 hypothesis bank, batch 2: what is known one second before the first fill (all causal), plus the anatomy of the blow itself (a_*: known only after it). Events = first fills of cells 4034 and 4005, both sides signed so that + = toward our loss
import sys; sys.path.insert(0,"/data/tk1125/top-loss")
import storm as S,numpy as np,pandas as pd,glob,os,datetime as dt
from multiprocessing import Pool
DAY=86400000; TS=S.TS
def liq():
    L=[]
    for f in glob.glob("/data/liq-vendor/all/2026-1*.parquet"):
        if f.split("/")[-1][:7] in ("2026-10","2026-11","2026-12") or f.split("/")[-1][:10]=="2026-09-30": L.append(pd.read_parquet(f,columns=["sym","side","trade_time","notional"]))
    return pd.concat(L).sort_values("trade_time")
def one(a):
    (c,d),g,lq=a; d=int(d); parts=[x for x in (S.rd(c,k) for k in (d-1,d,d+1 if g.t0.max()+10000>(d+1)*DAY else -1) if k>0) if x is not None]
    if not parts: return []
    t,p,q,b=[np.concatenate([x[i] for x in parts]) for i in range(4)]; b=b>0; u=p*q; s=t//1000; f=np.flatnonzero(np.r_[True,s[1:]!=s[:-1]]); e=np.r_[f[1:],len(s)]-1; sec=s[f]; hi=np.maximum.reduceat(p,f); lo=np.minimum.reduceat(p,f); vol=np.add.reduceat(u,f); sel=np.add.reduceat(u*b,f); cnt=e-f+1; cl=p[e]; op=np.r_[p[0],cl[:-1]]
    rg=1e4*(hi/lo-1); cv,cs,cn=[np.r_[0,np.cumsum(x)] for x in (vol,sel,cnt)]; isl=np.flatnonzero(b); iby=np.flatnonzero(~b); tk=np.diff(np.unique(p[:200000])); tk=tk[tk>1e-12].min(); age=len(glob.glob(f"{TS}/{c}/{c}-2026-*.tk"))
    bl=np.flatnonzero(rg>=200)        # earlier blows: seconds of 2 % and more; bounce = share of the second's range given back 5 s later
    up=hi[bl]-op[bl]>op[bl]-lo[bl]; k5=np.minimum(np.searchsorted(sec,sec[bl]+5,"right")-1,len(cl)-1); bn=np.where(up,(hi[bl]-cl[k5])/(hi[bl]-lo[bl]),(cl[k5]-lo[bl])/(hi[bl]-lo[bl])); O=[]
    for ix,t0,sd in zip(g.index,g.t0,g.sd):
        T=t0//1000-1; k=np.searchsorted(sec,T); w=-sd; r={}; at=lambda x:np.searchsorted(sec,T-x)          # w: the direction of the blow
        c0=cl[k-1] if k else np.nan
        for n,l in ((10,"10s"),(60,"1m"),(300,"5m"),(3600,"1h"),(86400,"24h")):
            a_=at(n); v=cv[k]-cv[a_]; r["vol"+l]=v; r["move"+l]=w*1e4*(c0/cl[max(a_-1,0)]-1) if k else np.nan; r["flow"+l]=(w*(1-2*(cs[k]-cs[a_])/v) if v>0 else 0); r["n"+l]=cn[k]-cn[a_]
            if n>=300: m=bl[(bl>=a_)&(bl<k)]; r["blows"+l]=len(m)
        r["burst"]=r["vol1m"]*1440/max(r["vol24h"],1); r["burst5"]=r["vol5m"]*288/max(r["vol24h"],1); r["avgtrade"]=r["vol1h"]/max(r["n1h"],1)
        m=np.flatnonzero((bl<k)&(sec[bl]<T-6)); r["since"]=T-sec[bl[m[-1]]] if len(m) else 1e6; j=m[-5:]; r["bounce5"]=bn[j].mean() if len(j) else np.nan; js=m[(up[m]==(w>0))][-5:]; r["bounce5same"]=bn[js].mean() if len(js) else np.nan
        a_=at(86400); r["from_ext"]=(1e4*w*(c0/ (hi[a_:k].max() if w>0 else lo[a_:k].min())-1) if k>a_ else np.nan)      # 0 = at the day's extreme on the side of the blow
        r["rngday"]=1e4*(hi[a_:k].max()/lo[a_:k].min()-1) if k>a_ else np.nan
        r["tickbps"]=1e4*tk/c0; i=np.searchsorted(t,t0-1000); q1=isl[max(np.searchsorted(isl,i)-20,0):np.searchsorted(isl,i)]; q2=iby[max(np.searchsorted(iby,i)-20,0):np.searchsorted(iby,i)]; r["spread"]=1e4*(np.median(p[q2])/np.median(p[q1])-1) if len(q1) and len(q2) else np.nan
        r["secmin"]=(t0//1000)%60; r["min15"]=(t0//60000)%15; r["hour"]=((t0//3600000)+4)%24; r["age"]=age; r["price"]=c0
        if lq is not None:
            lt,ls,ln=lq; mm=(ls==("SELL" if w<0 else "BUY"))
            for n,l in ((60,"1m"),(3600,"1h")): z=(lt>=t0-1000*n)&(lt<t0-1000)&mm; r["liq"+l]=ln[z].sum()
            z=(lt>=t0-1000)&(lt<=t0+300)&mm; r["a_liq"]=ln[z].sum()
        i0,i1=np.searchsorted(t,[t0-200,t0+300]); z=slice(i0,i1); own=b[z]==(w<0); U=u[z]; tt=t[z]
        if i1-i0>5:
            x=pd.Series(U*own).groupby(tt).sum(); r["a_usd"]=U.sum(); r["a_top1ms"]=x.max()/max(x.sum(),1); r["a_ms"]=int((x>0).sum()); r["a_share"]=(U*own).sum()/U.sum(); r["a_maxprint"]=U.max()
        O.append((ix,r))
    return O
if __name__=="__main__":
    L=[]
    for p in (0,250,500,750):
        d=pd.read_csv(f"/data/tk1125/two-set/p{p}/fills.tsv",sep="\t"); d=d[d.cell.isin([4034,4005])&~d.coin.str.startswith("LYN")]; d["phase"]=p; L.append(d)
    d=pd.concat(L); k=["cell","phase","job","coin","pos"]; g=d.groupby(k); d["t0"]=g.t_in_ms.transform("min"); d["n1"]=((d.t_in_ms-d.t0)<=1000).groupby([d[c] for c in k]).transform("sum"); P=d.groupby(k).agg(sd=("sd","first"),t0=("t0","first"),n=("net_usd","size"),n1=("n1","first"),net=("net_usd","sum")).reset_index(); U=P.drop_duplicates(["coin","sd","t0"])[["coin","sd","t0"]].copy(); U["d"]=U.t0//DAY; lq=liq(); print("liquidations",len(lq),pd.to_datetime(lq.trade_time.max(),unit="ms"),flush=True); LQ={c:(x.trade_time.values,x.side.values,x.notional.values) for c,x in lq.groupby("sym")}; X={}
    with Pool(6) as pool:
        for a in pool.imap_unordered(one,[(x,y,LQ.get(x[0])) for x,y in U.groupby(["coin","d"])],chunksize=4):
            for ix,r in a: X[ix]=r
    U.drop(columns="d").join(pd.DataFrame.from_dict(X,orient="index")).to_pickle("feat3.pkl"); P.to_pickle("feat3-pos.pkl"); print("done",len(U),len(X))
