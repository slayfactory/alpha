from sim import *
from lots import lots_table
FEE_T=3.15e-4; FEE_M=1.26e-4
def lot_defs(R):
    """per lot: entry (ms,px,size_u), takes [(px,size_u)], stop px"""
    defs={}
    for role,lot,ms,px,size,note in R['fills']:
        if role in('e1','e2'): defs.setdefault(lot,{})['entry']=(ms,px,size)
    for role,lot,ms,px,size,note,aux in R['places']:
        if role.startswith('take'): defs.setdefault(lot,{}).setdefault('takes',[]).append((px,size))
        if role=='stop' and note=='entry': defs.setdefault(lot,{})['stop']=px
    for l,d in defs.items():
        d['takes'].sort(key=lambda x:-x[0])
    return defs
def simlot(R,lot,rf_bps=20.0,stop_bps=None,rs_ms=0,rk=True,lat=4,end_ms=None,hold_cap=None,thr_fn=None,pos_take=False,nx_bps=None):
    """returns dict(net,gross,kind,exit_ms,exit_px) — takes/rt/stop only (no trail)"""
    d=lot_defs(R)[lot]
    e_ms,e,size=d['entry']; L=R['L']
    stop_px=d['stop'] if stop_bps is None else int(e*(1+stop_bps/1e4))
    takes=list(d['takes']); filled=[]
    rem=size; touched=False; below=None
    tk=R['ticks']
    pending=None
    gross=0.0; fees=size/1e6*FEE_T
    i=bisect.bisect_left([a[0] for a in tk],e_ms) if 'tsx' not in R else bisect.bisect_left(R['tsx'],e_ms)
    last=None
    thr0=L+L*rf_bps/1e4
    ptm=None
    if pos_take:
        ft=[m for role,l,m,px,sz,nt in R['fills'] if role.startswith('take')]
        ptm=min(ft) if ft else None
    for j in range(i,len(tk)):
        ms,p=tk[j]; last=(ms,p)
        if end_ms and ms>end_ms: break
        if pending:
            due,kind=pending
            if ms>=due:
                xpx=p*(1+1e-4)
                gross+=rem/1e6*(e-xpx)/e; fees+=rem/1e6*FEE_T
                return {'net':gross-fees,'gross':gross,'fees':fees,'kind':kind,'exit_ms':ms,'exit_px':xpx,'rem':rem,'takes':len(filled)}
            # during delay only takes fill
            while takes and p<takes[0][0]:
                tp,sz=takes.pop(0); filled.append((tp,sz)); rem-=sz; gross+=sz/1e6*(e-tp)/e; fees+=sz/1e6*FEE_M
            continue
        if stop_px and p>=stop_px:
            pending=(ms+lat,'stop'); continue
        if nx_bps is not None and not touched and p>=e*(1+nx_bps/1e4):
            pending=(ms+lat,'nx'); continue
        while takes and p<takes[0][0]:
            tp,sz=takes.pop(0); filled.append((tp,sz)); rem-=sz; gross+=sz/1e6*(e-tp)/e; fees+=sz/1e6*FEE_M
        if rem<=0:
            return {'net':gross-fees,'gross':gross,'fees':fees,'kind':'takes','exit_ms':ms,'exit_px':None,'rem':0,'takes':len(filled)}
        if not touched and p<=L: touched=True
        if touched:
            thr = L if (rk and (filled or (ptm is not None and ms>=ptm))) else thr0
            if p>=thr:
                if below is None: below=ms
                if ms-below>=rs_ms:
                    pending=(ms+lat,'rt')
            else: below=None
    # end of data window: mark at last price (no exit)
    if last:
        xpx=last[1]
        gross+=rem/1e6*(e-xpx)/e; fees+=rem/1e6*FEE_T
    return {'net':gross-fees,'gross':gross,'fees':fees,'kind':'open','exit_ms':last[0] if last else None,'exit_px':None,'rem':rem,'takes':len(filled)}
def actual_lots(R):
    return {r['lot']:r for r in lots_table(R)}
if __name__=='__main__':
    bad=0;n=0;tot=0
    for R in D:
        if R['kind']=='trail': continue
        R['tsx']=[a[0] for a in R['ticks']]
        al=actual_lots(R)
        for lot in al:
            s=simlot(R,lot)
            n+=1
            dlt=s['net']-al[lot]['net']
            if abs(dlt)>0.02:
                bad+=1; print(R['i'],R['sym'],lot,R['kind'],'sim %.3f act %.3f'%(s['net'],al[lot]['net']),s['kind'],s['takes'])
            tot+=dlt
    print('lots',n,'bad',bad,'sum diff',round(tot,3))
