from load import *
import bisect
RT_PM=200
def lot_info(R):
    """per lot: entry (ms,px), take fills [(ms,px)], exit (role,ms,px)"""
    lots={}
    for role,lot,ms,px,size,note in R['fills']:
        d=lots.setdefault(lot,{'entry':None,'takes':[],'exit':None})
        if role in('e1','e2'): d['entry']=(ms,px)
        elif role.startswith('take'): d['takes'].append((ms,px,role))
        elif role in('rt','stop'): d['exit']=(role,ms,px,note)
    return lots
def predict_rt(R,lot):
    """first-opportunity rt trigger for lot per rules (touch=price<=L, thr=L+0.2% before first take else L)"""
    L=R['L']; li=lot_info(R)[lot]
    e_ms=li['entry'][0]
    tk=R['ticks']
    t_take=min([m for m,_,_ in li['takes']], default=None)
    touched=None
    thr0=L+L*RT_PM//100000
    for ms,p in tk:
        if ms<e_ms: continue
        if touched is None and p<=L: touched=ms
        if touched is None: continue
        thr = L if (t_take is not None and ms>=t_take) else thr0
        if p>=thr: return ms,p,touched,thr
    return None,None,touched,thr0
if __name__=='__main__':
    n=0;bad=[]
    for R in D:
        li=lot_info(R)
        for lot,d in li.items():
            if d['exit'] and d['exit'][0]=='rt':
                n+=1
                ms,p,tch,thr=predict_rt(R,lot)
                act=d['exit'][1]-4
                if ms is None or abs(ms-act)>2:
                    bad.append((R['i'],R['sym'],lot,ms-act if ms else None,p,d['exit'][2],thr,tch))
    print('rt lots',n,'mismatch',len(bad))
    for b in bad[:40]: print(b)
