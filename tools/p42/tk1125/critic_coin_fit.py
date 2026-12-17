#!/usr/bin/env python3
"""TK-1125: the turbo-critic's reading of the per-coin fit (record `docs/research/reviews/tk1125-turbo-critic-2026-12-17.md`, section «Reading of the per-coin fit»).

A read-only count on the stored tables of `coin_fit.py` (no tape, no new fills): `kb/task/TK-1125/data/coin-fit/bursts-traded.csv`, `controls.csv` and `kb/task/TK-1125/data/setups/events.csv`.
Pure python (no numpy / pandas). Window level: one row = one traded burst window of the fit; the class is the ACTUAL class of the window's burst (ex post), the selector columns are known before the decision D:
  gap_h  hours from the last event of the coin's previous burst known at D (last event + 20 min <= D) to D;  n24 / n7d  the count of such bursts in the last 24 h / 7 d;
  rank / natr  the cross-section rank of the 3-h NATR and the NATR before the candle of the burst's first event (known before the wick, not at D);  crowd  other coins with a first event in the 60 min before;
  shA  the A share of the coin's earlier classified bursts;  scb  the best earlier-8-window sum of the 4 selectable variants.
Vessels at the window level (ours): won = fit $ > 0, small minus = -50 $ .. 0, tail = below -50 $ (10 % of one 500 $ position).
Every cut printed here was looked at AFTER the money (found after the look); section A .. F of the output.

  python tools/p42/tk1125/critic_coin_fit.py kb/task/TK-1125/data > kb/task/TK-1125/data/coin-fit/critic-reading.txt
"""
import csv, sys, math, collections, bisect
R = sys.argv[1]
def f(x):
    try: return float(x)
    except: return float('nan')
B = [ {k:(v if k in('sym','date') else f(v)) for k,v in r.items()} for r in csv.DictReader(open(R+'/coin-fit/bursts-traded.csv', encoding='utf-8')) ]
E = list(csv.DictReader(open(R+'/setups/events.csv', encoding='utf-8')))
CN = {0:'A',1:'B',2:'C'}
def cl(b): return CN.get(b['cls'], '?') if b['cls']==b['cls'] else '?'
# unclassified rows
q=[b for b in B if cl(b)=='?']
print('? rows', len(q), 'depth_sig nan', sum(1 for b in q if b['depth_sig']!=b['depth_sig']), 'side+1', sum(1 for b in q if b['side']==1), 'coins', len({b['sym'] for b in q}))
# events -> bursts
eb = collections.defaultdict(list)
for e in E:
    if e['tx_ms'] in ('', 'nan'): continue
    eb[(e['sym'], e['burst'])].append(e)
bur = {}   # (sym, round t_first) -> dict
allb = collections.defaultdict(list)  # sym -> [(t_first,t_last)]
for (sym, bid), ev in eb.items():
    ev.sort(key=lambda e: float(e['tx_ms']))
    tf, tl = float(ev[0]['tx_ms']), float(ev[-1]['tx_ms'])
    bur[(sym, round(tf))] = dict(rank=f(ev[0]['rank']), natr=f(ev[0]['natr_pct']), z=f(ev[0]['z']), n=len(ev), tl=tl)
    allb[sym].append((tf, tl))
for s in allb: allb[s].sort()
allt = sorted((tf, s) for s in allb for tf, tl in allb[s])
miss=0
for b in B:
    m = bur.get((b['sym'], round(b['t_first'])))
    if m is None: miss+=1; b['rank']=float('nan'); b['natr']=float('nan'); 
    else: b['rank']=m['rank']; b['natr']=m['natr']
    D=b['D']
    prev=[tl for tf,tl in allb.get(b['sym'],[]) if tl + 1_200_000 <= D]
    b['gap_h']=(D-max(prev))/3.6e6 if prev else float('inf')
    b['n24']=sum(1 for tl in prev if D-tl<=24*3.6e6)
    b['n7d']=sum(1 for tl in prev if D-tl<=7*24*3.6e6)
    # crowd: other coins with a first event in the 60 min before this burst's first event
    lo=bisect.bisect_left(allt,(b['t_first']-3.6e6,'')); hi=bisect.bisect_left(allt,(b['t_first'],''))
    b['crowd']=len({s for t,s in allt[lo:hi] if s!=b['sym']})
    tot=b['nA']+b['nB']+b['nC']
    b['shA']=b['nA']/tot if tot else float('nan')
    b['scb']=max(b['sc%d'%v] for v in range(4))
