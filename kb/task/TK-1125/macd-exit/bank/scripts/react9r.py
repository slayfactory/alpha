# TK-1125 batch 27 (rung order repaired, critic round 3: fills of one ms go shallowest first): limits that wait for a BOUNCE. The order goes to the running extreme only after the price came back Z % from it (50 ms of flight), a deeper extreme needs a new bounce; a further lot (up to N) needs a further bounce. (A) entry on a blow of 4 % within 1 s, life of the order = 5.3 s or an event: the MACD wave that followed the last extreme has broken; (B) the ladder books: the stored first fill, then static rungs cut at N lots (control) or bounce lots; or the first lot by a bounce too. Exit: MACD from the last fill, stop 5 % from the average price awake at once
import sys; sys.path.insert(0,"/data/tk1125/top-loss")
import os; os.environ["NUMBA_CACHE_DIR"]="/data/tk1125/top-loss/nb"
import storm as S,numpy as np,pandas as pd,datetime as dt
from numba import njit
from multiprocessing import Pool
from sim2 import DAY
from gtag import gate,wn
MO={0:125,250:187,500:0,750:62}; ZS=(.005,.01,.02,.03); NB=2000
@njit(cache=True)
def hist(x,a,b,c):
    n=len(x); h=np.empty(n); u=v=x[0]; s=0.0; A,B,C=2/(a+1),2/(b+1),2/(c+1)
    for i in range(n): u+=A*(x[i]-u); v+=B*(x[i]-v); m=u-v; s+=C*(m-s); h[i]=m-s
    return h
@njit(cache=True)
def table(h,E):   # exit time for a fill before bar b: the first bar with the histogram on our side, then the first lower bar
    n=len(h); nx=np.empty(n+1,np.int64); w=n; o=-1; nw=np.empty(n+2,np.int64); nw[n]=nw[n+1]=n
    for i in range(n-1,-1,-1): nw[i]=i if i>0 and h[i]<h[i-1] else nw[i+1]
    r=E[-1]
    nx[n]=E[-1]
    for i in range(n-1,-1,-1):
        if h[i]>0: k=nw[i+1]; r=E[k] if k<n else E[-1]
        nx[i]=r
    return nx
@njit(cache=True)
def sim(t,V,k0,sd,ti,pi,mode,Z,N,Y,E,nx,no,life,L0):
    # mode 0 static rungs (ti, pi) up to N; 1 the first stored lot, then bounce lots; 2 every lot by a bounce. V = side-signed price. returns lots, sum of coins per $, exit time, avg, worst, best, first fill
    n=0; w=0.0; avg=0.0; te=E[-1]; L=L0; tb=-1; m=0; lo=0.0; hi=0.0; tf=0; t0=t[k0]; tl=t0+life if life>0 else nx[np.searchsorted(E,t0,side="right")] if False else 0
    b=np.searchsorted(E,t0,"right"); tl=t0+life if life>0 else no[b]
    for i in range(k0,len(t)):
        if n and t[i]>=te: return n,w,te,avg,lo,hi,tf
        if n==0 and mode==2 and t[i]>tl: return 0,0.0,t[i],0.0,0.0,0.0,0
        v=V[i]
        if mode==0 or (mode==1 and n==0):
            while m<len(ti) and m<N and t[i]>=ti[m] and (mode==0 or m==0):
                w+=1/pi[m]; n+=1; m+=1; avg=n/w; te=nx[np.searchsorted(E,t[i],"right")]; lo=hi=0.0
                if n==1: tf=t[i]
                L=min(v,sd*pi[m-1])
        if mode>=1:
            if v<L:
                if tb>=0 and t[i]>=tb+50 and n<N and (n or life<=0 or t[i]<=t0+life):
                    w+=1/(sd*L); n+=1; avg=n/w; te=nx[np.searchsorted(E,t[i],"right")]; lo=hi=0.0
                    if n==1: tf=t[i]
                L=v; tb=-1
                if n==0 and life<=0: tl=no[np.searchsorted(E,t[i],"right")]
            elif tb<0 and (v-L)/abs(L)>=Z: tb=t[i]
        if n:
            g=v/avg-sd
            if g<lo: lo=g
            if g>hi: hi=g
            if v<=sd*avg*(1-sd*Y): return n,w,t[i],avg,lo,hi,tf
    return n,w,te,avg,lo,hi,tf
def load(c,d):
    parts=[x for x in (S.rd(c,d-1),S.rd(c,d),S.rd(c,d+1)) if x is not None]
    if not parts: return None
    t,p,q,b=[np.concatenate([x[i] for x in parts]) for i in range(4)]; m=(t>=d*DAY-300000)&(t<(d+1)*DAY+320000); t,p,q,b=t[m].astype(np.int64),p[m].astype(float),q[m],b[m]>0
    if len(t)<1000: return None
    tk=np.diff(np.unique(p[:200000])); return t,p,np.concatenate([[0],np.cumsum(np.where(b,-1,1)*p*q)]),tk[tk>1e-12].min()
