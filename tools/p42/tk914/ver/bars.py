import sys,os,csv,pickle,numpy as np
from collections import defaultdict
sys.path.insert(0,"/data/tk914/repo/tools/p42")
import bars42 as B
S="/data/bars/m42"
need=defaultdict(set)
for r in csv.DictReader(open("/data/tk914-ver/h10.csv")):
    d=int(r["sig_abs"])//86400000
    for k in range(-2,4): need[r["sym"]].add(d+k)
closes={}; mins={}
for fn in sorted(os.listdir(S)):
    if not fn.endswith(".m42"): continue
    sym=fn[:-4]
    b,days,_=B.read_store(f"{S}/{fn}")
    hc={}; mm={}
    for d,off,ln in days:
        if d < 20055: continue
        x=B.decode_day(b[off:off+ln])
        c=x[3]
        for h in range(24):
            seg=c[h*60:(h+1)*60]; nz=seg[seg>0]
            if len(nz): hc[d*24+h]=float(nz[-1])
        if d in need.get(sym,()): mm[d]=x[1:4].copy()
    closes[sym]=hc
    if mm: mins[sym]=mm
pickle.dump(closes,open("/data/tk914-ver/hclose.pkl","wb"))
pickle.dump(mins,open("/data/tk914-ver/mins.pkl","wb"))
print(len(closes),len(mins),sum(len(v) for v in mins.values()))