print('join miss', miss)
print('=== A. the fit by the actual class of the window burst, vessels, sides, time-outs')
print('rows', len(B), 'coins', len({b['sym'] for b in B}), 'fit', round(sum(b['fit_usd'] for b in B)), 'fills', sum(b['fit_nf'] for b in B))
def line(name, rows, key='fit_usd'):
    n=len(rows); tr=[r for r in rows if r['fit']>=0]
    s=sum(r[key] for r in rows)
    return f"{name:28s} n {n:5d} traded {len(tr):5d} $ {s:9.0f}"
print('--- A. fit by ACTUAL class of the window burst (window-level)')
for c in 'ABC?':
    rows=[b for b in B if cl(b)==c]; tr=[r for r in rows if r['fit']>=0]
    won=[r for r in tr if r['fit_usd']>0]; sm=[r for r in tr if -50<=r['fit_usd']<=0]; tl=[r for r in tr if r['fit_usd']<-50]
    print(c, 'bursts',len(rows),'traded',len(tr),'fit$',round(sum(r['fit_usd'] for r in rows)),'bs$',round(sum(r['fit_bs'] for r in rows)),'other$',round(sum(r['fit_usd']-r['fit_bs'] for r in rows)),
          'fills',int(sum(r['fit_nf'] for r in rows)),'TO',int(sum(r['fit_to'] for r in rows)),
          '| won',len(won),round(sum(r['fit_usd'] for r in won)),'small',len(sm),round(sum(r['fit_usd'] for r in sm)),'tail',len(tl),round(sum(r['fit_usd'] for r in tl)))
print('--- forced variants by actual class (window-level, both sides / burst side)')
for c in 'ABC?':
    rows=[b for b in B if cl(b)==c]
    print(c, len(rows), ' '.join(f"v{v}:{sum(r['usd%d'%v] for r in rows):.0f}/{sum(r['bs%d'%v] for r in rows):.0f}" for v in range(6)))
print('all', ' '.join(f"v{v}:{sum(r['usd%d'%v] for r in B):.0f}/{sum(r['bs%d'%v] for r in B):.0f} L{sum(r['L%d'%v] for r in B):.0f} S{sum(r['S%d'%v] for r in B):.0f} TO{sum(r['to%d'%v] for r in B):.0f} nf{sum(r['nf%d'%v] for r in B):.0f}" for v in range(6)))
# fit long/short by class
print('--- fit long / short by class')
for c in 'ABC?':
    rows=[b for b in B if cl(b)==c and b['fit']>=0]
    L=sum(r['L%d'%int(r['fit'])] for r in rows); S=sum(r['S%d'%int(r['fit'])] for r in rows)
    print(c, 'L',round(L),'S',round(S))
for sd in (1,-1):
    rows=[b for b in B if b['side']==sd and b['fit']>=0]
    L=sum(r['L%d'%int(r['fit'])] for r in rows); S=sum(r['S%d'%int(r['fit'])] for r in rows)
    print('burst side',sd,'n',len(rows),'L',round(L),'S',round(S),'bs',round(sum(r['fit_bs'] for r in rows)))
