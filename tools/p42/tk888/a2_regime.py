"""TK-888 step 2: the line by calendar month and by the 35-day gap window (27.02-03.04) vs the rest: trade flow, win rate, kind mix, take hits, MFE; BTC daily context (1-min klines)."""
import csv, glob, sys, datetime as dt
import numpy as np, pandas as pd
pd.set_option('display.width',250); pd.set_option('display.max_columns',60)
d=pd.read_csv('/data/tk888/line.csv')
d['ent']=pd.to_datetime(d.ent_ms,unit='ms')+pd.Timedelta(hours=4); d['ext']=pd.to_datetime(d.ext_ms,unit='ms')+pd.Timedelta(hours=4)
d['pnl']=d.pnl_line; d['mon']=d.ext.dt.strftime('%m'); d['win']=d.pnl>0
d['hold_min']=(d.ext_ms-d.ent_ms)/60000
gs,ge=pd.Timestamp('2026-02-26 18:06'),pd.Timestamp('2026-04-03 04:47')
d['gap']=(d.ext>gs)&(d.ext<=ge)
def blk(x):
    st=x[x.kind=='stop']; ns=x[x.kind!='stop']
    days=max(1,(x.ext.max()-x.ext.min()).days+1)
    return pd.Series(dict(n=len(x),win=round(x.win.mean()*100),rt=(x.kind=='rt').sum(),trail=(x.kind=='trail').sum(),stop=len(st),stop_usd=round(st.pnl.sum(),1),
        sum=round(x.pnl.sum(),1),nonstop_per_tr=round(ns.pnl.mean(),2),avgwin=round(x[x.win].pnl.mean(),2),avgloss_ns=round(ns[ns.pnl<=0].pnl.mean(),2),
        rt_avg=round(x[x.kind=='rt'].pnl.mean(),2),trail_avg=round(x[x.kind=='trail'].pnl.mean(),2),trail_share=round((x.kind=='trail').mean()*100),
        takes=round(x.takes.mean(),2),mfe_med=round(x.mfe.median(),3),hold_med=round(x.hold_min.median()),natr=round(x.natr30.median(),2),s1=int(x.s1.sum())))
print(d.groupby('mon').apply(blk,include_groups=False).to_string())
print('\nGAP window vs rest'); print(d.groupby('gap').apply(blk,include_groups=False).to_string())
# trades per calendar day
days=pd.date_range('2026-01-01','2026-12-04')
cnt=d.groupby(d.ent.dt.date).size().reindex(days.date,fill_value=0)
m=pd.Series(cnt.values,index=days)
print('\nentries/day by month:', m.groupby(m.index.strftime('%m')).mean().round(2).to_dict())
print('entries/day in gap window 27.02-02.04:', round(m['2026-02-27':'2026-04-02'].mean(),2), ' rest:', round(pd.concat([m[:'2026-02-26'],m['2026-04-03':]]).mean(),2))
# BTC daily from 1-min klines (UTC days)
fs=sorted(set(glob.glob('/data/p42-tk621/*/klines/BTCUSDT/*.csv')+glob.glob('/data/p42-tk599/*/klines/BTCUSDT/*.csv')+glob.glob('/data/*/*/klines/BTCUSDT/*.csv')))
bars={}
for f in fs:
    day=f.split('/')[-1][:-4]
    if day in bars: continue
    a=pd.read_csv(f,header=None,names=['ot','open','high','low','close','vol','ct','quote_volume','n','tb','tq','ig'],skiprows=lambda i: False)
    a=a[pd.to_numeric(a.ot,errors='coerce').notna()][['open','high','low','close','quote_volume']].apply(pd.to_numeric,errors='coerce').dropna()
    if len(a)<100: continue
    bars[day]=(a.open.iloc[0],a.high.max(),a.low.min(),a.close.iloc[-1],a.quote_volume.sum())
b=pd.DataFrame(bars,index=['o','h','l','c','qv']).T.sort_index(); b.index=pd.to_datetime(b.index)
b['ret']=(b.c/b.o-1)*100; b['rng']=(b.h/b.l-1)*100
print('\nBTC days',len(b),b.index.min().date(),b.index.max().date())
mm=b.groupby(b.index.strftime('%m')).agg(ret=('ret','sum'),rng=('rng','mean'),qv=('qv','mean'),up_days=('ret',lambda s:(s>0).mean()*100),first=('o','first'),last=('c','last'))
mm['month_ret']=(mm['last']/mm['first']-1)*100
print(mm.round(2).to_string())
g=b['2026-02-27':'2026-04-02']; r=b.drop(g.index)
print('BTC gap window: ret',round((g.c.iloc[-1]/g.o.iloc[0]-1)*100,1),'mean rng',round(g.rng.mean(),2),' rest mean rng',round(r.rng.mean(),2),' abs ret mean gap',round(g.ret.abs().mean(),2),'rest',round(r.ret.abs().mean(),2))
b.to_csv('/data/tk888/btc_daily.csv')
