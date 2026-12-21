# critic check, analysis only: per-lot features at the decision second and per-lot exits with stop, own fill, plus random-time controls
import sys,datetime as dt,numpy as np,pandas as pd,time
from multiprocessing import Pool
sys.path.insert(0,"/data/tk1125/code-master-check/tk1125"); import wick_trades_export as W
DAY=86400000; TS="/data/p42-tk599/tick-store"; HS=(5,10,20,60,300)
def rd(c,d):
    r=W.read_day_full(f"{TS}/{c}/{c}-{dt.date(1970,1,1)+dt.timedelta(days=int(d))}.tk",int(d))
    return None if r is None else (r[0],r[1]/1e8,r[2]/10.0**r[4])
def one(a):
    (c,d),g=a; d=int(d); lo=g.t_in_ms.min(); hi=g.t_in_ms.max()
    parts=[x for x in (rd(c,d-1) if lo-d*DAY<6000000 else None,rd(c,d),rd(c,d+1) if hi+2500000>(d+1)*DAY else None) if x is not None]
    if not parts: return [],[]
    t,p,q=[np.concatenate(x) for x in zip(*parts)]; u=p*q
    ui=np.unique(np.round(p*1e8).astype(np.int64)); tick=np.diff(ui).min()/1e8 if len(ui)>1 else 0
    px=lambda m:p[max(np.searchsorted(t,m,"right")-1,0)]
    def ex(t0,pin,sd,dep,H,k,stop,touch=False,extb=None):
        # returns gross bps after exit slippage, fee, exit time, how
        i0=np.searchsorted(t,t0,"right"); i1=np.searchsorted(t,t0+H*1000,"right"); z=p[i0:i1]; tz=t[i0:i1]; v=1e4*sd*(z/pin-1); tc=t0+H*1000; how=0
        ig=10**9
        if k:
            h=np.flatnonzero(v>=k*dep-1e-9 if touch else v>k*dep+1e-9); ig=h[0] if len(h) else 10**9
        is_=10**9
        if stop and H>10:
            j=np.searchsorted(tz,t0+10000,"right"); e=extb
            if j: e=min(e,z[:j].min()) if sd>0 else max(e,z[:j].max())
            L=e*(1-sd*.001); h=np.flatnonzero(sd*(z[j:]-L)<=0); is_=h[0]+j if len(h) else 10**9
        if ig<10**9 and ig<=is_: return k*dep-2.8,tz[ig],1
        if is_<10**9: tx=tz[is_]+100; how=2
        else: tx=tc+100
        pe=px(tx)-sd*2*tick; return 1e4*sd*(pe/pin-1)-4.9,tx,how
    L=[]; C=[]; rng=np.random.default_rng(abs(hash((c,d)))%2**32)
    for x in g.itertuples():
        t0=x.t_in_ms; sd=x.sd; w=-sd*1e4; s0=((t0-1-x.phase)//1000)*1000+x.phase; b=t0-1
        a0=np.searchsorted(t,s0-120000,"left"); a1=np.searchsorted(t,t0,"right"); ext=p[a0:a1].min() if sd>0 else p[a0:a1].max()
        r=dict(i=x.Index,tick=1e4*tick/x.p_in,s0=s0,pre=w*(px(t0-10000)/px(t0-3600000)-1),pre_s=w*(px(s0-10000)/px(s0-3600000)-1),pre_s0=w*(px(s0)/px(s0-3600000)-1),
          m5_fill=w*(x.p_in/px(b-5000)-1),m5_lvl=w*(x.p_in/px(s0-5000)-1),m5_last=w*(px(s0)/px(s0-5000)-1),m5_prev=w*(px(b)/px(b-5000)-1),dist=w*(x.p_in/px(s0)-1),m1_fill=w*(x.p_in/px(b-1000)-1))
        dep=1e4*sd*(x.centre/x.p_in-1)
        for H in HS:
            for k in (0,.5):
                for st in ((0,1) if H>10 else (0,)):
                    y,tx,how=ex(t0,x.p_in,sd,dep,H,k,st,extb=ext); n=f"{H}_{k}_{st}"; r["y"+n]=y; r["t"+n]=tx; r["h"+n]=how
        y,tx,how=ex(t0,x.p_in,sd,dep,300,.5,0,True); r["ytouch"]=y
        L.append(r)
        if x.lot==1:
            for off in rng.uniform(60000,1800000,6)*np.array([1,-1,1,-1,1,-1]):
                tr=int(t0+off); pr=px(tr); q_=dict(i=x.Index,off=off)
                for H,k in((5,0),(10,0),(300,0),(300,.5)): q_[f"c{H}_{k}"]=ex(tr,pr,sd,dep,H,k,0)[0]
                C.append(q_)
    return L,C
if __name__=="__main__":
    T=time.time(); F=pd.concat([(lambda f:f[f.cell==4034])(pd.read_csv(f"/data/tk1125/two-set/{x}/fills.tsv",sep="\t")) for x in("p0","p250","p500","p750")]).reset_index(drop=True); F["d"]=F.t_in_ms//DAY; L=[];C=[]
    with Pool(4) as pool:
        for a,b in pool.imap_unordered(one,[(k,g) for k,g in F.groupby(["coin","d"])],chunksize=4): L+=a; C+=b
    X=F.join(pd.DataFrame(L).set_index("i")); X.to_pickle("/data/tk1125/idea-scan-critic/lots.pkl"); pd.DataFrame(C).to_pickle("/data/tk1125/idea-scan-critic/ctrl.pkl"); print(X.shape,len(C),"s",round(time.time()-T))
