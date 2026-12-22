# TK-1125 top losses: features of every position of the MACD rule P book (stored fills, no engine run)
import sys, struct, datetime as dt, numpy as np, pandas as pd
from multiprocessing import Pool
sys.path.insert(0,"/data/tk1125/code-master-check/tk1125")
import zstandard, wick_trades_export as W
DAY=86400000; D="/data/tk1125/retune-site-macd-p/dump/"
f=pd.read_csv(D+"fills.tsv",sep="\t")
def m42(coin,days):
    b=open(f"/data/bars/m42/{coin}.m42","rb").read(); nd,_=struct.unpack_from("<II",b,4); out={}
    for k in range(nd):
        d,off,ln=struct.unpack_from("<iII",b,12+12*k)
        if d in days:
            raw=np.frombuffer(zstandard.ZstdDecompressor().decompress(b[off:off+ln],max_output_size=57600),dtype=np.uint8).reshape(5,8,1440)
            u=np.zeros(1440,dtype=np.uint64)
            for i in range(8): u|=raw[4,i].astype(np.uint64)<<np.uint64(8*i)
            v=(u>>np.uint64(1)).astype(np.int64)^-((u&np.uint64(1)).astype(np.int64)); out[d]=np.cumsum(v)/1e5
    return out
def one(a):
    (coin,day),g=a; day=int(day); P=[];L=[]
    q=m42(coin,{day,day-1}); qq=np.concatenate([q.get(day-1,np.full(1440,np.nan)),q.get(day,np.full(1440,np.nan))])
    parts=[]
    for d in (day,day+1):
        if d>day and g.t_out_ms.max()+15000<(day+1)*DAY: continue
        r=W.read_day_full(f"/data/p42-tk599/tick-store/{coin}/{coin}-{dt.date(1970,1,1)+dt.timedelta(days=d)}.tk",d)
        if r is not None: parts.append((r[0],r[1]/1e8,r[2]/10.0**r[4],r[3]))
    if not parts: return P,L
    t,p,qt,bm=[np.concatenate(x) for x in zip(*parts)]; usd=p*qt
    for (job,pos,sd),x in g.groupby(["job","pos","sd"]):
        x=x.sort_values("t_in_ms"); t0=int(x.t_in_ms.iloc[0]); tl=int(x.t_in_ms.iloc[-1]); te=int(x.t_out_ms.max()); m=(t0-(day-1)*DAY)//60000
        r=dict(job=job,coin=coin,pos=pos,sd=sd,t0=t0,tl=tl,te=te,n=len(x),net=x.net_usd.sum(),p0=x.p_in.iloc[0],plast=x.p_in.iloc[-1],pavg=x.p_in.mean(),pout=x.p_out.iloc[-1],centre=x.centre.iloc[0],
          net0=x.net_usd.iloc[0],bps_mean=x.net_bps.mean(),v24=qq[max(0,m-1440):m].sum(),v60=qq[m-60:m].sum(),v5=qq[m-5:m].sum(),v1=qq[m-1:m].sum())
        i0=np.searchsorted(t,t0,"left"); 
        def px(ms): return p[max(np.searchsorted(t,ms,"right")-1,0)]
        ipre=np.searchsorted(t,t0-10000,"left"); r["pre10_usd"]=usd[ipre:i0].sum(); r["pre10_move"]=1e4*sd*(p[max(i0-1,0)]/p[ipre]-1)
        r["pre1_move"]=1e4*sd*(p[max(i0-1,0)]/px(t0-1000)-1)
        for s in (100,250,500,1000,2000,3000,5000):
            j=np.searchsorted(t,t0+s,"right"); w=p[i0:max(j,i0+1)]; ext=w.min() if sd>0 else w.max(); last=w[-1]
            r[f"ext{s}"]=1e4*sd*(ext/r["p0"]-1); r[f"px{s}"]=last; r[f"pxd{s}"]=px(t0+s+100); r[f"bounce{s}"]=1e4*sd*(last/ext-1); r[f"usd{s}"]=usd[i0:j].sum()
            adv=bm[i0:j]==(1 if sd>0 else 0); r[f"adv{s}"]=usd[i0:j][adv].sum()/max(usd[i0:j].sum(),1)
        # reaction entries: first print that has come back k of the way from the running extreme to the centre, +100 ms, exit = stored
        j1=np.searchsorted(t,te,"right"); w=p[i0:j1]; tw=t[i0:j1]
        ext=np.minimum.accumulate(w) if sd>0 else np.maximum.accumulate(w)
        fr=(w-ext)/(r["centre"]-ext+1e-300)
        for k in (0.1,0.2,0.3,0.5):
            h=np.nonzero(fr>=k)[0]; r[f"rt{k}"]=np.nan; r[f"rp{k}"]=np.nan
            if len(h) and tw[h[0]]+100<te: r[f"rt{k}"]=tw[h[0]]+100-t0; r[f"rp{k}"]=px(tw[h[0]]+100)
        # exit side: volume that could take the position in the second after the exit, and its average price
        je=np.searchsorted(t,te,"left"); j2=np.searchsorted(t,te+1000,"right"); sel=bm[je:j2]==(1 if sd>0 else 0)
        u=usd[je:j2][sel]; r["exit_usd1"]=u.sum(); r["exit_vwap_bps"]=1e4*sd*((u.sum()/max(qt[je:j2][sel].sum(),1e-300))/r["pout"]-1) if u.sum()>0 else np.nan
        for s in (2000,5000,10000): r[f"after{s}"]=1e4*sd*(px(te+s)/r["pout"]-1)
        P.append(r)
        for y in x.itertuples():
            a0=np.searchsorted(t,y.t_in_ms,"left"); a1=np.searchsorted(t,y.t_in_ms+100,"right"); pp=p[a0:a1]
            thr=(pp<=y.level) if sd>0 else (pp>=y.level); sl=thr&(bm[a0:a1]==(1 if sd>0 else 0))
            L.append(dict(job=job,coin=coin,pos=pos,sd=sd,lot=y.lot,rung=y.rung,t_in=y.t_in_ms,net=y.net_usd,bps=y.net_bps,thru=usd[a0:a1][sl].sum(),ord=int((x.t_in_ms<y.t_in_ms).sum())))
    return P,L
if __name__=="__main__":
    f["k"]=f.groupby(["job","coin","pos","sd"]).t_in_ms.transform("min")//DAY
    G=[(k,g) for k,g in f.groupby(["coin","k"])]; print("coin-days",len(G),flush=True); P=[];L=[]
    with Pool(int(sys.argv[2])) as pool:
        for a,b in pool.imap_unordered(one,G,chunksize=4): P+=a;L+=b
    o=sys.argv[1]; pd.DataFrame(P).to_csv(o+"/pos.csv",index=False); pd.DataFrame(L).to_csv(o+"/lots.csv",index=False); print(len(P),len(L))
