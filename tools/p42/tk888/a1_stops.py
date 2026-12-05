"""TK-888 step 1: every K0 stop (the base before night / K5): lots filled, trigger vs fill price, slippage beyond the 2.5 % trigger, money split rule / slippage / fees. Source /data/tk861/b25 (= c0, byte-equal)."""
import csv, sys, collections
sys.path.insert(0,'/data/tk888/code')
W=[("m01","2025-12-12"),("m02","2026-01-12"),("m03","2026-02-09"),("m04","2026-03-12"),("m05","2026-04-11"),("m06","2026-05-12"),("wa","2026-06-17"),("wb","2026-07-25"),("wc","2026-09-01"),("n1","2026-10-25")]
import datetime as dt
line={}
for r in csv.DictReader(open('/data/tk888/line.csv')):
    line[(r['w'],r['sym'],int(r['sig_ms']))]=r
out=[]
for w,t0 in W:
    base=f'/data/tk861/b25/hist/{w}/b25'
    T0=int(dt.datetime.fromisoformat(t0).replace(tzinfo=dt.timezone.utc).timestamp()*1000)
    tr={(r['sym'],int(r['sig_ms'])):r for r in csv.DictReader(open(f'{base}/short-trades.csv'))}
    lots={(r['sym'],int(r['sig_ms'])):r for r in csv.DictReader(open(f'{base}/short-lots.csv'))}
    od=collections.defaultdict(list)
    for r in csv.DictReader(open(f'{base}/short-orders.csv')):
        od[(r['sym'],int(r['sig_ms']))].append(r)
    for k,r in tr.items():
        if r['kind']!='stop': continue
        o=od[k]; L=lots.get(k)
        fills=[x for x in o if x['role']=='stop' and x['event']=='fill']
        places=[x for x in o if x['role']=='stop' and x['event']=='place']
        e1=[x for x in o if x['role']=='e1' and x['event']=='fill']
        e2=[x for x in o if x['role']=='e2' and x['event']=='fill']
        nl=len(fills)
        slips=[]
        for f in fills:
            p=[x for x in places if x['lot']==f['lot']][0]
            slips.append((int(f['px_e8'])-int(p['px_e8']))/int(p['px_e8'])*100)
        net=float(r['net'])*5; gross=float(r['gross'])*5; fees=float(r['fees'])*5
        inl=(w,k[0],k[1]) in line
        out.append((w,k[0],T0+int(r['entry_ms']),nl,net,gross,fees,slips,inl,T0+int(fills[0]['aux_ms']) if fills else 0, (int(fills[0]['ms'])-int(r['entry_ms'])) if fills else 0, T0+k[1], int(e2[0]['ms'])-int(r['entry_ms']) if e2 else -1))
out.sort(key=lambda x:x[4])
print('w sym entry_GMT+4 lots net gross fees slip_pct(list) in_line dur_s lot2_delay_s')
for w,s,ent,nl,net,gross,fees,sl,inl,tr,dur,sig,d2 in out:
    e=(dt.datetime.fromtimestamp(ent/1000,dt.timezone.utc)+dt.timedelta(hours=4)).strftime('%m-%d %H:%M')
    print(w,s,e,nl,f'{net:.1f}',f'{gross:.1f}',f'{fees:.2f}',','.join(f'{x:.2f}' for x in sl),'LINE' if inl else '-',f'{dur/1000:.0f}',f'{d2/1000:.0f}')
print('n stops',len(out),'sum',sum(x[4] for x in out))
import statistics
two=[x for x in out if x[3]==2]; one=[x for x in out if x[3]==1]
print('2-lot',len(two),sum(x[4] for x in two),'1-lot',len(one),sum(x[4] for x in one))
print('mean slip % all lots',statistics.mean(s for x in out for s in x[7]),'max',max(s for x in out for s in x[7]))