# tails concentration
tr=sorted([b for b in B if b['fit']>=0], key=lambda r:r['fit_usd'])
print('worst 10 windows', round(sum(r['fit_usd'] for r in tr[:10])), [ (r['sym'],r['date'][:10],cl(r),round(r['fit_usd'])) for r in tr[:10]])
print('worst 50', round(sum(r['fit_usd'] for r in tr[:50])), 'by class', collections.Counter(cl(r) for r in tr[:50]))
print('best 10', round(sum(r['fit_usd'] for r in tr[-10:])), [ (r['sym'],r['date'][:10],cl(r),round(r['fit_usd'])) for r in tr[-10:]])
neg=[r for r in tr if r['fit_usd']<0]; pos=[r for r in tr if r['fit_usd']>0]
print('windows neg',len(neg),round(sum(r['fit_usd'] for r in neg)),'pos',len(pos),round(sum(r['fit_usd'] for r in pos)))
# window-level: windows with zero timeouts vs with
z=[r for r in tr if r['fit_to']==0]; nz=[r for r in tr if r['fit_to']>0]
print('windows no timeouts',len(z),round(sum(r['fit_usd'] for r in z)),'with timeouts',len(nz),round(sum(r['fit_usd'] for r in nz)), 'by class', {c:(sum(1 for r in nz if cl(r)==c), round(sum(r['fit_usd'] for r in nz if cl(r)==c))) for c in 'ABC?'})
print('=== B. lever 1: the selector known before the decision (every cut found after the look)')
def row(name, rows):
    if not rows: print(f"{name:34s} n 0"); return
    coins=collections.defaultdict(float); c0=collections.defaultdict(float)
    for r in rows: coins[r['sym']]+=r['fit_usd']; c0[r['sym']]+=r['usd0']
    up=sum(1 for v in coins.values() if v>0); dn=sum(1 for v in coins.values() if v<0)
    fit=sum(coins.values()); v0=sum(c0.values()); v1=sum(r['usd1'] for r in rows); bs0=sum(r['bs0'] for r in rows)
    top3=sum(sorted(c0.values())[-3:])
    mon=collections.defaultdict(float)
    for r in rows: mon[r['date'][:7]]+=r['usd0']
    mp=sum(1 for v in mon.values() if v>0)
    cls=collections.Counter(cl(r) for r in rows)
    print(f"{name:34s} n {len(rows):4d} coins {len(coins):3d} fit {fit:8.0f} up/dn {up}/{dn} | v0 {v0:8.0f} v0bs {bs0:7.0f} v1 {v1:8.0f} top3 {top3:7.0f} mon+ {mp}/{len(mon)} | A{cls['A']} B{cls['B']} C{cls['C']} ?{cls['?']}")
print('--- lever 1: selector tightness, ex ante columns')
row('all', B)
for th in (0.9,0.95,0.98,0.99,0.995):
    row(f'NATR rank >= {th}', [b for b in B if b['rank']>=th])
import statistics
nat=sorted(b['natr'] for b in B if b['natr']==b['natr'])
for qn in (0.5,0.75,0.9):
    th=nat[int(qn*len(nat))]
    row(f'natr_pct >= {th:.2f} (q{qn})', [b for b in B if b['natr']>=th])
for th in (5,10,20,40):
    row(f'n_known >= {th}', [b for b in B if b['n_known']>=th])
for th in (6,24,72,168):
    row(f'prev burst <= {th} h', [b for b in B if b['gap_h']<=th])
row('prev burst > 168 h', [b for b in B if b['gap_h']>168])
for th in (1,2,3,5):
    row(f'>= {th} bursts in last 24 h', [b for b in B if b['n24']>=th])
for th in (3,5,10):
    row(f'>= {th} bursts in last 7 d', [b for b in B if b['n7d']>=th])
for th in (0,1,3):
    row(f'crowd == {th}' if th<3 else 'crowd >= 3', [b for b in B if (b['crowd']==th if th<3 else b['crowd']>=3)])
for th in (0.3,0.5):
    row(f'earlier A share >= {th}', [b for b in B if b['shA']>=th])
for th in (0,100,300,600):
    row(f'best earlier-8 sum > {th}', [b for b in B if b['scb']>th])
# combos: hot coin now
row('>=2 in 24h & rank>=.98', [b for b in B if b['n24']>=2 and b['rank']>=0.98])
row('>=3 in 24h & crowd<=1', [b for b in B if b['n24']>=3 and b['crowd']<=1])
# in-the-moment class repeat: previous traded burst of same coin
print('--- class repeat by gap (consecutive traded bursts of one coin, both classified)')
bys=collections.defaultdict(list)
for b in B: bys[b['sym']].append(b)
st=collections.defaultdict(lambda:[0,0])
for s,rows in bys.items():
    rows.sort(key=lambda r:r['t_first'])
    for a,b in zip(rows,rows[1:]):
        if cl(a)=='?' or cl(b)=='?': continue
        g=(b['t_first']-a['t_first'])/3.6e6
        gb='<=6h' if g<=6 else '<=24h' if g<=24 else '<=7d' if g<=168 else '>7d'
        k=(gb, cl(a))
        st[k][0]+=1; st[k][1]+= (cl(b)=='A')
        k2=(gb,'B->B' if cl(a)=='B' else 'x->B'); st[k2][0]+=1; st[k2][1]+=(cl(b)=='B')
