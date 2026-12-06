import csv, datetime as dt, math, pickle, sys
from collections import defaultdict
import numpy as np
R="/data/tk918/run"; K=3.0; DAY=86400000
sys.path.insert(0,"/data/tk918/repo/tools/p42/tk903")
W25=[("y%02d"%m, t0, f"2025-{m:02d}-01", f"2025-{m:02d}-31") for m,t0 in zip(range(1,13),["2024-12-12","2025-01-12","2025-02-09","2025-03-12","2025-04-11","2025-05-12","2025-06-11","2025-07-12","2025-08-12","2025-09-11","2025-10-12","2025-11-11"])]
W26=[("m01","2025-12-12","2026-01-01","2026-01-31"),("m02","2026-01-12","2026-02-01","2026-02-28"),("m03","2026-02-09","2026-03-01","2026-03-31"),("m04","2026-03-12","2026-04-01","2026-04-30"),("m05","2026-04-11","2026-05-01","2026-05-31"),("m06","2026-05-12","2026-06-01","2026-06-30"),("wa","2026-06-17","2026-07-01","2026-08-25"),("wb","2026-07-25","2026-08-26","2026-09-24"),("wc","2026-09-01","2026-09-25","2026-11-13"),("n1","2026-10-25","2026-11-14","2026-11-24"),("fwd","2026-11-05","2026-11-25","2026-12-31")]
def ms(d): return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp()*1000)
def ds(x): return dt.datetime.fromtimestamp(x/1000,dt.timezone.utc).strftime("%Y-%m-%d")
def load(cell, W):
  out={}
  for w,t0,lo,hi in W:
    p=f"{R}/fwd/{cell}" if w=="fwd" else f"{R}/hist/{w}/{cell}"
    b=ms(t0)
    for r in csv.DictReader(open(p+"/short-trades.csv")):
      e=b+int(r["entry_ms"]); d=ds(e)
      if not lo<=d<=hi: continue
      if w=="fwd" and d>"2026-12-03" and r["kind"]=="forced": continue
      out[(w,r["sym"],int(r["sig_ms"]))]=dict(sym=r["sym"],sig=b+int(r["sig_ms"]),ent=e,ext=b+int(r["exit_ms"]),kind=r["kind"],takes=int(r["takes"]),usd=float(r["net"])*K)
  return out
def dd(v):
  eq=np.cumsum(v); pk=np.maximum.accumulate(np.concatenate([[0.],eq]))[1:]; i=int(np.argmax(pk-eq)); j=int(np.argmax(eq[:i+1])) if eq[:i+1].max()>0 else -1
  return float((pk-eq).max()), j, i
rng=np.random.default_rng(12345)
def boot(v,nb=10000):
  n=len(v); b=math.ceil(n**(1/3)); nbk=math.ceil(n/b)
  st=rng.integers(0,n-b+1,(nb,nbk)); idx=(st[:,:,None]+np.arange(b)).reshape(nb,-1)[:,:n]
  return np.percentile(v[idx].sum(1),[2.5,97.5])
cl=pickle.load(open("/data/tk914-ver/hclose.pkl","rb"))
def f24(sig):
  h=sig//3600000+1; r=[]
  for s,c in cl.items():
    a=c.get(h); z=c.get(h+24)
    if a and z: r.append(z/a-1)
  return float(np.median(r))*100 if len(r)>50 else float("nan")
for base,cell in [("c5n","c5nf30s20t24"),("c0","c0f30s20t24")]:
  for y,W,lo,mid in [("2025",W25,"2025-01-01","2025-06-30"),("2026",W26,"2026-01-01","2026-06-30")]:
    B=load(base,W); C=load(cell,W)
    d0=ms(lo)//DAY; d1=max(max(x["ext"] for x in B.values()),max(x["ext"] for x in C.values()))//DAY
    if y=="2025": d1=max(d1,ms("2025-12-31")//DAY)
    vb=np.zeros(d1-d0+1); vc=np.zeros(d1-d0+1)
    for x in B.values(): vb[x["ext"]//DAY-d0]+=x["usd"]
    for x in C.values(): vc[x["ext"]//DAY-d0]+=x["usd"]
    hb=sum(x["usd"] for x in B.values() if ds(x["ext"])<=mid); hc=sum(x["usd"] for x in C.values() if ds(x["ext"])<=mid)
    db,_,_=dd(vb); dc,pj,ti=dd(vc); ci=boot(vc-vb)
    print(f"{cell} {y}: nB {len(B)} nC {len(C)} SB {vb.sum():+.1f} SC {vc.sum():+.1f} D {vc.sum()-vb.sum():+.1f} CI [{ci[0]:+.0f};{ci[1]:+.0f}] halves {hc-hb:+.1f}/{(vc.sum()-hc)-(vb.sum()-hb):+.1f} ddB {db:.1f} ddC {dc:.1f} ratio {dc/db:.2f} ddC peak {ds((d0+pj)*DAY) if pj>=0 else start} trough {ds((d0+ti)*DAY)}")
    if y=="2026":
      p0=ms(ds((d0+pj)*DAY)); 
      ks=set(B)|set(C); rows=[]
      for k in ks:
        b=B.get(k); c=C.get(k)
        ext=(c or b)["ext"]
        if ext<p0+DAY: continue
        dlt=(c["usd"] if c else 0)-(b["usd"] if b else 0)
        if abs(dlt)<1e-9: continue
        new_stop = c is not None and c["kind"]=="stop" and (b is None or b["kind"]!="stop")
        rows.append((ds(ext),k[1],(b or {}).get("kind","-"),(c or {}).get("kind","-"),(b or {}).get("usd",0),(c or {}).get("usd",0),dlt,new_stop,f24((c or b)["sig"])))
      rows.sort()
      ns=[r for r in rows if r[7]]
      print(f"  dd window from {ds(p0)}: changed {len(rows)} sumD {sum(r[6] for r in rows):+.1f}; new stops {len(ns)} sumD {sum(r[6] for r in ns):+.1f}; alt f24 median new stops {np.nanmedian([r[8] for r in ns]):+.2f}%")
      for r in rows: print("   ",r[0],r[1],r[2],"->",r[3],f"{r[4]:+.1f} -> {r[5]:+.1f} D {r[6]:+.1f}","NEWSTOP" if r[7] else "",f"alt24 {r[8]:+.2f}%")
