# TK-1125 hypothesis bank, batch 4: Binance's public book depth (30 s), open interest (5 min), mark / index premium (1 min) for the coin-days of our events; and the free first-of-month days of tardis.dev (best bid / ask and liquidations by the microsecond)
import pandas as pd,urllib.request,os,sys,datetime as dt
from concurrent.futures import ThreadPoolExecutor
O="/data/tk1125/micro"; B="https://data.binance.vision/data/futures/um/daily"
def get(a):
    u,f=a
    if os.path.exists(f) and os.path.getsize(f)>0: return 1
    for _ in range(3):
        try:
            r=urllib.request.Request(u,headers={"User-Agent":"research"}); d=urllib.request.urlopen(r,timeout=120).read(); os.makedirs(os.path.dirname(f),exist_ok=True); open(f+".p","wb").write(d); os.replace(f+".p",f); return 1
        except urllib.error.HTTPError as e:
            if e.code in (404,403,401): return e.code
        except Exception: pass
    return -1
U=pd.read_pickle("/data/tk1125/top-loss/feat3.pkl")[["coin","t0"]]; day=U.t0//86400000; S=sorted(set(zip(U.coin,day))|set(zip(U.coin,day-1))); D=lambda k:str(dt.date(1970,1,1)+dt.timedelta(days=int(k))); J=[]
for c,k in S:
    d=D(k); J+=[(f"{B}/{x}/{c}/{c}-{x}-{d}.zip",f"{O}/{x}/{c}-{d}.zip") for x in ("bookDepth","metrics")]+[(f"{B}/premiumIndexKlines/{c}/1m/{c}-1m-{d}.zip",f"{O}/premium/{c}-{d}.zip")]
T=[]
for c,k in sorted(set(zip(U.coin,day))):
    d=D(k)
    if d.endswith("-01"): T+=[(f"https://datasets.tardis.dev/v1/binance-futures/{x}/{d.replace('-','/')}/{c}.csv.gz",f"{O}/tardis/{x}-{c}-{d}.csv.gz") for x in ("book_ticker","liquidations","book_snapshot_25")]
if __name__=="__main__":
    with ThreadPoolExecutor(10) as P: r=list(P.map(get,J)); print("binance",len(J),pd.Series(r).value_counts().to_dict(),flush=True)
    with ThreadPoolExecutor(4) as P: r=list(P.map(get,T)); print("tardis",list(zip([x[1].split('/')[-1] for x in T],r)),flush=True)
