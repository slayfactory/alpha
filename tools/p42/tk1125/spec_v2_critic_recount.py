"""TK-1125 spec v2 tear-down: the turbo-critic's recount from the stored csv files (no engine).

Run from kb/task/TK-1125/data/wick-only:  python -W ignore <path>/spec_v2_critic_recount.py
Record: docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v2.md. Eight independent parts,
each re-reads its inputs; every figure is a count on seen data (one month), flags are models
(a refused fill is dropped, nothing re-armed).
"""

# ===== part 1: base: episodes, half-month persistence, concentration =====
print('\n===== part 1: base: episodes, half-month persistence, concentration =====')
import pandas as pd, numpy as np, sys
pd.set_option('display.width',250); pd.set_option('display.max_columns',40); pd.set_option('display.max_rows',200)
f=pd.read_csv('e1-exit-grid/fills-base.csv.gz')
b=pd.read_csv('e1-exit-grid/base-per-coin.csv').set_index('coin')
f['usd']=f.net_bps*500/1e4
print('fills',len(f),'coins',f.coin.nunique(),'windows',f.groupby(['coin','window_D']).ngroups)
print('how',f.how.value_counts().to_dict())
print('side',f.side.value_counts().to_dict())
g=f.groupby('coin').usd.sum()
print('pooled net $',round(g.sum(),1),'ex UAI',round(g.drop('UAIUSDT').sum(),1),'>0',(g>0).sum(),'<0',(g<0).sum(),'|x|<=0.5',(g.abs()<=0.5).sum())
print('sum capital',b.capital.sum(),'pooled % of sum capital',round(100*g.sum()/b.capital.sum(),2))
# episodes: chain of fills per coin with gaps <=60s
f=f.sort_values(['coin','t_in']); 
f['gap']=f.groupby('coin').t_in.diff().fillna(1e12)
f['ep']=(f.gap>60000).groupby(f.coin).cumsum()
e=f.groupby(['coin','ep']).agg(n=('usd','size'),usd=('usd','sum'),t=('t_in','min'),hold=('t_out','max')).reset_index()
print('episodes(60s chain)',len(e),'windows with fill',f.groupby(['coin','window_D']).ngroups)
ec=e.groupby('coin').agg(eps=('usd','size'),pos=('usd',lambda x:(x>0).sum()),worst=('usd','min'),best=('usd','max'),net=('usd','sum'))
ec['trades']=f.groupby('coin').size(); ec['cap']=b.capital
ec['net_pct']=100*ec.net/ec.cap; ec['worst_ep_pct']=100*ec.worst/ec.cap; ec['best_ep_pct']=100*ec.best/ec.cap
ec['net_ex_worst_pct']=100*(ec.net-ec.worst)/ec.cap; ec['net_ex_best_pct']=100*(ec.net-ec.best)/ec.cap
ec.index=ec.index.str.replace('USDT','')
print(ec.sort_values('net_pct',ascending=False)[['trades','eps','pos','net_pct','worst_ep_pct','best_ep_pct','net_ex_worst_pct','net_ex_best_pct']].round(2).to_string())
print('coins whose sign flips when the single worst episode is removed:',((ec.net<0)&(ec.net-ec.worst>0)).sum(),'of',(ec.net<0).sum(),'negative')
print('coins whose sign flips when the single best episode is removed:',((ec.net>0)&(ec.net-ec.best<=0)).sum(),'of',(ec.net>0).sum(),'positive')
print('episodes distribution: coins with <5 eps',(ec.eps<5).sum(),' 5-14',((ec.eps>=5)&(ec.eps<15)).sum(),' >=15',(ec.eps>=15).sum())
# split halves by time
mid=f.t_in.min()+(f.t_in.max()-f.t_in.min())/2
f['half']=(f.t_in>mid).astype(int)
h=f.pivot_table(index='coin',columns='half',values='usd',aggfunc='sum')
hh=h.dropna()
print('coins trading in both halves',len(hh),'same sign',(np.sign(hh[0])==np.sign(hh[1])).sum(),' ++',((hh[0]>0)&(hh[1]>0)).sum(),' +-',((hh[0]>0)&(hh[1]<0)).sum(),' -+',((hh[0]<0)&(hh[1]>0)).sum(),' --',((hh[0]<0)&(hh[1]<0)).sum())
# by odd/even episode
f['par']=f.ep%2
h=f.pivot_table(index='coin',columns='par',values='usd',aggfunc='sum').dropna()
print('odd/even episodes: coins',len(h),'same sign',(np.sign(h[0])==np.sign(h[1])).sum(),' ++',((h[0]>0)&(h[1]>0)).sum(),' +-/-+',((h[0]>0)!=(h[1]>0)).sum(),' --',((h[0]<0)&(h[1]<0)).sum())
# weekly
f['wk']=((f.t_in-f.t_in.min())//(7*86400000)).clip(upper=3)
print(f.groupby('wk').agg(n=('usd','size'),usd=('usd','sum'),coins=('coin','nunique')).round(0).to_string())
w=f.pivot_table(index='coin',columns='wk',values='usd',aggfunc='sum')
print('coins >0 / <0 per week:',[(int((w[c]>0).sum()),int((w[c]<0).sum())) for c in w.columns])
# day concentration
f['day']=pd.to_datetime(f.t_in,unit='ms').dt.strftime('%m-%d')
d=f.groupby('day').usd.sum().sort_values()
print('worst days',d.head(4).round(0).to_dict(),'best days',d.tail(4).round(0).to_dict())
top=f.usd.sort_values()
print('top10 winners $',round(top.tail(10).sum()),'top10 losers $',round(top.head(10).sum()),'gross + $',round(f.usd[f.usd>0].sum()),'gross - $',round(f.usd[f.usd<0].sum()))

# ===== part 2: exit rules on the base capital against the P1a band and drawdown =====
print('\n===== part 2: exit rules on the base capital against the P1a band and drawdown =====')
import pandas as pd, numpy as np
pd.set_option('display.width',250); pd.set_option('display.max_columns',40); pd.set_option('display.max_rows',300)
nb=pd.read_csv('p1a-phase-step/noise-band.csv').set_index('coin')
b=pd.read_csv('e1-exit-grid/base-per-coin.csv').set_index('coin')
print('P1a coins',len(nb),'phase-min>0:',(nb.net_pct_min>0).sum(),' phase-max<0:',(nb.net_pct_max<0).sum(),' straddle/zero:',((nb.net_pct_min<=0)&(nb.net_pct_max>=0)).sum())
j=b.join(nb[['band_pp','net_pct_min','net_pct_max','capital_usd_max']])
big=j[j.trades>=30]
print('>=30 trades: min>0',(big.net_pct_min>0).sum(),'max<0',(big.net_pct_max<0).sum(),'straddle',((big.net_pct_min<=0)&(big.net_pct_max>=0)).sum())
print('|net|>band: all',(j.net_pct.abs()>j.band_pp).sum(),'of',len(j),'; >=30tr',(big.net_pct.abs()>big.band_pp).sum(),'of',len(big))
print('capital differs P1a max vs E1:',(j.capital!=j.capital_usd_max).sum(), j[j.capital!=j.capital_usd_max][['capital','capital_usd_max']].head(12).to_dict('index'))
print('band median all',j.band_pp.median(),' >=30',big.band_pp.median(),' band/|net| median >=30',(big.band_pp/big.net_pct.abs()).median().round(2))
for nm,fn in (('E1','e1-exit-grid/exit-grid-per-coin.csv.gz'),('E2','e2-exit-grid/exit-grid-per-coin.csv.gz')):
    r=pd.read_csv(fn)
    base=r[r.rule=='base'].set_index('coin')
    r=r.join(base[['net_pct','net_usd','max_dd_pct','capital','worst_pct']].add_suffix('_b'),on='coin').join(nb.band_pp,on='coin').join(b.trades.rename('tr_b'),on='coin')
    r['net_pct_bc']=100*r.net_usd/r.capital_b          # on the BASE capital
    r['d']=r.net_pct_bc-r.net_pct_b
    r['dd_bc']=r.max_dd_pct*r.capital/r.capital_b
    r['out']=np.where(r.d>r.band_pp,1,np.where(r.d<-r.band_pp,-1,0))
    r['capdiff']=(r.capital!=r.capital_b)
    g=r[r.rule!='base'].groupby('rule')
    t=pd.DataFrame({'fam':g.family.first(),
      'abv$':g.apply(lambda x:(x.net_usd-x.net_usd_b>0.5).sum()),'blw$':g.apply(lambda x:(x.net_usd-x.net_usd_b<-0.5).sum()),
      'outA':g.apply(lambda x:(x.out==1).sum()),'outB':g.apply(lambda x:(x.out==-1).sum()),
      'outA30':g.apply(lambda x:((x.out==1)&(x.tr_b>=30)).sum()),'outB30':g.apply(lambda x:((x.out==-1)&(x.tr_b>=30)).sum()),
      'ddLow':g.apply(lambda x:(x.dd_bc<x.max_dd_pct_b-0.5).sum()),'ddHigh':g.apply(lambda x:(x.dd_bc>x.max_dd_pct_b+0.5).sum()),
      'maxdd':g.dd_bc.max(),'worst_tr':g.worst_pct.min(),'neg':g.apply(lambda x:(x.net_usd<-0.5).sum()),
      'worstcoin':g.net_pct_bc.min(),'capdiff':g.capdiff.sum(),'med_d30':g.apply(lambda x:x.d[x.tr_b>=30].median())})
    print(nm,'rules',len(t),' base: neg',(base.net_usd<-0.5).sum(),'maxdd',base.max_dd_pct.max(),'worstcoin',base.net_pct.min())
    print(' rules with outA>outB:',(t.outA>t.outB).sum(),' with outA30>outB30:',(t.outA30>t.outB30).sum(),' with ddLow>ddHigh:',(t.ddLow>t.ddHigh).sum(),' with fewer neg coins than base:',(t.neg<(base.net_usd<-0.5).sum()).sum(), ' abv$>blw$:',(t['abv$']>t['blw$']).sum())
    t['score']=t.outA-t.outB
    print(t.sort_values(['score','outA'],ascending=False).head(14).round(1).to_string())
    print(' -- by maxdd (the tail measure), rules with outB30<=2:')
    print(t[(t.outB30<=2)].sort_values('maxdd').head(12).round(1).to_string())

# ===== part 3: the noise band and P1b: capital per phase / variant =====
print('\n===== part 3: the noise band and P1b: capital per phase / variant =====')
import pandas as pd, numpy as np
pd.set_option('display.width',250); pd.set_option('display.max_columns',40); pd.set_option('display.max_rows',300)
b=pd.read_csv('e1-exit-grid/base-per-coin.csv').set_index('coin')
m=pd.read_csv('p1a-phase-step/metrics-by-coin-variant.csv')
print(m.variant.unique())
ph=m[m.variant.str.startswith('step1000-phase')]
p=ph.pivot(index='coin',columns='variant',values='net_usd').fillna(0)
c=ph.pivot(index='coin',columns='variant',values='capital_usd')
t=ph.pivot(index='coin',columns='variant',values='trades').fillna(0)
cap=b.capital.reindex(p.index)
capfix=c.max(axis=1)
own=ph.pivot(index='coin',columns='variant',values='net_pct').fillna(0)
band_own=own.max(axis=1)-own.min(axis=1)
band_fix=(p.max(axis=1)-p.min(axis=1))/capfix*100
band_base=(p.max(axis=1)-p.min(axis=1))/cap*100
nb=pd.read_csv('p1a-phase-step/noise-band.csv').set_index('coin')
x=pd.DataFrame({'band_file':nb.band_pp,'band_own':band_own,'band_fixmax':band_fix,'band_basecap':band_base,'capmin':c.min(axis=1),'capmax':c.max(axis=1),'tr_min':t.min(axis=1),'tr_max':t.max(axis=1),'trb':b.trades})
print('coins where capital differs across phases:',(x.capmin!=x.capmax).sum(),'of',len(x))
print('band file==own-capital band:',np.allclose(x.band_file,x.band_own,atol=0.01),' ==fixmax:',np.allclose(x.band_file,x.band_fixmax,atol=0.01))
big=x[x.trb>=30]
print(big.round(2).to_string())
print('median band >=30: file',big.band_file.median().round(2),'own',big.band_own.median().round(2),'fixmax',big.band_fixmax.median().round(2),'basecap',big.band_basecap.median().round(2))
print('trades per phase total:',t.sum().to_dict())
# fills identity across phases is not stored; trade-count spread
print('coins with trade count spread >=20% across phases (>=30tr):',((big.tr_max-big.tr_min)/big.trb>=0.2).sum(),'of',len(big))
# P1b capital by variant
v=pd.read_csv('p1b-leg-floor/per-coin-variants.csv')
print(v.variant.unique())
pv=v.pivot(index='sym',columns='variant',values='capital'); tv=v.pivot(index='sym',columns='variant',values='trades').fillna(0); uv=v.pivot(index='sym',columns='variant',values='usd').fillna(0)
basev=[c for c in pv.columns if 'base' in c][0]
print('P1b: total trades by variant',tv.sum().astype(int).to_dict())
print('P1b: coins whose capital differs from base, by variant',{c:int((pv[c].fillna(0)!=pv[basev].fillna(0)).sum()) for c in pv.columns})
print('P1b base capital vs E1 capital differ on',int((pv[basev].reindex(b.index)!=b.capital).sum()),'coins')
# net per trade ($/trade) comparisons at different frequency for big coins
for s in ['AGTUSDT','UAIUSDT','IDOLUSDT','AINUSDT','QUSDT','BULLAUSDT']:
    print(s,{c:(int(tv.loc[s,c]),round(uv.loc[s,c]),int(pv.loc[s,c]) if pv.loc[s,c]==pv.loc[s,c] else 0) for c in pv.columns})

# ===== part 4: entry gates singly and in pairs; the UAI 08.11 fills =====
print('\n===== part 4: entry gates singly and in pairs; the UAI 08.11 fills =====')
import pandas as pd, numpy as np
pd.set_option('display.width',250); pd.set_option('display.max_columns',40); pd.set_option('display.max_rows',300)
b=pd.read_csv('e1-exit-grid/base-per-coin.csv').set_index('coin')
nb=pd.read_csv('p1a-phase-step/noise-band.csv').set_index('coin')
f=pd.read_csv('e1-exit-grid/fills-base.csv.gz'); f['usd']=f.net_bps*5/100
print(f[['age_h','share_10_60','depth_V','depth_floor']].describe().round(2).to_string())
f['A3']=f.age_h<=3; f['A6']=f.age_h<=6; f['S33']=f.share_10_60>=0.33; f['S50']=f.share_10_60>=0.5; f['D10']=f.depth_V<=10
print('corr of flags (fill level):'); print(f[['A3','A6','S33','S50','D10']].astype(int).corr().round(2).to_string())
print('rank corr age~share',f[['age_h','share_10_60','depth_V']].corr(method='spearman').round(2).to_string())
def rep(mask,name):
    k=f[mask]; r=f[~mask]
    g=k.groupby('coin').usd.sum().reindex(b.index).fillna(0); d=100*(g-b.net_usd)/b.capital
    out_a=(d>nb.band_pp.reindex(b.index)).sum(); out_b=(d<-nb.band_pp.reindex(b.index)).sum()
    rr=r.groupby('coin').usd.sum()
    big=b.trades>=30
    pct=100*g/b.capital
    print(f'{name:28s} kept {len(k):4d} refused {len(r):4d} | refused part: earns on {(rr>0.5).sum():2d} loses on {(rr<-0.5).sum():2d} coins, refused $ {rr.sum():7.0f} of which UAI {rr.get("UAIUSDT",0):7.0f} | kept: coins>0 {(g>0.5).sum():2d} <0 {(g<-0.5).sum():2d} | vs band above {out_a:2d} below {out_b:2d} (>=30tr {int((d[big]>nb.band_pp.reindex(b.index)[big]).sum())}/{int((d[big]<-nb.band_pp.reindex(b.index)[big]).sum())}) | worst coin % basecap {pct.min():6.1f} | kept ex-UAI $ {g.drop("UAIUSDT").sum():6.0f} (base ex-UAI {b.net_usd.drop("UAIUSDT").sum():.0f})')
T=pd.Series(True,index=f.index)
rep(T,'none')
for n,m in [('age<=3h',f.A3),('age<=6h',f.A6),('age<=12h',f.age_h<=12),('share>=0.33',f.S33),('share>=0.5',f.S50),('depth<=10V',f.D10),('depth<=8V',f.depth_V<=8),('depth<=15V',f.depth_V<=15),
            ('age<=6h & share>=0.33',f.A6&f.S33),('age<=6h | share>=0.33',f.A6|f.S33),('age<=3h | share>=0.5',f.A3|f.S50),('share>=0.33 & depth<=10V',f.S33&f.D10),('age<=6h & depth<=10V',f.A6&f.D10),('age<=12h & depth<=10V',(f.age_h<=12)&f.D10),('share>=0.2 & depth<=10V',(f.share_10_60>=0.2)&f.D10)]:
    rep(m,n)
# UAI event: 08.11 01:20 UTC
u=f[(f.coin=='UAIUSDT')].copy(); u['t']=pd.to_datetime(u.t_in,unit='ms')
ev=u[(u.t>='2026-11-08 01:15')&(u.t<='2026-11-08 01:40')]
print('UAI fills 08.11 01:15-01:40 UTC:',len(ev),'usd',ev.usd.sum().round(0))
print(ev[['t','side','rung','p_in','net_bps','age_h','share_10_60','depth_V','depth_floor','window_D']].assign(out=pd.to_datetime(ev.t_out,unit='ms')).to_string())
print('UAI by day:',u.groupby(u.t.dt.strftime('%m-%d')).usd.agg(['size','sum']).round(0).to_dict('index'))

# ===== part 5: cap 1: the N2 run against the E1 flag, fill by fill =====
print('\n===== part 5: cap 1: the N2 run against the E1 flag, fill by fill =====')
import pandas as pd, numpy as np
pd.set_option('display.width',250); pd.set_option('display.max_columns',40); pd.set_option('display.max_rows',300)
n=pd.read_csv('n2-nonsense/fills.csv.gz')
print(n.variant.value_counts().head(30).to_dict())
lo,hi=1791936000000,1794614400000  # 14.10 00:00 - 14.11 00:00 UTC 2026
print(pd.to_datetime([lo,hi],unit='ms'))
n=n[(n.t_in>=lo)&(n.t_in<hi)]
e=pd.read_csv('e1-exit-grid/fills-base.csv.gz'); e['usd']=e.net_bps*5/100
print('E1 t range',pd.to_datetime([e.t_in.min(),e.t_in.max()],unit='ms'))
def cap1(df):
    keep=[];openuntil=-1
    for t,to in zip(df.t_in.values,df.t_out.values):
        if t>=openuntil: keep.append(True); openuntil=to
        else: keep.append(False)
    return np.array(keep)
for s in ['AGTUSDT','BULLAUSDT','AINUSDT','UAIUSDT']:
    es=e[e.coin==s].sort_values(['t_in','rung'])
    for var in ['h6c','nr+Gd','c: cap1']:
        ns=n[(n.sym==s)&(n.variant==var)]
        print(s,var,'N2 fills',len(ns),'usd',round(ns.usd.sum()),'windows',ns.D.nunique(),'how',ns.how.value_counts().to_dict(),'rule(entry kind)',ns.rule.value_counts().to_dict())
    nh=n[(n.sym==s)&(n.variant=='nr+Gd')]
    Dn=set(nh.D.astype('int64')); De=set(es.window_D)
    ein=es[es.window_D.isin(Dn)]
    key_e=set(zip(es.t_in,es.rung)); key_n=set(zip(nh.t_in.astype('int64'),nh.rung.astype(int)))
    print('  E1 base fills',len(es),'usd',round(es.usd.sum()),'windows',len(De),'| N2 windows with fills',len(Dn),'common',len(Dn&De),'| E1 fills inside N2 windows',len(ein),'usd',round(ein.usd.sum()),'| identical fills (t_in,rung) E1∩N2 nr+Gd',len(key_e&key_n),'only N2',len(key_n-key_e),'only E1(all windows)',len(key_e-key_n))
    k=cap1(es); print('  cap1 flag on E1 base: kept',k.sum(),'usd',round(es.usd[k].sum()),'; on E1 fills inside N2 windows only: kept',cap1(ein).sum(),'usd',round(ein.usd[cap1(ein)].sum()))
    nc=n[(n.sym==s)&(n.variant=='c: cap1')]
    key_c=set(zip(nc.t_in.astype('int64'),nc.rung.astype(int))); kk=set(zip(ein.t_in[cap1(ein)],ein.rung[cap1(ein)]))
    print('  N2 cap1 fills',len(key_c),'same as flag-cap1 inside N2 windows',len(key_c&kk),'N2-only',len(key_c-kk),'flag-only',len(kk-key_c))

# ===== part 6: depth in % of price, rungs, stack order, hold time, cap drawdown, step variants =====
print('\n===== part 6: depth in % of price, rungs, stack order, hold time, cap drawdown, step variants =====')
import pandas as pd, numpy as np
pd.set_option('display.width',250); pd.set_option('display.max_columns',40); pd.set_option('display.max_rows',300)
b=pd.read_csv('e1-exit-grid/base-per-coin.csv').set_index('coin')
nb=pd.read_csv('p1a-phase-step/noise-band.csv').set_index('coin')
f=pd.read_csv('e1-exit-grid/fills-base.csv.gz'); f['usd']=f.net_bps*5/100
f['depth_pct']=100*(f.p_in-f.centre).abs()/f.centre; f['floor_pct']=f.depth_pct/f.depth_floor; f['V_pct']=100*f.unit_V10/f.p_in
print('depth % of price: quantiles',f.depth_pct.quantile([0,.05,.25,.5,.75,.95,1]).round(2).to_dict())
print('implied floor % (depth/depth_floor):',f.floor_pct.quantile([0,.05,.25,.5,.75,.95,1]).round(2).to_dict(),' per-coin median floor %: min',f.groupby('coin').floor_pct.median().min().round(2),'max',f.groupby('coin').floor_pct.median().max().round(2))
print('V % of price:',f.V_pct.quantile([0,.05,.25,.5,.75,.95,1]).round(3).to_dict())
print('fills with depth_floor<1.05 (sitting at the floor):',(f.depth_floor<1.05).sum(),' <1.5:',(f.depth_floor<1.5).sum())
# depth in % bins: per-coin sign counts
f['db']=pd.cut(f.depth_pct,[0,2,3,4,6,10,100])
r=f.groupby('db',observed=True).apply(lambda x:pd.Series({'fills':len(x),'usd':x.usd.sum(),'usd_exUAI':x.usd[x.coin!='UAIUSDT'].sum(),'coins+':(x.groupby('coin').usd.sum()>0.5).sum(),'coins-':(x.groupby('coin').usd.sum()<-0.5).sum(),'win%':100*(x.usd>0).mean(),'mean_bps':x.net_bps.mean(),'mean_bps_exUAI':x.net_bps[x.coin!='UAIUSDT'].mean()}))
print(r.round(1).to_string())
rr=f.groupby('rung').apply(lambda x:pd.Series({'fills':len(x),'usd':x.usd.sum(),'usd_exUAI':x.usd[x.coin!='UAIUSDT'].sum(),'coins+':(x.groupby('coin').usd.sum()>0.5).sum(),'coins-':(x.groupby('coin').usd.sum()<-0.5).sum(),'mean_bps_exUAI':x.net_bps[x.coin!='UAIUSDT'].mean(),'depth_pct_med':x.depth_pct.median(),'depthV_med':x.depth_V.median()}))
print(rr.round(1).to_string())
# order in stack
f=f.sort_values(['coin','t_in','rung']); f['gap']=f.groupby('coin').t_in.diff().fillna(1e12); f['ep']=(f.gap>60000).groupby(f.coin).cumsum(); f['k']=f.groupby(['coin','ep']).cumcount()
f['kb']=f.k.clip(upper=4)
print(f.groupby('kb').apply(lambda x:pd.Series({'fills':len(x),'usd':x.usd.sum(),'usd_exUAI':x.usd[x.coin!='UAIUSDT'].sum(),'coins+':(x.groupby('coin').usd.sum()>0.5).sum(),'coins-':(x.groupby('coin').usd.sum()<-0.5).sum(),'mean_bps_exUAI':x.net_bps[x.coin!='UAIUSDT'].mean()})).round(1).to_string())
# hold
f['hold']=(f.t_out-f.t_in)/1000
print('hold s quantiles win',f.hold[f.usd>0].quantile([.5,.9,.99]).round(0).to_dict(),'loss',f.hold[f.usd<=0].quantile([.5,.9,.99]).round(0).to_dict())
f['hb']=pd.cut(f.hold,[0,30,120,600,1e9])
print(f.groupby('hb',observed=True).apply(lambda x:pd.Series({'fills':len(x),'usd':x.usd.sum(),'coins+':(x.groupby('coin').usd.sum()>0.5).sum(),'coins-':(x.groupby('coin').usd.sum()<-0.5).sum(),'win%':100*(x.usd>0).mean()})).round(1).to_string())
# cap1 dd in $ from E1 gates file
g=pd.read_csv('e1-exit-grid/gates-per-coin.csv.gz'); print(g.exit.unique()[:5], len(g.gate.unique()))
gc=g[(g.exit==g.exit.unique()[0])]
base=gc[gc.gate=='none'].set_index('coin')
for gt in ['cap 1','cap 2','wick age <= 3 h','depth <= 10 V','approach share >= 0.33']:
    x=gc[gc.gate==gt].set_index('coin').reindex(base.index)
    dd=x.max_dd_pct*x.capital/100; ddb=base.max_dd_pct*base.capital/100
    ddp=100*dd/base.capital
    print(f'{gt:26s} dd in % of OWN cap: lower {(x.max_dd_pct<base.max_dd_pct-0.01).sum():2d} higher {(x.max_dd_pct>base.max_dd_pct+0.01).sum():2d} | dd in % of BASE cap: lower {(dd<ddb-0.5).sum():2d} higher {(dd>ddb+0.5).sum():2d} equal {((dd-ddb).abs()<=0.5).sum():2d} | max dd % base cap {ddp.max():.1f} (base {base.max_dd_pct.max():.1f}) | capital differs on {(x.capital!=base.capital).sum()} coins')
# re-entry
r=pd.read_csv('e1-exit-grid/reentry-per-coin.csv.gz'); print(list(r.columns)[:8], r.iloc[:,0].unique()[:6], r.iloc[:,1].unique()[:6])
# step250-unscaled
m=pd.read_csv('p1a-phase-step/metrics-by-coin-variant.csv')
for v in ['step1000-phase+0','step250-unscaled','step500-unscaled','step2000-unscaled','step250-scaled','step2000-scaled']:
    x=m[m.variant==v].set_index('coin'); d=(100*x.net_usd/b.capital.reindex(x.index)-b.net_pct.reindex(x.index)).dropna(); bd=nb.band_pp.reindex(d.index)
    print(f'{v:20s} trades {int(x.trades.sum()):5d} coins>0 {(x.net_usd>0.5).sum():2d} <0 {(x.net_usd<-0.5).sum():2d} | UAI $ {x.net_usd.get("UAIUSDT",0):7.0f} AGT {x.net_usd.get("AGTUSDT",0):6.0f} AIN {x.net_usd.get("AINUSDT",0):6.0f} BULLA {x.net_usd.get("BULLAUSDT",0):6.0f} Q {x.net_usd.get("QUSDT",0):6.0f} SIREN {x.net_usd.get("SIRENUSDT",0):6.0f} LYN {x.net_usd.get("LYNUSDT",0):6.0f} | worst dd % {x.max_dd_pct.max():.1f} | vs base band (base cap): above {(d>bd).sum()} below {(d<-bd).sum()} | ex-UAI $ {x.net_usd.drop("UAIUSDT",errors="ignore").sum():.0f}')

# ===== part 7: one trade-off table: gates and exits on the base capital =====
print('\n===== part 7: one trade-off table: gates and exits on the base capital =====')
import pandas as pd, numpy as np
pd.set_option('display.width',250); pd.set_option('display.max_columns',40); pd.set_option('display.max_rows',300)
b=pd.read_csv('e1-exit-grid/base-per-coin.csv').set_index('coin')
nb=pd.read_csv('p1a-phase-step/noise-band.csv').set_index('coin').band_pp.reindex(b.index)
big=b.trades>=30
f=pd.read_csv('e1-exit-grid/fills-base.csv.gz'); f['usd']=f.net_bps*5/100
f['depth_pct']=100*(f.p_in-f.centre).abs()/f.centre
f=f.sort_values(['coin','t_in','rung']).reset_index(drop=True)
def capk(df,k):
    keep=np.zeros(len(df),bool); 
    for c,ix in df.groupby('coin').indices.items():
        op=[]
        for i in ix:
            t=df.t_in.values[i]; op=[x for x in op if x>t]
            if len(op)<k: keep[i]=True; op.append(df.t_out.values[i])
    return keep
def dd_coin(x):
    x=x.sort_values('t_out'); c=x.usd.cumsum(); return (c.cummax().clip(lower=0)-c).max()
rows=[]
def row(name,kind,usd_by_coin,dd_by_coin,trades):
    g=usd_by_coin.reindex(b.index).fillna(0); d=100*(g-b.net_usd)/b.capital
    ddp=(100*dd_by_coin.reindex(b.index).fillna(0)/b.capital)
    rows.append(dict(name=name,kind=kind,trades=int(trades),pos=int((g>0.5).sum()),neg=int((g<-0.5).sum()),above=int((d>nb).sum()),below=int((d<-nb).sum()),ab30=int((d[big]>nb[big]).sum()),be30=int((d[big]<-nb[big]).sum()),
        worst_coin=round((100*g/b.capital).min(),1),maxdd=round(ddp.max(),1),exUAI=round(100*g.drop('UAIUSDT').sum()/b.net_usd.drop('UAIUSDT').sum()),ex3=round(100*g.drop(['UAIUSDT','AGTUSDT','AINUSDT','BULLAUSDT','QUSDT','SIRENUSDT']).sum()/b.net_usd.drop(['UAIUSDT','AGTUSDT','AINUSDT','BULLAUSDT','QUSDT','SIRENUSDT']).sum()),
        UAI=round(100*g['UAIUSDT']/5000,1),AGT=round(100*g['AGTUSDT']/3000,1)))
def flag(name,mask):
    k=f[mask]; row(name,'flag',k.groupby('coin').usd.sum(),k.groupby('coin').apply(dd_coin),len(k))
flag('base',np.ones(len(f),bool))
flag('wick age <= 3 h',f.age_h<=3); flag('wick age <= 6 h',f.age_h<=6)
flag('approach >= 0.2',f.share_10_60>=0.2); flag('approach >= 0.33',f.share_10_60>=0.33)
flag('depth <= 8 V',f.depth_V<=8); flag('depth <= 10 V',f.depth_V<=10); flag('depth <= 15 V',f.depth_V<=15)
flag('depth >= 1 % of price',f.depth_pct>=1); flag('depth >= 2 %',f.depth_pct>=2); flag('depth >= 3 %',f.depth_pct>=3)
flag('depth <= 10 %',f.depth_pct<=10); flag('depth 2..10 %',(f.depth_pct>=2)&(f.depth_pct<=10)); flag('depth <= 6 %',f.depth_pct<=6)
flag('cap 1',capk(f,1)); flag('cap 2',capk(f,2)); flag('cap 4',capk(f,4)); flag('cap 6',capk(f,6))
flag('age<=6h OR approach>=0.33',(f.age_h<=6)|(f.share_10_60>=0.33))
m = f.depth_V <= 10
k4 = np.zeros(len(f), bool)
k4[np.flatnonzero(m.values)] = capk(f[m].reset_index(drop=True), 4)
flag('depth<=10V + cap 4', k4)
for nm,fn in (('E1','e1-exit-grid/exit-grid-per-coin.csv.gz'),('E2','e2-exit-grid/exit-grid-per-coin.csv.gz')):
    r=pd.read_csv(fn)
    for rule in {'E1':['stop1d','stop2d','stop4d','cut2d','take0.5d','ttakeI4V','tstop_a0_b0.25','tstop_a0.5_b1','be0.5d','take2V'],'E2':['ctrfrz30s','ctrfrz30s+stop4d','ctrpart50','nstop8N','nstop2N','ntake2N','takepct0.5','takepct2','tcapIS3x','tcapIS1x']}[nm]:
        x=r[r.rule==rule].set_index('coin')
        if len(x)==0: print('missing',rule); continue
        row(rule,nm,x.net_usd,x.max_dd_pct*x.capital/100,x.trades.sum())
t=pd.DataFrame(rows).set_index('name'); print(t.to_string())

# ===== part 8: coin lifetimes, re-entry, leg window and floor on the base capital =====
print('\n===== part 8: coin lifetimes, re-entry, leg window and floor on the base capital =====')
import pandas as pd, numpy as np
b=pd.read_csv('e1-exit-grid/base-per-coin.csv').set_index('coin')
nb=pd.read_csv('p1a-phase-step/noise-band.csv').set_index('coin').band_pp.reindex(b.index)
big=b.trades>=30
f=pd.read_csv('e1-exit-grid/fills-base.csv.gz'); f['usd']=f.net_bps*5/100; f['day']=pd.to_datetime(f.t_in,unit='ms').dt.floor('D')
life=f.groupby('coin').day.agg(['min','max','nunique']); life['span']=(life['max']-life['min']).dt.days+1
print('coin life: span days median',life.span.median(),'distinct trade days median',life['nunique'].median(),'coins with <=3 trade days',(life['nunique']<=3).sum(),'>=10 days',(life['nunique']>=10).sum())
print('>=30tr coins: trade days',life['nunique'][big].sort_values().to_dict())
# re-entry
r=pd.read_csv('e1-exit-grid/reentry-per-coin.csv.gz')
x=r[(r.rule=='base')]
for rd in x.reading.unique():
    y=x[x.reading==rd].set_index('coin').reindex(b.index)
    d=100*(y.net_usd-b.net_usd)/b.capital
    dd=y.max_dd_pct*y.capital/b.capital
    print(rd,'| trades',int(y.trades.sum()),'| above$',int((y.net_usd-b.net_usd>0.5).sum()),'below$',int((y.net_usd-b.net_usd<-0.5).sum()),'| outside band above',int((d>nb).sum()),'below',int((d<-nb).sum()),'(>=30:',int((d[big]>nb[big]).sum()),'/',int((d[big]<-nb[big]).sum()),') | maxdd basecap',round(dd.max(),1),'| UAI',round(y.net_usd['UAIUSDT']),'Q',round(y.net_usd['QUSDT']),'IDOL',round(y.net_usd['IDOLUSDT']),'AIN',round(y.net_usd['AINUSDT']),'| exUAI %',round(100*y.net_usd.drop('UAIUSDT').sum()/b.net_usd.drop('UAIUSDT').sum()))
# P1b on base capital
v=pd.read_csv('p1b-leg-floor/per-coin-variants.csv')
for var in v.variant.unique():
    y=v[v.variant==var].set_index('sym').reindex(b.index)
    g=y.usd.fillna(0); d=100*(g-b.net_usd)/b.capital; dd=(y.dd_pct*y.capital/b.capital).fillna(0)
    print(f'{var:30s} trades {int(y.trades.fillna(0).sum()):5d} pos {(g>0.5).sum():2d} neg {(g<-0.5).sum():2d} | band above {int((d>nb).sum()):2d} below {int((d<-nb).sum()):2d} (>=30: {int((d[big]>nb[big]).sum())}/{int((d[big]<-nb[big]).sum())}) | maxdd basecap {dd.max():5.1f} worst coin {100*(g/b.capital).min():6.1f} | exUAI {100*g.drop("UAIUSDT").sum()/b.net_usd.drop("UAIUSDT").sum():4.0f}% | UAI {100*g["UAIUSDT"]/5000:6.1f} AGT {100*g["AGTUSDT"]/3000:5.1f} Q {100*g["QUSDT"]/4000:5.1f}')