for k in sorted(st): print(k, st[k][0], f"{st[k][1]/st[k][0]:.3f}")
print('=== C. the recency and top-20 rows opened: class, vessel, month, concentration')
ebf={}
for (sym,bid),ev in eb.items():
    ebf[(sym, round(float(ev[0]['tx_ms'])))]=f(ev[0]['q60'])
for b in B: b['q60']=ebf.get((b['sym'],round(b['t_first'])),float('nan'))
qs=sorted(b['q60'] for b in B if b['q60']==b['q60'])
print('q60 quantiles', [round(qs[int(p*len(qs))]) for p in (0.01,0.05,0.25,0.5,0.75,0.95)], 'q60*24<1M:', sum(1 for x in qs if x*24<1e6), 'q60<1M', sum(1 for x in qs if x<1e6))
def full(name, rows):
    coins=collections.defaultdict(float); mon=collections.defaultdict(float)
    for r in rows: coins[r['sym']]+=r['fit_usd']; mon[r['date'][:7]]+=r['fit_usd']
    fit=sum(coins.values()); sv=sorted(coins.values()); top3=sum(sv[-3:]); bot3=sum(sv[:3])
    up=sum(1 for v in sv if v>0); dn=sum(1 for v in sv if v<0)
    tr=sorted([r['fit_usd'] for r in rows if r['fit']>=0])
    best_m=max(mon.items(), key=lambda kv:kv[1]); 
    lastq=sum(v for k,v in mon.items() if k>='2026-09')
    cls={c:round(sum(r['fit_usd'] for r in rows if cl(r)==c)) for c in 'ABC?'}
    tails=[x for x in tr if x<-50]; won=[x for x in tr if x>0]; sm=[x for x in tr if -50<=x<=0]
    L=sum(r['L%d'%int(r['fit'])] for r in rows if r['fit']>=0); S=sum(r['S%d'%int(r['fit'])] for r in rows if r['fit']>=0)
    print(f"{name:26s} n {len(rows):4d} tr {len(tr):4d} coins {len(coins):3d} fit {fit:7.0f} up/dn {up}/{dn} top3 {top3:6.0f} bot3 {bot3:6.0f} top10w {sum(tr[-10:]):5.0f} mon+ {sum(1 for v in mon.values() if v>0)}/{len(mon)} best {best_m[0]} {best_m[1]:.0f} lastQ {lastq:.0f} | cls {cls} | won {len(won)} {sum(won):.0f} small {len(sm)} {sum(sm):.0f} tail {len(tails)} {sum(tails):.0f} | L {L:.0f} S {S:.0f} fills {sum(r['fit_nf'] for r in rows):.0f}")
    return mon
full('all', B)
for nm, fn in (('gap<=6h', lambda b:b['gap_h']<=6), ('gap<=24h', lambda b:b['gap_h']<=24), ('gap 24-72h', lambda b:24<b['gap_h']<=72), ('gap<=72h', lambda b:b['gap_h']<=72), ('gap 72-168h', lambda b:72<b['gap_h']<=168), ('gap 168-720h', lambda b:168<b['gap_h']<=720), ('gap>720h', lambda b:b['gap_h']>720),
               ('rank>=.966 (top20 of 592)', lambda b:b['rank']>=0.966), ('rank<.966', lambda b:b['rank']<0.966), ('rank>=.966 & gap<=72h', lambda b:b['rank']>=0.966 and b['gap_h']<=72), ('rank>=.966 & gap>72h', lambda b:b['rank']>=0.966 and b['gap_h']>72),
               ('rank<.966 & gap<=72h', lambda b:b['rank']<0.966 and b['gap_h']<=72), ('gap<=72h & crowd==0', lambda b:b['gap_h']<=72 and b['crowd']==0), ('gap>168h & crowd==0', lambda b:b['gap_h']>168 and b['crowd']==0), ('gap>168h & crowd>=1', lambda b:b['gap_h']>168 and b['crowd']>=1)):
    m=full(nm, [b for b in B if fn(b)])
    if nm in ('gap<=72h','gap>720h','gap 168-720h'): print('    months', {k:round(v) for k,v in sorted(m.items())})
