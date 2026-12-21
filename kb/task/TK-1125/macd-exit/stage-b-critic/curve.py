import sys,csv
tab,pair=sys.argv[1],sys.argv[2]
M={r['id']:r for r in csv.DictReader(open(tab),delimiter='\t')}
P={r['cell']:r for r in csv.DictReader(open(pair),delimiter='\t')}
f=lambda r,k: float(r.get(k,0) or 0)
out=[]
for mode in ('1','2'):
    T=sorted((float(P[i]['hold_mean']),f(P[i],'c_cell'),M[i]['timer_k']) for i in M if M[i]['kind']=='t' and M[i]['mode']==mode)
    def interp(h):
        if h<=T[0][0]: return T[0][1]
        for a,b in zip(T,T[1:]):
            if h<=b[0]: return a[1]+(h-a[0])/(b[0]-a[0])*(b[1]-a[1])
        return T[-1][1]
    if mode=='1': print('timer m1 curve (k: mean hold s -> $ on common lots):',' '.join(f"{k}:{h:.1f}->{v:.0f}" for h,v,k in T))
    for i in M:
        m=M[i]
        if m['kind']!='m' or m['mode']!=mode: continue
        h=float(P[i]['hold_mean']); v=f(P[i],'c_cell')
        out.append((v-interp(h),i,m['rule'],mode,m['intrabar'],f"{m['fast']}/{m['slow']}/{m['sig']}",h,v,interp(h),f(P[i],'c_off'),m['pre']))
out.sort(reverse=True)
ab=[o for o in out if o[0]>0]
print(f"MACD cells above the timer curve of their mode at the same mean hold: {len(ab)} of {len(out)}; median residual {sorted(o[0] for o in out)[len(out)//2]:.0f}")
import collections
c=collections.Counter(); n=collections.Counter()
for o in out: n[(o[2],o[4])]+=1; c[(o[2],o[4])]+= o[0]>0
print('above by rule,intrabar:',' '.join(f"{k[0]}/i{k[1]}:{c[k]}/{n[k]}" for k in sorted(n)))
for o in out[:6]+out[-2:]: print("  resid %+.0f id %s %s m%s i%s %s hold %.1fs cell $%.0f timer-at-hold $%.0f OFF $%.0f pre=%s"%o)
for o in out:
    if o[10]=='1' and o[3]=='1': print("  pre-named resid %+.0f id %s %s m%s i%s %s hold %.1fs cell $%.0f timer $%.0f"%o[:9])