def bars(t,p,cs,t0,off,sd):
    E=((t0-off)//250)*250+off+250*np.arange(-800,NB-800); j=np.searchsorted(t,E,"left"); pr=p[np.maximum(j-1,0)]; cv=cs[j]-cs[j[0]]; return E.astype(np.int64),{"p6":table(sd*hist(pr,6,52,21),E),"p12":table(sd*hist(pr,12,104,42),E),"flow":table(sd*hist(cv,16,64,21),E)}
def usd(t,p,tk,sd,r):
    n,w,tx,avg,lo,hi,tf=r
    if not n: return None
    x=p[max(np.searchsorted(t,tx+100,"right")-1,0)]-sd*2*tk; return n,sd*(x*w*500-500*n)-500*n*4.9e-4,int(tx),1e4*lo,1e4*hi,int(tf),500*w,x
NONE=(np.zeros(0,np.int64),np.zeros(0))
def one(a):
    c,d,job,G=a; A=[];B=[]; r=load(c,d)
    if r is None: return A,B
    t,p,cs,tk=r
    if gd.get((c,d),0) or G is None or True:
        ref=np.maximum(np.searchsorted(t,t-1000,"right")-1,0); rr=p/p[ref]-1; inn=(t>=d*DAY)&(t<(d+1)*DAY)
        for sd in (1,-1):
            last=-9e15
            for i in np.flatnonzero(inn&(sd*rr<=-.04)):
                if t[i]-last<=60000: continue
                last=t[i]; t0=int(t[i])
                if c not in wn or not gate(c,t0): continue
                E,X=bars(t,p,cs,t0,0,sd); e=np.searchsorted(t,E[-1]); s=max(ref[i],0); T,V=t[s:e],sd*p[s:e]; k0=i-s; L0=V[:k0+1].min()
                for ex in ("p12","flow"):
                    for ln,lf,no in (("5.3s",5300,X[ex]),("20s",20000,X[ex]),("e6",0,X["p6"]),("e12",0,X["p12"]),("eflow",0,X["flow"])):
                        for Z in ZS:
                            for N in (1,2,3,5):
                                u=usd(t,p,tk,sd,sim(T,V,k0,sd,*NONE,2,Z,N,.05,E,X[ex],no,lf,L0))
                                if u: A.append((c,job,sd,t0,ex,ln,Z,N,*u))
    if G is not None:
        for (ce,ph,pos,sd),g in G.groupby(["cell","phase","pos","sd"]):
            g=g.assign(o=-sd*g.p_in).sort_values(["t_in_ms","o"]); ti,pi=g.t_in_ms.values.astype(np.int64),g.p_in.values.astype(float); t0=int(ti[0]); E,X=bars(t,p,cs,t0,MO[ph],sd); k0=np.searchsorted(t,t0); e=np.searchsorted(t,E[-1]); T,V=t[k0:e],sd*p[k0:e]
            if len(T)<2: continue
            own="p6" if ce==4034 else "p12"
            for ex in (own,"flow"):
                for N in (1,2,3,5,99):
                    u=usd(t,p,tk,sd,sim(T,V,0,sd,ti,pi,0,.01,N,.05,E,X[ex],X[ex],0,V[0])); B.append((ce,ph,c,job,pos,sd,t0,len(ti),g.net_usd.sum(),ex,"static",0.,N,*u))
                for Z in ZS:
                    for N in (2,3,5,10):
                        u=usd(t,p,tk,sd,sim(T,V,0,sd,ti,pi,1,Z,N,.05,E,X[ex],X[ex],0,V[0])); B.append((ce,ph,c,job,pos,sd,t0,len(ti),g.net_usd.sum(),ex,"bounce",Z,N,*u))
                    for N in (1,2,3):
                        u=usd(t,p,tk,sd,sim(T,V,0,sd,*NONE,2,Z,N,.05,E,X[ex],X["p6"],0,V[0]))
                        if u: B.append((ce,ph,c,job,pos,sd,t0,len(ti),g.net_usd.sum(),ex,"first too",Z,N,*u))
    return A,B
gd={}
if __name__=="__main__":
    L=[]
    for nm,cells in (("two-set",[4034]),("ladder",[4350])):
        for ph in (0,250,500,750): x=pd.read_csv(f"/data/tk1125/{nm}/p{ph}/fills.tsv",sep="\t",usecols=["cell","job","coin","pos","sd","t_in_ms","p_in","net_usd"]); L.append(x[x.cell.isin(cells)&~x.coin.str.startswith("LYN")].assign(phase=ph))
    x=pd.concat(L,ignore_index=True); x["d"]=x.groupby(["cell","phase","job","coin","pos"]).t_in_ms.transform("min")//DAY; x=x.sort_values("d"); G={k:g for k,g in x.groupby(["coin","d"])}
    d0=(dt.date(2026,10,1)-dt.date(1970,1,1)).days; J=lambda d:str(dt.date(1970,1,1)+dt.timedelta(days=int(d)))[:7]; K=set(G)|{(c,d) for c in sorted(os.listdir(S.TS)) if not c.startswith("LYN") and c in wn for d in range(d0,d0+79) if os.path.exists(f"{S.TS}/{c}/{c}-{dt.date(1970,1,1)+dt.timedelta(days=d)}.tk") and ((wn[c][:,0]<(d+1)*DAY)&(wn[c][:,1]>d*DAY)).any()}
    K=sorted(K); 
    if len(sys.argv)>2: K=[k for k in K if k in G][:int(sys.argv[2])]
    K=[(c,int(d),J(d),G.get((c,d))) for c,d in K]; print("coin-days",len(K),flush=True); A=[];B=[]
    with Pool(int(sys.argv[1])) as P:
        for i,(a,b) in enumerate(P.imap_unordered(one,K,chunksize=2)):
            A+=a;B+=b
            if i%200==0: print(i,flush=True)
    M=["n","usd","te","mae","mfe","tf","coins","pout"]; pd.DataFrame(A,columns=["coin","job","sd","t0","ex","life","Z","N",*M]).to_pickle("react9ra.pkl"); pd.DataFrame(B,columns=["cell","phase","coin","job","pos","sd","t0","lots","base","ex","kind","Z","N",*M]).to_pickle("react9rb.pkl"); print("done",len(A),len(B),flush=True)
