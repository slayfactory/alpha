# TK-1125: 50-ms grid around the FIRST fill of every position of cell 4034, four phases: 30 s before .. 60 s after. Bars end at t0's own bar + 50 ms * k; close, price of an order 100 ms later, high, low
import sys; sys.path.insert(0,"/data/tk1125/top-loss")
import storm as S,numpy as np,pandas as pd
from multiprocessing import Pool
A,B,ST=600,1200,50
def one(a):
    (c,d),g=a; d=int(d); mn,mx=g.t0.min(),g.t0.max(); ds=[d]+([d-1] if mn-d*S.DAY<40000 else [])+([d+1] if mx+70000>(d+1)*S.DAY else []); parts=[x for x in (S.rd(c,k) for k in sorted(ds)) if x is not None]
    if not parts: return []
    t,p,q,bm=[np.concatenate(x) for x in zip(*parts)]; O=[]
    for ix,t0 in zip(g.index,g.t0):
        e0=(int(t0)//ST+1)*ST; E=e0+ST*np.arange(-A,B); i=np.searchsorted(t,E,"left"); j=np.searchsorted(t,E+100,"right"); pr=p[np.maximum(i-1,0)]; i0=np.concatenate([[np.searchsorted(t,E[0]-ST,"left")],i[:-1]]); hi=pr.copy(); lo=pr.copy()
        for m in np.flatnonzero(i>i0): z=p[i0[m]:i[m]]; hi[m]=z.max(); lo[m]=z.min()
        O.append((ix,np.stack([pr,p[np.maximum(j-1,0)],hi,lo]).astype(np.float64)))
    return O
if __name__=="__main__":
    o=pd.read_pickle("/data/tk1125/top-loss/gmeta.pkl").reset_index(drop=True); o["d"]=o.t0//S.DAY; G=np.zeros((len(o),4,A+B)); k=0
    with Pool(7) as pool:
        for a in pool.imap_unordered(one,[(x,g[["t0"]]) for x,g in o.groupby(["coin","d"])],chunksize=4):
            for ix,g in a: G[ix]=g; k+=1
    np.save("/data/tk1125/top-loss/g50.npy",G); print("done",k,len(o))
