# every 6+ blow of the book: are the jumps between neighbouring prints the empty book (upper print = a buyer, lower = a seller), and is there a wash mark (same size back and forth at one price)?
import sys; sys.path.insert(0,"/data/tk1125/top-loss")
import storm as S,numpy as np,pandas as pd
from multiprocessing import Pool
def one(a):
    (c,d),g=a; r=S.rd(c,int(d)); O=[]
    if r is None: return O
    t,p,q,b=r
    for t0,sd in zip(g.t0,g.sd):
        for nm,a0,a1 in (("blow",t0-50,t0+1000),("hour before",t0-3600000,t0-60000)):
            i,j=np.searchsorted(t,[a0,a1]); P,B,Q=p[i:j],b[i:j],q[i:j]
            if j-i<20: continue
            x=np.diff(P)/P[:-1]*100; big=np.abs(x)>=1; up=np.where(x>0,B[1:],B[:-1]); lo=np.where(x>0,B[:-1],B[1:])   # side of the upper / lower print; 0 = buyer
            same=(Q[1:]==Q[:-1])&(P[1:]==P[:-1])&(B[1:]!=B[:-1])
            O.append(dict(w=nm,coin=c,t0=t0,n=j-i,usd=(P*Q).sum(),big=big.sum(),spread=(big&(up==0)&(lo==1)).sum(),oneside=(big&(up==lo)).sum(),wrong=(big&(up==1)&(lo==0)).sum(),wash=same.sum(),
              sprd=100*(np.median(P[B==0])/np.median(P[B==1])-1) if (B==0).any() and (B==1).any() else np.nan))
    return O
if __name__=="__main__":
    o=pd.read_pickle("ava.pkl"); o=o[(o.n1>=6)&~o.coin.str.startswith("LYN")].drop_duplicates(["coin","sd","t0"]); o["d"]=o.t0//86400000
    with Pool(6) as P: r=pd.DataFrame([y for x in P.imap_unordered(one,list(o.groupby(["coin","d"]))) for y in x])
    for w,x in r.groupby("w"): print(w,"cases",len(x),"trades",x.n.sum(),"| median trades",x.n.median(),"$",round(x.usd.median()),"| jumps >=1 %:",x.big.sum(),"of them buyer on top / seller below",x.spread.sum(),", one side",x.oneside.sum(),", seller on top / buyer below",x.wrong.sum(),"| cases with a jump",(x.big>0).sum(),"| equal size back and forth at one price, share of trades",round(x.wash.sum()/x.n.sum(),4))
