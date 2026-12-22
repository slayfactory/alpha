# TK-1125 idea scan: features of every position (rule P book, cell 4034, 4 phases) known at the first fill, at +0.5/1/2 s, and the path after the exit
import sys,os,struct,datetime as dt,numpy as np,pandas as pd
from multiprocessing import Pool
sys.path.insert(0,"/data/tk1125/code-master-check/tk1125"); import zstandard, wick_trades_export as W
DAY=86400000; TS="/data/p42-tk599/tick-store"
def rd(c,d):
    r=W.read_day_full(f"{TS}/{c}/{c}-{dt.date(1970,1,1)+dt.timedelta(days=int(d))}.tk",int(d))
    return None if r is None else (r[0],r[1]/1e8,r[2]/10.0**r[4],r[3])
def btc(d):
    r=rd("BTCUSDT",d); g=np.full(86400,np.nan)
    if r is not None: i=np.searchsorted(r[0],d*DAY+1000*np.arange(1,86401),"right")-1; g=np.where(i>=0,r[1][np.maximum(i,0)],np.nan)
    return d,g
BT={}
def one(a):
    (c,d),g=a; d=int(d); parts=[x for x in (rd(c,d-1),rd(c,d),rd(c,d+1) if g.t_out_ms.max()+400000>(d+1)*DAY else None) if x is not None]; P=[]
    if not parts: return P
    t,p,q,bm=[np.concatenate(x) for x in zip(*parts)]; u=p*q; cu=np.concatenate([[0],np.cumsum(u)]); cs=np.concatenate([[0],np.cumsum(u*bm)])
    ix=lambda m:np.searchsorted(t,m,"right"); px=lambda m:p[max(ix(m)-1,0)]
    vol=lambda a,b:cu[np.searchsorted(t,b,"left")]-cu[np.searchsorted(t,a,"left")]; sel=lambda a,b:cs[np.searchsorted(t,b,"left")]-cs[np.searchsorted(t,a,"left")]
    for (ph,job,pos,sd),x in g.groupby(["phase","job","pos","sd"]):
        x=x.sort_values("t_in_ms"); t0=int(x.t_in_ms.iloc[0]); te=int(x.t_out_ms.max()); p0=x.p_in.iloc[0]; pa=x.p_in.mean(); po=x.p_out.iloc[-1]; ce=x.centre.iloc[0]
        r=dict(phase=ph,job=job,coin=c,pos=pos,sd=sd,t0=t0,te=te,n=len(x),net=x.net_usd.sum(),net1=x.net_usd.iloc[0],bps=x.net_bps.mean(),span=(x.t_in_ms.iloc[-1]-t0)/1e3,mfe=x.mfe_bps.mean(),mae=x.mae_bps.mean(),depth=1e4*sd*(ce/p0-1),p0=p0,pa=pa,po=po)
        b=t0-1; w=-sd*1e4      # + = the market went in the direction of the wick (against our side)
        for s in (1,2,5,10,30,60,300,600,1800,3600,14400): r[f"m{s}"]=w*(p0/px(b-s*1000)-1)
        g10=np.array([px(b-k*10000) for k in range(1,181)]); r["sig10"]=1e4*np.abs(np.diff(np.log(g10))).mean(); hh=np.array([px(b-k*60000) for k in range(1,61)]); r["rng60"]=1e4*(hh.max()/hh.min()-1)
        r["day"]=w*(p0/px(b-DAY+60000)-1); r["v24"]=vol(b-DAY,b); r["v60"]=vol(b-3600000,b); r["v1m"]=vol(b-60000,b); r["v1s"]=vol(b-1000,b); r["v5s"]=vol(b-5000,b)
        n5=vol(b-5000,b); s5=sel(b-5000,b); r["agg5"]=(s5 if sd>0 else n5-s5)/max(n5,1)
        i0=np.searchsorted(t,b-1000,"left"); i1=np.searchsorted(t,t0,"left"); r["ntr1"]=i1-i0; r["maxtr1"]=u[i0:i1].max() if i1>i0 else 0; 
        if i1-i0>1: r["gap1"]=1e4*np.abs(np.diff(p[i0:i1])/p[i0:i1-1]).max()
        for k in (0,):
            sec=(b-d*DAY)//1000-1; B=BT.get(d)
            if B is not None and sec>60: r["btc5"]=w*(B[sec]/B[sec-5]-1); r["btc60"]=w*(B[sec]/B[sec-60]-1)
        r["hour"]=int(((t0+4*3600000)%DAY)//3600000); r["secmin"]=(t0%60000)/1000; r["min5"]=(t0%300000)/1000
        a0=ix(t0)
        for s in (250,500,1000,2000):
            j=max(ix(t0+s),a0+1); z=p[a0-1:j]; e=z.min() if sd>0 else z.max(); r[f"pl{s}"]=1e4*sd*(z[-1]/p0-1); r[f"bo{s}"]=1e4*sd*(z[-1]/e-1); r[f"ex{s}"]=1e4*sd*(e/p0-1); v=vol(t0,t0+s); se=sel(t0,t0+s); r[f"va{s}"]=v; r[f"ag{s}"]=(se if sd>0 else v-se)/max(v,1); r[f"px{s}"]=px(t0+s+100)
        for s in (5,10,30,60,120,300): r[f"af{s}"]=1e4*sd*(px(te+s*1000)/po-1)
        for s in (5,10,20,30,60,120,300): r[f"ho{s}"]=1e4*sd*(px(t0+s*1000)/pa-1)
        P.append(r)
    return P
if __name__=="__main__":
    F=pd.concat([(lambda f:f[f.cell==4034])(pd.read_csv(f"/data/tk1125/two-set/{x}/fills.tsv",sep="\t")) for x in("p0","p250","p500","p750")]); print(F.groupby("phase").net_usd.agg(["size","sum"]))
    F["d"]=F.groupby(["phase","job","coin","pos","sd"]).t_in_ms.transform("min")//DAY
    with Pool(4) as pool: BT.update(dict(pool.imap_unordered(btc,sorted(int(x) for x in F.d.unique()))))
    print("btc",sum(np.isfinite(v).any() for v in BT.values()),flush=True)
    G=[(k,g) for k,g in F.groupby(["coin","d"])]; P=[]
    with Pool(4) as pool:
        for a in pool.imap_unordered(one,G,chunksize=4): P+=a
    o=pd.DataFrame(P)
    o=o.sort_values(["phase","coin","t0"]); k=o.groupby(["phase","coin"]); o["since"]=(o.t0-k.te.shift())/1000; o["prevnet"]=k.bps.shift(); 
    o["n1h"]=[0]*len(o)
    for _,ii in k.groups.items():
        T=o.loc[ii,"t0"].values; o.loc[ii,"n1h"]=np.arange(len(T))-np.searchsorted(T,T-3600000)
    allT=o.groupby("phase").t0.apply(lambda s:np.sort(s.values)); o["mkt10"]=[np.searchsorted(allT[ph],x)-np.searchsorted(allT[ph],x-10000) for ph,x in zip(o.phase,o.t0)]
    o.to_pickle("/data/tk1125/top-loss/storm.pkl"); print(o.shape)
