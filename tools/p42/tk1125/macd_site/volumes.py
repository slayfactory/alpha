# TK-1125 site: $ volume of the coin before each trade, for the volume filter. Windows of 24 h and 1 h ending at the last full minute before the first fill, so the blow's own prints stay out.
# usage (srv): PYTHONPATH=<code>/tk1125 python volumes.py <trades/index.json> <out.json> [processes, default 4]
import sys,os,json,datetime as dt
import numpy as np
from multiprocessing import Pool
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),".."))
import wick_trades_export as W
DAY=86400000; TS="/data/p42-tk599/tick-store"
def day(a):
    c,d=a; d=int(d); g=np.full(1440,np.nan)
    r=W.read_day_full(f"{TS}/{c}/{c}-{dt.date(1970,1,1)+dt.timedelta(days=d)}.tk",d)          # (ms, price e8, qty, side, qty decimals, ..)
    if r is not None: g=np.bincount(((r[0]-d*DAY)//60000).clip(0,1439).astype(int),(r[1]/1e8)*(r[2]/10.0**r[4]),1440)
    return a,g
if __name__=="__main__":
    j=json.load(open(sys.argv[1])); c=j["episodes"]["cols"]; E=[(r[c.index("ep")],r[c.index("sym")],r[c.index("open_ms")]) for r in j["episodes"]["rows"]]
    need=sorted({(s,d) for _,s,t in E for d in (t//DAY-1,t//DAY)})
    with Pool(int(sys.argv[3]) if len(sys.argv)>3 else 4) as p: G=dict(p.imap_unordered(day,need,chunksize=8))
    out={}; miss=0
    for ep,s,t in E:
        d=t//DAY; m=(t-d*DAY)//60000+1440; g=np.concatenate([G[s,d-1],G[s,d]]); a,b=g[m-1440:m],g[m-60:m]
        if np.isnan(a).any(): miss+=1; out[ep]=[None,None if np.isnan(b).any() else round(b.sum())]
        else: out[ep]=[round(a.sum()),round(b.sum())]
    json.dump(out,open(sys.argv[2],"w"),separators=(",",":")); v=np.array([x for x in out.values() if x[0] is not None],float)
    print("trades",len(out),"without a full day of tape",miss); print("24 h, M$ min/10/50/90/max",np.round(np.quantile(v[:,0],[0,.1,.5,.9,1])/1e6,1)); print("1 h, M$",np.round(np.quantile(v[:,1],[0,.1,.5,.9,1])/1e6,2))
