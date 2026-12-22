# TK-1125 batch 14: the second prick. After a blow of X within 1 s nothing is sent at once; W ms later ONE order rests at a level fixed by what has been seen by then: A = the bid at t0+50 ms x (1-dp), only if the price has not been there yet; B = the extreme so far x (1-dp). It stands KE. Exit 12/104/42, stop as in react3
import sys; sys.path.insert(0,"/data/tk1125/top-loss")
import storm as S,numpy as np,pandas as pd
from multiprocessing import Pool
from sim2 import hist,DAY,ST
from gtag import gate
XS=(.03,.04,.05); WS=(150,300,500,1000,2000); DA=(.0025,.005,.01); DB=(0,.0025,.005,.01); KS=(1000,5000,20000)
def one(a):
    c,d,job=a; d=int(d); O=[]
    try: x0=S.rd(c,d)
    except Exception: return O
    if x0 is None or len(x0[0])<200: return O
    t,p=x0[0],x0[1]; r=p/p[np.maximum(np.searchsorted(t,t-1000,"right")-1,0)]-1
    if np.abs(r).max()<.0295: return O
    parts=[x for x in (S.rd(c,d-1),x0,S.rd(c,d+1)) if x is not None]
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
            t0=int(t[i])
            if not gate(c,t0): continue
            E=(t0//ST)*ST+ST*np.arange(-800,1200); j=np.searchsorted(t,E,"left"); pr=p[np.maximum(j-1,0)]; p0=ref[i]; a0=max(np.searchsorted(t,t0-1000,"right")-1,0); i1=np.searchsorted(t,E[-1]); T=t[a0:i1]; V=sd*p[a0:i1]; h12=sd*hist(pr,(12,104,42))
            def leave(tf,px,ext):
                te=E[-1]; j=np.searchsorted(E,tf,"right"); up=np.flatnonzero(h12[j:]>0)
                if len(up): w=np.flatnonzero(h12[j+up[0]+1:]<h12[j+up[0]:-1]); te=E[j+up[0]+1+w[0]] if len(w) else te
                k=np.searchsorted(T,tf+10000); st=np.flatnonzero(V[k:np.searchsorted(T,te)]<=ext-1e-3*p0); te=min(te,T[k+st[0]]) if len(st) else te
                pat=V[np.searchsorted(T,tf):max(np.searchsorted(T,te),np.searchsorted(T,tf)+1)]; return 500*(sd*((at(te+100)-sd*2*tk)/px-1)-4.9e-4),int(te),sd*1e4*(sd*pat.min()/px-1)
            b50=side(t0+49,sd<0)
            for W in WS:
                ja=np.searchsorted(T,t0+W); ex=sd*V[:np.searchsorted(T,t0+W-50,"right")].min()  # what is known 50 ms before the order is in the book
                for kind,L in [("A",[(q,b50*(1-sd*q)) for q in DA]),("B",[(q,ex*(1-sd*q)) for q in DB])]:
                    for dp,px in L:
                        if V[ja-1]<sd*px*(1-sd*1e-9) or V[:ja].min()<sd*px-1e-12*p0 and kind=="A": continue
                        g=np.flatnonzero(V[ja:np.searchsorted(T,t0+W+KS[-1],"right")]<sd*px*(1-sd*1e-9))
                        if not len(g): continue
                        tf=int(T[ja+g[0]]); z=leave(tf,px,V[:ja+g[0]+1].min()); wt=tf-t0-W
                        for X in xs: O.append((c,job,sd,t0,X,W,kind,dp,wt,tf,px,*z))
    return O
if __name__=="__main__":
    import os,datetime as dt
    d0=(dt.date(2026,10,1)-dt.date(1970,1,1)).days; G=pd.read_pickle("react3g.pkl") if False else None
    U=pd.read_pickle("react3.pkl")[["coin","job","t0"]]; from gtag import wn
    K=[(c,d,str(dt.date(1970,1,1)+dt.timedelta(days=d))[:7]) for c in sorted(os.listdir(S.TS)) if not c.startswith("LYN") and c in wn for d in range(d0,d0+79) if os.path.exists(f"{S.TS}/{c}/{c}-{dt.date(1970,1,1)+dt.timedelta(days=d)}.tk") and ((wn[c][:,0]<(d+1)*DAY)&(wn[c][:,1]>d*DAY)).any()]; O=[]; print("coin-days",len(K),flush=True)
    with Pool(int(sys.argv[1]) if len(sys.argv)>1 else 5) as P:
        for o in P.imap_unordered(one,K,chunksize=2): O+=o
    pd.DataFrame(O,columns=["coin","job","sd","t0","X","W","kind","dp","wt","tf","px","usd","te","mae"]).to_pickle("react5.pkl"); print("done",len(O),flush=True)
