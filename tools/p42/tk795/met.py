from sim import *
from an import analyse
import math
def metrics(R):
    L=R['L']; li=lot_info(R); l0=li[0]
    e_ms,e=l0['entry']
    tk=R['ticks']; ts=[a[0] for a in tk]
    m={}
    m['e1']=bps(e,L)
    # signal tick price: last tick <= sig
    k=bisect.bisect_right(ts,R['sig_ms'])-1
    m['sigpx']=tk[k][1] if k>=0 else None
    m['sigdist']=bps(m['sigpx'],L) if m['sigpx'] else None
    m['slip_e']=bps(e,m['sigpx']) if m['sigpx'] else None
    # last exit of any lot
    ex_ms=max(d['exit'][1] for d in li.values() if d['exit'])
    m['ex_ms']=ex_ms
    m['hold_s']=(ex_ms-e_ms)/1000
    # path lot0 from entry to its exit
    x0=l0['exit'][1] if l0['exit'] else ex_ms
    seg=[a for a in tk if e_ms<=a[0]<=x0]
    if seg:
        mn=min(seg,key=lambda a:a[1]); mx=max(seg,key=lambda a:a[1])
        m['mfe']=-bps(mn[1],e); m['mfe_t']=(mn[0]-e_ms)/1000
        m['mae']=bps(mx[1],e); m['mae_t']=(mx[0]-e_ms)/1000
        m['mae_L']=bps(mx[1],L); m['min_L']=bps(mn[1],L)
    # touch
    tch=next((a for a in tk if a[0]>=e_ms and a[1]<=L),None)
    m['touch_s']=(tch[0]-e_ms)/1000 if tch else None
    # take1 reach (lot0) by price
    tp1=[p for p in R['places'] if p[0]=='take1' and p[1]==0]
    m['tp1']=tp1[0][3] if tp1 else None
    m['takes0']=len(l0['takes'])
    # max pre-touch adverse
    if tch:
        pre=[a for a in tk if e_ms<=a[0]<tch[0]]
        m['mae_pre']=bps(max(a[1] for a in pre),e) if pre else 0.0
    # post-exit via per-minute arrays
    tm=R['tmin']; mm={k:(lo,hi) for k,lo,hi in tm}
    em=x0//60000
    for w in (5,15,60,240):
        lo=min((mm[k][0] for k in range(em,em+w+1) if k in mm),default=None)
        hi=max((mm[k][1] for k in range(em,em+w+1) if k in mm),default=None)
        m['post%d_lo_e'%w]=bps(lo,e) if lo else None   # vs entry (neg = price fell below entry)
        m['post%d_hi_e'%w]=bps(hi,e) if hi else None
        m['post%d_lo_L'%w]=bps(lo,L) if lo else None
        m['post%d_hi_L'%w]=bps(hi,L) if hi else None
    # first minute price<=tp1 after exit within 240m, first >= entry+... (stop)
    if m['tp1']:
        t_tp=None
        for k in range(em,em+241):
            if k in mm and mm[k][0]<=m['tp1']: t_tp=(k-em); break
        m['tp1_after_min']=t_tp
    stop=[p for p in R['places'] if p[0]=='stop' and p[1]==0]
    m['stop_px']=stop[0][3] if stop else None
    if m['stop_px']:
        t_st=None
        for k in range(em,em+241):
            if k in mm and mm[k][1]>=m['stop_px']: t_st=(k-em); break
        m['stop_after_min']=t_st
    m['kind']=R['kind']; m['pnl']=R['pnl']; m['fees']=R['fees']; m['gross']=R['gross']
    m['lots']=len(li)
    m['exit_lot0']=l0['exit'][0] if l0['exit'] else None
    return m
if __name__=='__main__':
    import json
    out={}
    for R in D:
        R['a']=analyse(R)
        out[R['i']]=metrics(R)
    json.dump(out,open('met.json','w'))
    los=[R for R in D if R['pnl']<0]
    print(len(los))
    for R in los:
        m=out[R['i']]
        print(R['i'],R['sym'][:8],fmt(R['entry_ms'])[:11],R['kind'],'%.2f'%R['pnl'],'e1 %.1f'%m['e1'],'sigd %.1f'%m['sigdist'],'touch',None if m['touch_s'] is None else round(m['touch_s'],1),'hold %.0f'%m['hold_s'],'mfe %.0f@%.0f'%(m['mfe'],m['mfe_t']),'mae %.0f'%m['mae'],'tk',m['takes0'],'p15L %.0f/%.0f'%(m['post15_lo_L'],m['post15_hi_L']),'p60L %.0f/%.0f'%(m['post60_lo_L'],m['post60_hi_L']))
