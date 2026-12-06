import csv,pickle,math,numpy as np
from collections import defaultdict
R="/data/tk914/run"
rows=list(csv.DictReader(open("/data/tk914-ver/h10.csv")))
T={(r["w"],r["cell"],r["sym"],r["sig_min"]):r for r in csv.DictReader(open("/data/tk911/tickf.csv"))}
memo={}
def load(w,c):
    if (w,c) not in memo:
        d=f"{R}/fwd/{c}" if w=="fwd" else f"{R}/hist/{w}/{c}"
        memo[(w,c)]={(x["sym"],x["sig_min"]):x for x in csv.DictReader(open(f"{d}/short-trades.csv"))}
    return memo[(w,c)]
for x in rows:
    for c,tag in ((x["base"],"b"),(x["base"]+"h10","c")):
        t=load(x["w"],c).get((x["sym"],x["sig"]))
        if t: 
            x[tag+"0"]=int(x["sig_abs"])+int(t["entry_ms"])-int(t["sig_ms"]); x[tag+"1"]=int(x["sig_abs"])+int(t["exit_ms"])-int(t["sig_ms"])
    for k in ("bp","cp","d"): x[k]=float(x[k])
rng=np.random.default_rng(914)
def boot(rs):
    by=defaultdict(float)
    for x in rs: by[int(x["sig_abs"])//86400000]+=x["d"]
    d0,d1=min(by),max(by); s=np.array([by.get(d,0.) for d in range(d0,d1+1)]); n=len(s); b=math.ceil(n**(1/3))
    out=[]
    for _ in range(4000):
        st=rng.integers(0,n-b+1,math.ceil(n/b)); idx=(st[:,None]+np.arange(b)).ravel()[:n]; out.append(s[idx].sum())
    return np.percentile(out,[2.5,97.5])
def p1(rs,tag,pk):
    rs=sorted((x for x in rs if tag+"0" in x),key=lambda x:x[tag+"0"]); free=0; tot=0; n=0
    for x in rs:
        if x[tag+"0"]>=free: free=x[tag+"1"]; tot+=x[pk]; n+=1
    return n,tot
print("== bootstrap by days (block n^1/3), p=1 greedy estimate")
for base in ("cn","c5n"):
  for y in ("2025","2026"):
    rs=[x for x in rows if x["base"]==base and x["year"]==y]
    lo,hi=boot(rs)
    nb,sb=p1(rs,"b","bp"); nc,sc=p1(rs,"c","cp")
    print(base,y,"dSum %.1f CI [%.0f; %.0f]"%(sum(x["d"] for x in rs),lo,hi),"| p=1 base n %d %.1f  h10 n %d %.1f  d %.1f"%(nb,sb,nc,sc,sc-sb))
# alt index
cl=pickle.load(open("/data/tk914-ver/hclose.pkl","rb"))
syms=sorted(cl); allh=sorted({h for s in syms for h in cl[s]}); h0=allh[0]; H=allh[-1]-h0+1
M=np.full((len(syms),H),np.nan,np.float32)
for i,s in enumerate(syms):
    for h,v in cl[s].items(): M[i,h-h0]=v
def idx(h,a,b):
    i,j=h+a-h0,h+b-h0
    if i<0 or j>=H: return float("nan")
    r=M[:,j]/M[:,i]-1; r=r[np.isfinite(r)]
    return float(np.median(r)) if len(r)>50 else float("nan")
for x in rows:
    h=int(x["sig_abs"])//3600000+1
    x["f24"]=idx(h,0,24); x["p24"]=idx(h-1,-24,0)
print("== alt index (median 24h return of all contracts): forward 24h after signal (f24) and prior 24h (p24), %")
for base in ("cn","c5n"):
  for y in ("2025","2026"):
    rs=[x for x in rows if x["base"]==base and x["year"]==y and not math.isnan(x["f24"])]
    hit=[x for x in rs if x["ck"]=="takes" and x["bk"]!="takes"]; ns=[x for x in rs if x["ck"]=="stop" and x["bk"]!="stop"]
    m=lambda a,k: 100*np.mean([x[k] for x in a])
    q=np.percentile([x["f24"] for x in rs],[33.3,66.7])
    grp=lambda x: "down" if x["f24"]<q[0] else "up" if x["f24"]>=q[1] else "mid"
    s={g:(sum(1 for x in rs if grp(x)==g),sum(x["d"] for x in rs if grp(x)==g)) for g in ("down","mid","up")}
    sg={g:(sum(1 for x in rs if (x["f24"]<0)==(g=="neg")),sum(x["d"] for x in rs if (x["f24"]<0)==(g=="neg"))) for g in ("neg","pos")}
    hr=lambda a: "%d/%d=%.0f%%"%(len([x for x in a if x in hit]),len([x for x in a if x in hit or x in ns]),100*len([x for x in a if x in hit])/max(1,len([x for x in a if x in hit or x in ns])))
    print(base,y,"all f24 %.2f | hits f24 %.2f p24 %.2f | newstops f24 %.2f p24 %.2f"%(m(rs,"f24"),m(hit,"f24"),m(hit,"p24"),m(ns,"f24"),m(ns,"p24")),
      "| terciles f24 cuts %.2f/%.2f"%(100*q[0],100*q[1]),{g:(n,round(v)) for g,(n,v) in s.items()},"| sign",{g:(n,round(v)) for g,(n,v) in sg.items()},
      "| reach in idx-up(f24>=0):",hr([x for x in rs if x["f24"]>=0]),"idx-down:",hr([x for x in rs if x["f24"]<0]))
    # beta-neutral: remove market: far part ~ half lot short; Δ minus hedge-equivalent? report Δ per trade regressed on f24
    a=np.array([x["f24"] for x in rs]); dd=np.array([x["d"] for x in rs]); A=np.vstack([np.ones_like(a),a]).T; c=np.linalg.lstsq(A,dd,rcond=None)[0]
    print("   regression d = %.2f + %.1f*f24  -> market-neutral sum (intercept*n) %.0f"%(c[0],c[1],c[0]*len(rs)))
pickle.dump(rows,open("/data/tk914-ver/rows.pkl","wb"))
