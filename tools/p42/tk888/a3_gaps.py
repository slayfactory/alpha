"""TK-888 step 3: every new-high gap of the line (>= MIN days): dates, trades, stops, non-stop $/trade, win rate; vs the rest of the year. Method of t60_report.stats (equity by exit time, high updated on a trade exit)."""
import csv, sys, datetime as dt
import numpy as np
MIN=float(sys.argv[1]) if len(sys.argv)>1 else 14
col=sys.argv[2] if len(sys.argv)>2 else 'pnl_line'
rows=[]
for r in csv.DictReader(open('/data/tk888/line.csv')):
    r['pnl']=float(r[col]); r['ext']=int(r['ext_ms']); r['ent']=int(r['ent_ms']); rows.append(r)
rows.sort(key=lambda r:r['ext'])
D=86400000
def ms(d): return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp()*1000)
def f(t,tz=4): return (dt.datetime.fromtimestamp(t/1000,dt.timezone.utc)+dt.timedelta(hours=tz)).strftime('%d.%m %H:%M')
START=ms('2026-01-01'); END=ms('2026-12-04')+D
cum=peak=0.0; last=START; gaps=[]; idx_last=-1
for i,r in enumerate(rows):
    cum+=r['pnl']
    if cum>peak:
        gaps.append((last,r['ext'],idx_last+1,i)); peak=cum; last=r['ext']; idx_last=i
gaps.append((last,END,idx_last+1,len(rows)-1))
def summ(rs):
    if not rs: return 'n 0'
    st=[x for x in rs if x['kind']=='stop']; ns=[x for x in rs if x['kind']!='stop']
    w=[x for x in rs if x['pnl']>0]
    return (f"n {len(rs)} Σ {sum(x['pnl'] for x in rs):+.1f} | stops {len(st)}·{sum(x['pnl'] for x in st):+.1f} | non-stop {len(ns)}·{sum(x['pnl'] for x in ns)/max(1,len(ns)):+.2f}/tr | win {len(w)/len(rs)*100:.0f}% avg win {np.mean([x['pnl'] for x in w]) if w else 0:+.2f} avg loss(non-stop) {np.mean([x['pnl'] for x in ns if x['pnl']<=0]) if any(x['pnl']<=0 for x in ns) else 0:+.2f}")
allr=rows
print('line', summ(rows), ' trades/day', len(rows)/((END-START)/D))
print('highs',len(gaps)-1,'max gap',max((g[1]-g[0])/D for g in gaps))
big=[g for g in gaps if (g[1]-g[0])/D>=MIN]
incl=set()
for g in big:
    a,b,i0,i1=g
    rs=[x for x in rows if a<x['ext']<=b] if b!=END else [x for x in rows if a<x['ext']]
    days=(b-a)/D
    incl|={id(x) for x in rs}
    ent_rs=[x for x in rows if a<x['ext']<=b]
    print(f"\nGAP {f(a)} -> {f(b) if b!=END else 'open to 04.12'}  {days:.1f} d  trades/day {len(rs)/days:.2f}")
    print('  ',summ(rs))
    # trades by gross sum of wins vs losses
    print('   stops:',', '.join(f"{x['sym'][:-4]} {f(x['ext'],4)[:5]} {x['pnl']:+.0f}" for x in rs if x['kind']=='stop'))
rest=[x for x in rows if id(x) not in incl]
tot_days=sum((g[1]-g[0])/D for g in big)
print('\nIN big gaps total',round(tot_days,1),'d:',summ([x for x in rows if id(x) in incl]), ' trades/day',round(len([x for x in rows if id(x) in incl])/tot_days,2))
print('REST', summ(rest), ' trades/day', round(len(rest)/((END-START)/D-tot_days),2))
print('\nall gaps (days):', ' '.join(f"{(g[1]-g[0])/D:.0f}" for g in gaps))
