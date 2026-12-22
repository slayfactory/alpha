# TK-1125 hypothesis bank: cut the free full-book days (tardis, first of the month) to windows around our events: [-65 s .. +30 s] of every first fill
import pandas as pd,numpy as np,glob,gzip,os,datetime as dt
from multiprocessing import Pool
M="/data/tk1125/micro/tardis"; W="/data/tk1125/micro/win"; os.makedirs(W,exist_ok=True)
F=pd.read_pickle("/data/tk1125/top-loss/feat3.pkl")
def cut(f):
    b=os.path.basename(f)[:-7]; k,c,d=b.split("-",2); c0=c.replace("USDT",""); d0=(dt.date.fromisoformat(d)-dt.date(1970,1,1)).days
    x=F[(F.coin.str.replace("USDT","")==c0)&(F.t0//86400000==d0)]; iv=[]
    for t in sorted(x.t0): 
        a,z=(t-65000)*1000,(t+30000)*1000
        if iv and a<=iv[-1][1]: iv[-1][1]=z
        else: iv.append([a,z])
    n=0; i=0
    with gzip.open(f,"rt") as h,open(f"{W}/{b}.csv","w") as o:
        o.write(h.readline())
        for l in h:
            t=int(l.split(",",3)[2])
            while i<len(iv) and t>iv[i][1]: i+=1
            if i>=len(iv): break
            if t>=iv[i][0]: o.write(l); n+=1
    return b,len(x),n
if __name__=="__main__":
    with Pool(6) as P:
        for r in P.imap_unordered(cut,sorted(glob.glob(M+"/*.csv.gz"))): print(*r,flush=True)
