from sim import *
import collections
MK=1.4; TK=6.3  # bps fee after 10% rebate? taker 3.5*0.9=3.15 per side ; maker 1.4*0.9=1.26
def lot_pnl(R):
    out=[]
    li=lot_info(R)
    for lot,d in li.items():
        e_ms,e=d['entry']
        legs=[]
        for ms,px,role in d['takes']:
            legs.append(('tp',px,ms))
        # sizes from fills
        sz={}
        for role,l,ms,px,size,note in R['fills']:
            if l!=lot or role in('e1','e2'): continue
            legs.append((role,px,ms,size))
        out.append((lot,e_ms,e))
    return out
def lots_table(R):
    rows=[]
    ent={}
    for role,l,ms,px,size,note in R['fills']:
        if role in('e1','e2'): ent[l]=(ms,px,size,role)
    for l,(ems,epx,esz,erole) in ent.items():
        g=0;f=0;exits=[]
        f+=esz/1e6*3.15e-4  # taker entry
        for role,l2,ms,px,size,note in R['fills']:
            if l2!=l or role in('e1','e2'): continue
            g+=size/1e6*(epx-px)/epx
            maker=role.startswith('take')
            f+=size/1e6*(1.26e-4 if maker else 3.15e-4)
            exits.append((role,round(bps(px,epx),1),size/1e6))
        rows.append({'lot':l,'role':erole,'entry':epx,'e_ms':ems,'gross':g,'fees':f,'net':g-f,'exits':exits})
    return rows
if __name__=='__main__':
    tot=collections.defaultdict(lambda:[0,0.0,0.0,0.0])
    chk=0
    for R in D:
        rows=lots_table(R)
        s=sum(r['net'] for r in rows)
        chk+=abs(s-R['pnl'])
        for r in rows:
            k=(r['lot'],R['kind'])
            t=tot[k];t[0]+=1;t[1]+=r['gross'];t[2]+=r['fees'];t[3]+=r['net']
    print('chk sum abs diff',round(chk,3))
    for k in sorted(tot): print(k,tot[k][0],'gross %.2f fees %.2f net %.2f'%tuple(tot[k][1:]))
    a=sum(v[3] for v in tot.values()); print('total',round(a,2))
