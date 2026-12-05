"""TK-888 shared: load the line, equity stats (method of t60_report.stats: equity by exit time; new high on an exit), halves A1 / A2."""
import csv, datetime as dt
import numpy as np
D=86400000
def ms(d): return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp()*1000)
START=ms('2026-01-01'); END=ms('2026-12-04')+D
A1=(ms('2026-01-01'),ms('2026-06-30')+D); A2=(ms('2026-07-01'),ms('2026-11-24')+D)
def fdate(t,tz=4):
    return (dt.datetime.fromtimestamp(t/1000,dt.timezone.utc)+dt.timedelta(hours=tz)).strftime('%d.%m')
def load(path='/data/tk888/line.csv'):
    rows=[]
    for r in csv.DictReader(open(path)):
        r['pnl']=float(r['pnl_line']); r['ext']=int(r['ext_ms']); r['ent']=int(r['ent_ms']); r['sig']=int(r['sig_ms'])
        r['day']=dt.datetime.fromtimestamp(r['ent']/1000,dt.timezone.utc).strftime('%Y-%m-%d')
        rows.append(r)
    return rows
def stats(rows,start=START,end=END):
    """days between new highs (max, mean, p90), dd $, sharpe, totals by kind"""
    rows=sorted(rows,key=lambda r:r['ext']); n_days=(end-start)//D
    day=np.zeros(n_days)
    for r in rows:
        k=(r['ent']-start)//D if False else (ms(r['day'])-start)//D
        if 0<=k<n_days: day[k]+=r['pnl']
    sd=day.std(ddof=1); sh=day.mean()/sd*np.sqrt(365) if sd>0 else float('nan')
    cum=peak=dd=0.0; last=start; gaps=[]; gdates=[]
    for r in rows:
        cum+=r['pnl']
        if cum>peak:
            gaps.append(r['ext']-last); gdates.append((last,r['ext'])); peak=cum; last=r['ext']
        dd=max(dd,peak-cum)
    gaps.append(end-last); gdates.append((last,end))
    g=np.array(gaps)/D; i=int(np.argmax(g))
    st=[r for r in rows if r['kind']=='stop']; wins=[r for r in rows if r['pnl']>0]; los=[r for r in rows if r['pnl']<=0 and r['kind']!='stop']
    return dict(n=len(rows),tot=sum(r['pnl'] for r in rows),sharpe=sh,dd=dd,gmax=g.max(),gmean=g.mean(),gp90=float(np.percentile(g,90)),gwin=(fdate(gdates[i][0]),fdate(gdates[i][1])),
                ns=len(st),ss=sum(r['pnl'] for r in st),nw=len(wins),aw=np.mean([r['pnl'] for r in wins]) if wins else 0,nl=len(los),al=np.mean([r['pnl'] for r in los]) if los else 0,
                gaps=g)
def half(rows,h):
    a,b=A1 if h=='A1' else A2
    return [r for r in rows if a<=ms(r['day'])<b]
def fmt(s):
    return (f"n {s['n']} Σ {s['tot']:+.1f} Sh {s['sharpe']:.2f} dd {s['dd']:.1f} gap max {s['gmax']:.1f} ({s['gwin'][0]}–{s['gwin'][1]}) mean {s['gmean']:.1f} p90 {s['gp90']:.0f} | "
            f"wins {s['nw']}·{s['aw']:+.2f} losses {s['nl']}·{s['al']:+.2f} stops {s['ns']}·{s['ss']:+.1f}")
