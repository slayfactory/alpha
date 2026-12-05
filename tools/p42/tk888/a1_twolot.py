"""TK-888 step 1: tape facts for the four 2-lot stops of K0 (SIREN, NEIRO, AKE, ARX): lot-2 timing, trigger vs previous tick (gap), sweep size at the trigger ms, return below the stop level after, why not in the line."""
import csv, sys, datetime as dt
sys.path.insert(0,'/data/tk888/code')
from tape import *
import numpy as np
W={'m02':'2026-01-12','m04':'2026-03-12','wa':'2026-06-17','m06':'2026-05-12'}
CASES=[('m02','SIRENUSDT'),('m04','NEIROUSDT'),('wa','AKEUSDT'),('m06','ARXUSDT')]
line={(r['sym'],r['day']) for r in csv.DictReader(open('/data/tk888/line.csv'))}
for w,sym in CASES:
    t0=int(dt.datetime.fromisoformat(W[w]).replace(tzinfo=dt.timezone.utc).timestamp()*1000)
    base=f'/data/tk861/b25/hist/{w}/b25'
    tr=[r for r in csv.DictReader(open(f'{base}/short-trades.csv')) if r['sym']==sym and r['kind']=='stop' and float(r['net'])*5<-55][0]
    sig=int(tr['sig_ms'])
    od=[r for r in csv.DictReader(open(f'{base}/short-orders.csv')) if r['sym']==sym and int(r['sig_ms'])==sig]
    e1=[r for r in od if r['role']=='e1' and r['event']=='fill'][0]; e2=[r for r in od if r['role']=='e2' and r['event']=='fill']
    stp=[r for r in od if r['role']=='stop' and r['event']=='place']; sf=[r for r in od if r['role']=='stop' and r['event']=='fill']
    trig=t0+int(sf[0]['aux_ms']); fill=t0+int(sf[0]['ms'])
    lv=[r for r in csv.DictReader(open(f'{base}/short-setup.csv')) if r['sym']==sym and int(r['sig_ms'])==sig and r['role']=='level'][0]
    t,p,q,s=load_range(sym,trig-30*60000,trig+30*60000)
    k=np.where(t>=trig)[0][0]; pre=p[:k]; prev_px=pre[-1]
    stop1=int(stp[0]['px_e8'])/1e8
    trigtick=np.where((t>=trig)&(p>=min(int(x['px_e8']) for x in stp)/1e8))[0][0]
    jump=(p[trigtick]/prev_px-1)*100
    # max price within 10 ms of the trigger
    k10=(t>=trig)&(t<=trig+10); hi10=p[k10].max()
    # first return below entry (profit) and below stop level after fill
    after=np.where((t>fill)&(p<=stop1))[0]
    ret_stop=(t[after[0]]-fill)/1000 if len(after) else None
    e1px=int(e1['px_e8'])/1e8
    afterp=np.where((t>fill)&(p<=e1px))[0]
    ret_entry=(t[afterp[0]]-fill)/1000 if len(afterp) else None
    print(f"{sym} {utc(trig,4)} GMT+4 | lots 2 (lot2 delay {(int(e2[0]['ms'])-int(e1['ms']))/1000:.0f}s) | e1 {e1px:.5f} level {int(lv['px_e8'])/1e8:.5f} | stop trig {stop1:.5f} fill {int(sf[0]['px_e8'])/1e8:.5f} | prev tick {prev_px:.5f} -> first >=trigger {p[trigtick]:.5f} (jump {jump:+.2f}%) | max in 10ms {hi10:.5f} ({(hi10/stop1-1)*100:+.2f}% vs trigger) | back below stop level after {ret_stop}s | back below entry {ret_entry}s | in line: {(sym, (dt.datetime.fromtimestamp((t0+int(tr['entry_ms']))/1000,dt.timezone.utc)).strftime('%Y-%m-%d')) in line}")
