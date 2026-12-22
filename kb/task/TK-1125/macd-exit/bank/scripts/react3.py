# TK-1125 batch 10: the entry without a ladder on EVERY coin and day of the tick store (1 Oct .. 18 Dec 2026), not only on the days the ladder had fills. (A) surface around X 4 % / 0.5 % deeper; (B) exits: other MACD inputs and a hold control; (C) one 500 $ order at a time over all coins, with and without reinvesting; month and side; (D) places inside a breakout
import sys; sys.path.insert(0,"/data/tk1125/top-loss")
import storm as S,numpy as np,pandas as pd
from multiprocessing import Pool
from sim2 import hist,DAY,ST
XS=(.03,.04,.05); LA=(50,100,250); DP=(0,.005,.01); KE=1000
def one(a):
    c,d,job=a; d=int(d); O=[]
    try: x0=S.rd(c,d)
    except Exception: return O
    if x0 is None or len(x0[0])<200: return O
    t,p=x0[0],x0[1]; r=p/p[np.maximum(np.searchsorted(t,t-1000,"right")-1,0)]-1
    if np.abs(r).max()<.0295: return O
    parts=[x for x in (S.rd(c,d-1),x0,S.rd(c,d+1)) if x is not None]; v24=float((x0[1]*x0[2]).sum()); vp=float((parts[0][1]*parts[0][2]).sum()) if parts[0] is not x0 else np.nan
    t,p,q,b=[np.concatenate([x[i] for x in parts]) for i in range(4)]; m=(t>=d*DAY-300000)&(t<(d+1)*DAY+320000); t,p,b=t[m],p[m],b[m]>0
    if len(t)<1000: return O
    tk=np.diff(np.unique(p[:200000])); tk=tk[tk>1e-12].min(); isl,iby=np.flatnonzero(b),np.flatnonzero(~b); at=lambda m:p[max(np.searchsorted(t,m,"right")-1,0)]
    def side(m,buy): z=iby if buy else isl; k=np.searchsorted(z,np.searchsorted(t,m,"right"))-1; return p[z[max(k,0)]]
    ref=p[np.maximum(np.searchsorted(t,t-1000,"right")-1,0)]; r=p/ref-1; inn=(t>=d*DAY)&(t<(d+1)*DAY)
    for sd in (1,-1):
        ev={}
        for X in XS:
            last=-9e15
            for i in np.flatnonzero(inn&(sd*r<=-X)):
                if t[i]-last>60000: ev.setdefault(i,[]).append(X); last=t[i]
        for i,xs in ev.items():
            t0=int(t[i]); E=(t0//ST)*ST+ST*np.arange(-800,1200); j=np.searchsorted(t,E,"left"); pr=p[np.maximum(j-1,0)]; p0=ref[i]; a0=max(np.searchsorted(t,t0-1000,"right")-1,0); i1=np.searchsorted(t,E[-1]); T=t[a0:i1]; V=sd*p[a0:i1]; m3=pd.Series(pr).rolling(3,min_periods=1).median().values
            H={"12":sd*hist(pr,(12,104,42)),"12m":sd*hist(m3,(12,104,42)),"6m":sd*hist(m3,(6,52,21)),"8":sd*hist(pr,(8,70,28)),"20":sd*hist(pr,(20,170,70))}
            def fin(tf,px,te): pat=V[np.searchsorted(T,tf):max(np.searchsorted(T,te),np.searchsorted(T,tf)+1)]; return 500*(sd*((at(te+100)-sd*2*tk)/px-1)-4.9e-4),te,sd*1e4*(sd*pat.min()/px-1)
            def leave(tf,px,ext,h,how=0):
                te=E[-1]
                if h is not None:
                    j=np.searchsorted(E,tf,"right"); up=np.flatnonzero(h[j:]>0)
                    if len(up): w=np.flatnonzero(h[j+up[0]+1:]<h[j+up[0]:-1]); te=E[j+up[0]+1+w[0]] if len(w) else te
                else: te=min(tf+how,E[-1])
                k=np.searchsorted(T,tf+10000); st=np.flatnonzero(V[k:np.searchsorted(T,te)]<=ext-1e-3*p0); te=min(te,T[k+st[0]]) if len(st) else te
                return fin(tf,px,te)
            for la in LA:
                bidp=side(t0+la-1,sd<0); ja=np.searchsorted(T,t0+la); mv=sd*(bidp/p0-1)
                for dp in DP:
                    px=bidp*(1-sd*dp)+(sd*tk if dp==0 else 0)
                    if V[ja-1]<sd*px*(1-sd*1e-9): continue
                    h=np.flatnonzero(V[ja:np.searchsorted(T,t0+la+KE,"right")]<sd*px*(1-sd*1e-9))
                    if not len(h): continue
                    tf=T[ja+h[0]]; ext=V[:ja+h[0]+1].min(); z=[x for k in H for x in leave(tf,px,ext,H[k])]+[x for w in (5000,10000,20000,60000) for x in leave(tf,px,ext,None,w)]
                    for X in xs: O.append((c,job,sd,t0,X,la,dp,int(tf-t0-la),tf,px,mv,vp,*z))
    return O
N=["12","12m","6m","8","20","t5","t10","t20","t60"]
if __name__=="__main__":
    import glob,os,datetime as dt
    d0=(dt.date(2026,10,1)-dt.date(1970,1,1)).days; K=[(c,d,str(dt.date(1970,1,1)+dt.timedelta(days=d))[:7]) for c in sorted(os.listdir(S.TS)) if not c.startswith("LYN") for d in range(d0,d0+79) if os.path.exists(f"{S.TS}/{c}/{c}-{dt.date(1970,1,1)+dt.timedelta(days=d)}.tk")]; O=[]; print("coin-days",len(K),flush=True)
    with Pool(int(sys.argv[1]) if len(sys.argv)>1 else 6) as P:
        for o in P.imap_unordered(one,K,chunksize=2): O+=o
    pd.DataFrame(O,columns=["coin","job","sd","t0","X","la","dp","wait","tf","px","mv","vprev"]+[f"{k}|{y}" for k in N for y in ("usd","te","mae")]).to_pickle("react3.pkl"); print("done",len(O),flush=True)