# stood-aside windows in hot group: forced
hot=[b for b in B if b['gap_h']<=72]
print('hot: stood aside', sum(1 for b in hot if b['fit']<0), 'forced$', round(sum(b['forced_usd'] for b in hot)), 'v4 shared', round(sum(b['usd4'] for b in hot)), 'cr', round(sum(b['cr_usd'] for b in hot)))
cold=[b for b in B if b['gap_h']>168]
print('cold: stood aside', sum(1 for b in cold if b['fit']<0), 'forced$', round(sum(b['forced_usd'] for b in cold)), 'v4 shared', round(sum(b['usd4'] for b in cold)))
# coins per day in hot set: how many coins at a time
days=collections.defaultdict(set)
for b in hot: days[b['date'][:10]].add(b['sym'])
cnt=sorted(len(v) for v in days.values())
print('hot: days', len(days), 'coins/day median', cnt[len(cnt)//2], 'p90', cnt[int(.9*len(cnt))], 'max', cnt[-1])
days=collections.defaultdict(set)
for b in B: days[b['date'][:10]].add(b['sym'])
cnt=sorted(len(v) for v in days.values())
print('all: days', len(days), 'coins/day median', cnt[len(cnt)//2], 'p90', cnt[int(.9*len(cnt))], 'max', cnt[-1])
print('=== D. case by case: the worst 30 and best 15 traded windows; the stood-aside; levers by the windows they change')
import datetime as dt
VN=('rest f1','rest f.5','virt f1','virt f.5')
def g4(ms): return (dt.datetime(1970,1,1)+dt.timedelta(milliseconds=ms)+dt.timedelta(hours=4)).strftime('%d.%m.%Y %H:%M')
def case(r):
    v=int(r['fit']); oth=r['fit_usd']-r['fit_bs']
    gap = '>30d' if r['gap_h']>720 else f"{r['gap_h']:.0f}h"
    return f"| {r['sym'][:-4]} | {g4(r['t_first'])} | {'down' if r['side']==1 else 'up'} | {r['depth_pct']:.1f} | {cl(r)} | {CN.get(r['pred'],'?')} | {gap} | {r['rank']:.3f} | {VN[v] if v>=0 else 'aside'} | {r['fit_nf']:.0f} | {r['fit_to']:.0f} | {r['fit_bs']:.0f} | {oth:.0f} | {r['fit_usd']:.0f} | r60 {r['r60']:.2f} |"
tr=sorted([b for b in B if b['fit']>=0], key=lambda r:r['fit_usd'])
print('WORST 30'); [print(case(r)) for r in tr[:30]]
print('BEST 15'); [print(case(r)) for r in tr[-15:][::-1]]
# aside windows that would have lost/won most under forced
asd=sorted([b for b in B if b['fit']<0], key=lambda r:r['forced_usd'])
print('ASIDE worst forced 8'); [print(r['sym'], g4(r['t_first']), cl(r), f"gap {r['gap_h']:.0f}h", round(r['forced_usd']), round(r['usd0'])) for r in asd[:8]]
print('ASIDE best forced 8'); [print(r['sym'], g4(r['t_first']), cl(r), f"gap {r['gap_h']:.0f}h", round(r['forced_usd']), round(r['usd0'])) for r in asd[-8:]]
print('aside sum forced', round(sum(r['forced_usd'] for r in asd)), 'n', len(asd), 'aside v0', round(sum(r['usd0'] for r in asd)))
# counts for levers by bursts changed
T=[b for b in B if b['fit']>=0]
def cnt(name, rows): print(f"{name}: windows {len(rows)} coins {len({r['sym'] for r in rows})} fit$ {sum(r['fit_usd'] for r in rows):.0f} tails {sum(1 for r in rows if r['fit_usd']<-50)} wins {sum(1 for r in rows if r['fit_usd']>0)}")
cnt('traded, gap>72h', [r for r in T if r['gap_h']>72])
cnt('traded, gap<=72h', [r for r in T if r['gap_h']<=72])
cnt('traded B', [r for r in T if cl(r)=='B'])
cnt('traded B gap<=72h', [r for r in T if cl(r)=='B' and r['gap_h']<=72])
cnt('traded ?', [r for r in T if cl(r)=='?'])
cnt('traded other-side loss < -50', [r for r in T if r['fit_usd']-r['fit_bs']<-50])
cnt('traded burst-side loss < -50', [r for r in T if r['fit_bs']<-50])
cnt('tails', [r for r in T if r['fit_usd']<-50])
tails=[r for r in T if r['fit_usd']<-50]
cnt('tails gap>72h', [r for r in tails if r['gap_h']>72])
cnt('tails: other side carries > half', [r for r in tails if (r['fit_usd']-r['fit_bs']) < 0.5*r['fit_usd']])
cnt('tails: burst side carries > half', [r for r in tails if r['fit_bs'] < 0.5*r['fit_usd']])
cnt('tails with 0 timeouts', [r for r in tails if r['fit_to']==0])
for c in 'ABC?':
    tt=[r for r in tails if cl(r)==c]
    print(' tails', c, len(tt), 'burst-side$', round(sum(r['fit_bs'] for r in tt)), 'other$', round(sum(r['fit_usd']-r['fit_bs'] for r in tt)), 'gap>72h', sum(1 for r in tt if r['gap_h']>72), 'virt', sum(1 for r in tt if r['fit']>=2))
# C tails: r60 (how far back at 60 s) distribution
ct=[r for r in tails if cl(r)=='C']
print('C tails r60<0.5:', sum(1 for r in ct if r['r60']<0.5), 'of', len(ct), ' t_half>60s:', sum(1 for r in ct if not (r['t_half']<=60)))
cw=[r for r in T if cl(r)=='C' and r['fit_usd']>0]
print('C wins r60<0.5:', sum(1 for r in cw if r['r60']<0.5), 'of', len(cw))
# same-day story of worst coins
for s in ('PLAYUSDT','BUSDT','BTRUSDT','AGTUSDT','HUSDT','MITOUSDT'):
    rows=sorted([b for b in B if b['sym']==s], key=lambda r:r['t_first'])
    tt=[r for r in rows if r['fit']>=0]
    print(s, 'bursts', len(rows), 'traded', len(tt), 'fit', round(sum(r['fit_usd'] for r in rows)), '| gap<=72h:', len([r for r in tt if r['gap_h']<=72]), round(sum(r['fit_usd'] for r in tt if r['gap_h']<=72)), '| gap>72h:', len([r for r in tt if r['gap_h']>72]), round(sum(r['fit_usd'] for r in tt if r['gap_h']>72)), '| worst3', [(g4(r['t_first'])[:10], cl(r), round(r['fit_usd'])) for r in sorted(tt, key=lambda r:r['fit_usd'])[:3]])
print('=== E. days, coins hot against cold, the controls by recency, the exposure of a hot-coin rule')
def g4(ms): return (dt.datetime(1970,1,1)+dt.timedelta(milliseconds=ms)+dt.timedelta(hours=4))
for b in B: b['d4']=g4(b['t_first']).strftime('%d.%m.%Y')
day=collections.defaultdict(list)
for b in B: day[b['d4']].append(b)
top=sorted(day.items(), key=lambda kv:-sum(r['fit_usd'] for r in kv[1]))
print('best days:', [(d, len(v), len({r['sym'] for r in v}), round(sum(r['fit_usd'] for r in v)), round(sum(r['fit_usd'] for r in v if r['gap_h']<=72))) for d,v in top[:6]])
print('worst days:', [(d, len(v), len({r['sym'] for r in v}), round(sum(r['fit_usd'] for r in v)), round(sum(r['fit_usd'] for r in v if r['gap_h']<=72))) for d,v in top[-6:]])
hot=[b for b in B if b['gap_h']<=72]
hd=collections.defaultdict(float)
for b in hot: hd[b['d4']]+=b['fit_usd']
sv=sorted(hd.values())
print('hot: days', len(hd), 'positive', sum(1 for v in sv if v>0), 'negative', sum(1 for v in sv if v<0), 'best3 days', round(sum(sv[-3:])), 'worst3', round(sum(sv[:3])), 'total', round(sum(sv)))
cold=[b for b in B if b['gap_h']>72]
cd=collections.defaultdict(float)
for b in cold: cd[b['d4']]+=b['fit_usd']
sv=sorted(cd.values())
print('cold: days', len(cd), 'positive', sum(1 for v in sv if v>0), 'negative', sum(1 for v in sv if v<0), 'best3 days', round(sum(sv[-3:])), 'worst3', round(sum(sv[:3])), 'total', round(sum(sv)))
# coins: hot vs cold per coin
hc=collections.defaultdict(float); cc=collections.defaultdict(float)
for b in hot: hc[b['sym']]+=b['fit_usd']
for b in cold: cc[b['sym']]+=b['fit_usd']
both=[s for s in hc if s in cc and (hc[s]!=0 or cc[s]!=0)]
print('coins with both: ', len(both), 'hot>cold on', sum(1 for s in both if hc[s]>cc[s]), 'hot<cold', sum(1 for s in both if hc[s]<cc[s]))
# controls by gap
C = [ {k:(v if k in('sym','date') else f(v)) for k,v in r.items()} for r in csv.DictReader(open(R+'/coin-fit/controls.csv', encoding='utf-8')) ]
for c in C:
    D=c['D']; prev=[tl for tf,tl in allb.get(c['sym'],[]) if tl + 1_200_000 <= D]
    c['gap_h']=(D-max(prev))/3.6e6 if prev else float('inf')
def crow(name, rows):
    tr=[r for r in rows if r['fit']>=0]
    print(f"controls {name}: windows {len(rows)} traded {len(tr)} fit$ {sum(r['fit_usd'] for r in rows):.0f} fills {sum(r['fit_nf'] for r in rows):.0f} v0$ {sum(r['usd0'] for r in rows):.0f} v0 fills {sum(r['nf0'] for r in rows):.0f} tails {sum(1 for r in tr if r['fit_usd']<-50)} worst {min([r['fit_usd'] for r in rows] or [0]):.0f}")
crow('all', C); crow('gap<=24h', [c for c in C if c['gap_h']<=24]); crow('gap<=72h', [c for c in C if c['gap_h']<=72]); crow('gap 72-168h', [c for c in C if 72<c['gap_h']<=168]); crow('gap>168h', [c for c in C if c['gap_h']>168])
# how often does a burst follow within 72h (clustering) among all catalogued bursts
n=0; k24=0; k72=0
for s,l in allb.items():
    for i,(tf,tl) in enumerate(l[:-1]):
        n+=1; g=(l[i+1][0]-tl)/3.6e6; k24+= g<=24; k72+= g<=72
print('catalogue bursts with a next one', n, 'next within 24h', k24, 'within 72h', k72, 'total bursts', sum(len(l) for l in allb.values()))
# hot hours exposure: union of 72 h after each burst per coin, in coin-hours
tot=0
for s,l in allb.items():
    end=-1
    for tf,tl in l:
        a=tl; b=tl+72*3.6e6
        if a>end: tot+=b-a
        elif b>end: tot+=b-end
        end=max(end,b)
print('union of 72 h after every catalogued burst: coin-hours', round(tot/3.6e6), ' 24h:', end=' ')
tot=0
for s,l in allb.items():
    end=-1
    for tf,tl in l:
        a=tl; b=tl+24*3.6e6
        if a>end: tot+=b-a
        elif b>end: tot+=b-end
        end=max(end,b)
print(round(tot/3.6e6))
print('=== F. the chosen mode (resting / virtual) and the 25 % turn by class')
T=[b for b in B if b['fit']>=0]
for nm,fn in (('resting chosen',lambda r:r['fit']<2),('virtual chosen',lambda r:r['fit']>=2)):
    rows=[r for r in T if fn(r)]
    print(nm, len(rows), 'coins', len({r['sym'] for r in rows}), 'fit$', round(sum(r['fit_usd'] for r in rows)), 'tails', sum(1 for r in rows if r['fit_usd']<-50), round(sum(r['fit_usd'] for r in rows if r['fit_usd']<-50)), 'wins', sum(1 for r in rows if r['fit_usd']>0), round(sum(r['fit_usd'] for r in rows if r['fit_usd']>0)),
          {c:round(sum(r['fit_usd'] for r in rows if cl(r)==c)) for c in 'ABC?'}, 'same windows v0', round(sum(r['usd0'] for r in rows)), 'v2', round(sum(r['usd2'] for r in rows)))
# windows where virtual beats resting by > 50 and vice versa (v2 vs v0), by class
for c in 'ABC?':
    rows=[b for b in B if cl(b)==c]
    print(c, 'v2 better by >50:', sum(1 for r in rows if r['usd2']-r['usd0']>50), round(sum(r['usd2']-r['usd0'] for r in rows if r['usd2']-r['usd0']>50)), ' v0 better by >50:', sum(1 for r in rows if r['usd0']-r['usd2']>50), round(sum(r['usd0']-r['usd2'] for r in rows if r['usd0']-r['usd2']>50)))
# B windows: v0 vs v2 per case top
bb=sorted([b for b in B if cl(b)=='B'], key=lambda r:r['usd0'])
print('B worst v0 8:', [(r['sym'][:-4], r['date'][:10], round(r['usd0']), round(r['usd2']), 'traded' if r['fit']>=0 else 'aside', f"{r['gap_h']:.0f}h") for r in bb[:8]])
print('B windows v0<-50:', sum(1 for r in bb if r['usd0']<-50), 'v0>0:', sum(1 for r in bb if r['usd0']>0), 'of', len(bb), '; gap<=72h:', sum(1 for r in bb if r['gap_h']<=72), 'gap>72h', sum(1 for r in bb if r['gap_h']>72))
# rate of B by gap among all traded-set bursts
for nm,fn in (('gap<=72h',lambda r:r['gap_h']<=72),('gap>72h',lambda r:r['gap_h']>72)):
    rows=[b for b in B if fn(b)]
    print(nm, 'bursts', len(rows), 'A', sum(1 for r in rows if cl(r)=='A'), 'B', sum(1 for r in rows if cl(r)=='B'), '?', sum(1 for r in rows if cl(r)=='?'), 'v0 tails(<-50)', sum(1 for r in rows if r['usd0']<-50), 'v0 tails $', round(sum(r['usd0'] for r in rows if r['usd0']<-50)), 'v0 wins $', round(sum(r['usd0'] for r in rows if r['usd0']>0)))
# deep-case: tails by depth
tl=[r for r in T if r['fit_usd']<-50]
print('tails depth_pct>=10:', sum(1 for r in tl if r['depth_pct']>=10), round(sum(r['fit_usd'] for r in tl if r['depth_pct']>=10)), ' <5:', sum(1 for r in tl if r['depth_pct']<5), round(sum(r['fit_usd'] for r in tl if r['depth_pct']<5)))
# loss per timeout in worst windows
w=sorted(T,key=lambda r:r['fit_usd'])[:30]
print('worst30: loss per time-out $', [round(r['fit_usd']/max(r['fit_to'],1)) for r in w])
print('=== G. hot (previous burst <= 72 h) against the rest: coins, months, the shared ladder without its largest window')
for nm, rows in (('gap<=72h', [b for b in B if b['gap_h']<=72]), ('gap>72h', [b for b in B if b['gap_h']>72])):
    m = full(nm, rows)
    print('    months', {k: round(v) for k, v in sorted(m.items())})
    big = max(rows, key=lambda r: r['usd4'])
    print('    v0', round(sum(r['usd0'] for r in rows)), 'shared v4', round(sum(r['usd4'] for r in rows)), 'forced', round(sum(r['forced_usd'] for r in rows)), 'class rule', round(sum(r['cr_usd'] for r in rows)),
          '| largest shared window', big['sym'], g4(big['t_first']).strftime('%d.%m.%Y %H:%M'), round(big['usd4']), 'v0', round(big['usd0']), 'fit', round(big['fit_usd']),
          '| stood aside', sum(1 for r in rows if r['fit'] < 0), 'their forced $', round(sum(r['forced_usd'] for r in rows if r['fit'] < 0)))
    tr = [r for r in rows if r['fit'] >= 0]
    print('    traded windows', len(tr), 'coins', len({r['sym'] for r in tr}), 'L', round(sum(r['L%d' % int(r['fit'])] for r in tr)), 'S', round(sum(r['S%d' % int(r['fit'])] for r in tr)),
          'burst side', round(sum(r['fit_bs'] for r in tr)), 'other side', round(sum(r['fit_usd'] - r['fit_bs'] for r in tr)), 'wins', sum(1 for r in tr if r['fit_usd'] > 0), round(sum(r['fit_usd'] for r in tr if r['fit_usd'] > 0)))
d22 = [b for b in B if b['d4'] == '22.08.2026']
print('22.08.2026: bursts', len(d22), 'coins', len({b['sym'] for b in d22}), 'fit', round(sum(b['fit_usd'] for b in d22)), 'between 09:05 and 09:25 GMT+4:', sum(1 for b in d22 if '09:05' <= g4(b['t_first']).strftime('%H:%M') <= '09:25'), round(sum(b['fit_usd'] for b in d22 if '09:05' <= g4(b['t_first']).strftime('%H:%M') <= '09:25')))
hot = [b for b in B if b['gap_h'] <= 72]
print('hot without 22.08.2026:', round(sum(b['fit_usd'] for b in hot if b['d4'] != '22.08.2026')))
