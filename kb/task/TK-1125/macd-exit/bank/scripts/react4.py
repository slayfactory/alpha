# TK-1125 batch 12: the entry without a ladder: deeper orders, an order only after the fall has stalled, resting targets with the MACD as the fallback. (A) surface around X 4 % / 0.5 % deeper; (B) exits: other MACD inputs and a hold control; (C) one 500 $ order at a time over all coins, with and without reinvesting; month and side; (D) places inside a breakout
import sys; sys.path.insert(0,"/data/tk1125/top-loss")
import storm as S,numpy as np,pandas as pd
from multiprocessing import Pool
from sim2 import hist,DAY,ST
XS=(.03,.04); LA=(50,100,250); DP=(.005,.01,.02,.03,.05); KE=1000; QT=(20,50,100,200,500); TG=(.25,.5,.75,1.)
def one(a):
    c,d,job=a; d=int(d); parts=[x for x in (S.rd(c,k) for k in (d-1,d,d+1)) if x is not None]; O=[]
    if not parts: return O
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
            h12=sd*hist(pr,(12,104,42)); j1=np.searchsorted(T,t0+3000,"right"); Vm=np.minimum.accumulate(V)
            def leave(tf,px,ext):
                j=np.searchsorted(E,tf,"right"); up=np.flatnonzero(h12[j:]>0); te=E[-1]
                if len(up): w=np.flatnonzero(h12[j+up[0]+1:]<h12[j+up[0]:-1]); te=E[j+up[0]+1+w[0]] if len(w) else te
                k=np.searchsorted(T,tf+10000); st=np.flatnonzero(V[k:np.searchsorted(T,te)]<=ext-1e-3*p0); te=min(te,T[k+st[0]]) if len(st) else te
                f0=np.searchsorted(T,tf); f1=max(np.searchsorted(T,te),f0+1); W=V[f0:f1]; v=500*(sd*((at(te+100)-sd*2*tk)/px-1)-4.9e-4); r=[v,te,sd*1e4*(sd*W.min()/px-1)]
                for g in TG:      # a resting target, live 100 ms after the fill, at a share of the way from the fill to the price before the blow
                    L=sd*(px+g*(p0-px)); k0=np.searchsorted(T,tf+100); hh=np.flatnonzero(V[k0:f1]>L*(1+sd*1e-9)); r+=[500*(sd*(sd*L/px-1)-2.8e-4),T[k0+hh[0]]] if len(hh) and L>sd*px else [v,te]
                return r
            def put(nm,ta,px):
                ja=np.searchsorted(T,ta)
                if ja==0 or V[ja-1]<sd*px*(1-sd*1e-9): return
                h=np.flatnonzero(V[ja:np.searchsorted(T,ta+KE,"right")]<sd*px*(1-sd*1e-9))
                if not len(h): return
                tf=T[ja+h[0]]; z=leave(tf,px,V[:ja+h[0]+1].min())
                for X in xs: O.append((c,job,sd,t0,X,nm,int(tf-t0),tf,px,*z))
            for la in LA:
                bidp=side(t0+la-1,sd<0)
                for dp in DP: put(f"bid {la} ms -{dp:.1%}",t0+la,bidp*(1-sd*dp))
            i00=np.searchsorted(T,t0)
            for q_ in QT:      # the first moment in 3 s with no new extreme for q_ ms, then 50 ms of delay
                new=np.flatnonzero(np.r_[True,Vm[i00+1:j1]<Vm[i00:j1-1]]) if j1>i00+1 else np.array([0]); tn=np.r_[T[i00+new],9e15]; gp=np.flatnonzero(np.diff(tn)>q_)
                if not len(gp): continue
                ts=int(tn[gp[0]])+q_
                if ts>t0+3000: continue
                bidp=side(ts+49,sd<0); put(f"stall {q_} ms, bid",ts+50,bidp+sd*tk); ex_=sd*Vm[max(np.searchsorted(T,ts,"right")-1,0)]; put(f"stall {q_} ms, extreme",ts+50,ex_+sd*tk); put(f"stall {q_} ms, extreme -0.5%",ts+50,ex_*(1-sd*.005))
                tf=ts+50; px=side(ts+50,sd>0)*(1+0*sd); z=leave(tf,px,V[:np.searchsorted(T,tf)+1].min()); z=[y-500*2.1e-4 if i in (0,3,5,7,9) else y for i,y in enumerate(z)]      # by market: the other side's quote, taker fee
                for X in xs: O.append((c,job,sd,t0,X,f"stall {q_} ms, market",int(tf-t0),tf,px,*z))
    return O
if __name__=="__main__":
    L=[]
    for p_ in (0,250,500,750): x=pd.read_csv(f"/data/tk1125/two-set/p{p_}/fills.tsv",sep="\t"); L.append(x[x.cell.isin([4034,4005])&~x.coin.str.startswith("LYN")])
    x=pd.concat(L); x["d"]=x.t_in_ms//DAY; K=sorted(set(x[["coin","d","job"]].itertuples(index=False,name=None))); O=[]
    with Pool(int(sys.argv[1]) if len(sys.argv)>1 else 6) as P:
        for o in P.imap_unordered(one,K,chunksize=2): O+=o
    pd.DataFrame(O,columns=["coin","job","sd","t0","X","nm","wait","tf","px","usd","te","mae"]+[f"{y}{g}" for g in TG for y in ("usd","te")]).to_pickle("react4.pkl"); print("done",len(O),flush=True)
