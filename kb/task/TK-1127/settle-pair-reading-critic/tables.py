# TK-1127 / H-578 critic of the reading: counts over the committed tables (grouping and adding only).
#   python tables.py <folder settle-pair/past-read>
import csv,sys,collections,math
sys.stdout.reconfigure(encoding='utf-8')
B=sys.argv[1]+'/'
rd=lambda f:list(csv.DictReader(open(B+f,encoding='utf-8'),delimiter='\t'))
F=float
rows=collections.defaultdict(dict)
for r in rd('rows.tsv'): rows[r['variant']][(r['coin'],r['T_utc'])]=r
sp=collections.defaultdict(dict)
for r in rd('split.tsv'): sp[r['variant']][(r['coin'],r['T_utc'])]=r
se={(r['coin'],r['T_utc']):r for r in rd('settle.tsv')}
ix={(r['coin'],r['T_utc']):r for r in rd('index.tsv')}
mi=collections.defaultdict(list)
for r in rd('minutes.tsv'): mi[(r['coin'],r['T_utc'])].append(r)
K=list(rows['x8 base'])
def t95(v):
    z=1.6448536269514722
    return z+(z**3+z)/(4*v)+(5*z**5+16*z**3+3*z)/(96*v*v)
def T(d):
    o=collections.OrderedDict()
    for k in sorted(d,key=lambda k:k[1]): o[k[1]]=o.get(k[1],0)+d[k]
    return o
def stat(d,name=''):
    b=list(T(d).values()); n=len(b); s=sum(b); m=s/n
    e=(sum((x-m)**2 for x in b)/(n-1)/n)**.5
    cum=pk=dd=0
    for x in b:
        cum+=x; pk=max(pk,cum); dd=max(dd,pk-cum)
    print(f"{name:34} n {len(d)}/{n} sum {s:8.1f} noBest {s-max(b):8.1f} mean {m:6.2f} m-t*e {m-t95(n-1)*e:7.2f} T>0 {sum(x>0 for x in b)} c>0 {sum(x>0 for x in d.values())} worstT {min(b):7.1f} worstC {min(d.values()):7.1f} dd {dd:6.1f}")
    return b
def pnl(v,ks=None): return {k:F(rows[v][k]['pnl_usd']) for k in (ks or K)}
for v in rows: stat(pnl(v),v)
print('--- decomposition by side')
def parts(v):
    out={}
    for k in K:
        l=F(rows[v+' long_only'][k]['pnl_usd']); s=F(rows[v+' short_only'][k]['pnl_usd']); r=rows[v+' base'][k]
        e=(F(r['entry_long'])+F(r['entry_short']))/2; q=500/e; S=F(se[k]['settle_price'])
        # hold-only result of each leg
        hl=q*(S-F(r['entry_long']))-q*(F(r['entry_long'])+S)*.00035
        hs=q*(F(r['entry_short'])-S)-q*(F(r['entry_short'])+S)*.00035
        out[k]=dict(sell=l-hl,buy=s-hs,hold=hl+hs,hl=hl,hs=hs,base=F(r['pnl_usd']),drift=q*(e-S))
    return out
for v in('x3','x8'):
    p=parts(v)
    for c in ('sell','buy','hold','hl','hs','drift','base'):
        stat({k:p[k][c] for k in K},v+' '+c)
    print('check',max(abs(p[k]['sell']+p[k]['buy']+p[k]['hold']-p[k]['base']) for k in K))
    print('sell fills',sum(F(rows[v+' base'][k]['up_filled'])>0 for k in K),'plus',sum(p[k]['sell']>0 for k in K),'buy fills',sum(F(rows[v+' base'][k]['dn_filled'])>0 for k in K),'plus',sum(p[k]['buy']>0 for k in K))
    d={'u':0,'d':0}
print('drift down contracts',sum(p[k]['drift']>0 for k in K),'top drift',sorted(((round(p[k]['drift']),k[0]) for k in K),reverse=True)[:10])
nf=[k for k in K if F(rows['x8 base'][k]['up_filled'])==0 and F(rows['x8 base'][k]['dn_filled'])==0]
fl=[k for k in K if k not in nf]
P=pnl('x8 base')
print('no fill',len(nf),sum(P[k] for k in nf),'mean',sum(P[k] for k in nf)/len(nf),'worst',min(P[k] for k in nf))
w=[P[k] for k in fl if P[k]>0]; l=[P[k] for k in fl if P[k]<=0]
print('fill',len(fl),'wins',len(w),sum(w),sum(w)/len(w),'loss',len(l),l)
al=[x for x in P.values() if x<=0]; print('all losses',len(al),sum(al),'win/loss per contract',sum(w)/len(w),sum(al)/len(al))
tf={k[1] for k in fl}; bt=T(P); print('T with fill',len(tf),'above zero',sum(bt[t]>0 for t in tf),'sum',sum(bt[t] for t in tf))
print('T losses',[(t[:10],round(x,1)) for t,x in bt.items() if x<-5])
for v in('x2 base','x3 base','x5 base','x12 base'):
    P2=pnl(v); f=[k for k in K if F(rows[v][k]['up_filled'])>0 or F(rows[v][k]['dn_filled'])>0]
    print(v,'fills',len(f),'above zero',sum(P2[k]>0 for k in f))
P=pnl('x8 base'); s=sp['x8 base']
D={k:F(s[k]['distance_usd']) for k in K}; R={k:F(s[k]['f_running_usd']) for k in K}; C={k:F(s[k]['entry_fees_funding_usd']) for k in K}
stat({k:D[k]+C[k] for k in K},'distance+costs (cover ideal)')
stat({k:D[k]+C[k]+min(R[k],0) for k in K},'running plus cut to 0 (ADL at F)')
print('running plus',sum(x for x in R.values() if x>0),'minus',sum(x for x in R.values() if x<0))
stat({k:(0 if abs(F(ix[k]['move_over_the_hour_pct']))>20 else P[k]) for k in K},'index move>20% contracts zero')
print([(k[0],ix[k]['move_over_the_hour_pct'],P[k]) for k in K if abs(F(ix[k]['move_over_the_hour_pct']))>20])
print('--- settle at average')
A={}
for k in K:
    r=rows['x8 base'][k]; e=(F(r['entry_long'])+F(r['entry_short']))/2; q=500/e
    net=F(r['dn_filled'])-F(r['up_filled'])   # long minus short left
    A[k]=P[k]+net*q*(F(se[k]['index_average'])-F(se[k]['settle_price']))
stat(A,'all at average'); print([(k[0],round(P[k]),round(A[k])) for k in K if abs(A[k]-P[k])>5]); print('losses at avg',[(k[0],round(A[k],1)) for k in K if A[k]<-5])
print('contracts above zero at avg',sum(x>0 for x in A.values()))
print('--- entry cost')
late={k for k in K if max(int(se[k]['late_buy_s']),int(se[k]['late_sell_s']))>0}
print('late>0',len(late))
sprd={k:(F(rows['x8 base'][k]['entry_long'])/F(rows['x8 base'][k]['entry_short'])-1)*100 for k in K}
on=[k for k in K if k not in late]
xs=sorted(sprd[k] for k in on); print('on time n',len(on),'mean spread %',sum(xs)/len(xs),'q',xs[len(xs)//4],xs[len(xs)//2],xs[3*len(xs)//4],xs[-1],'zero',sum(x==0 for x in xs))
xl=sorted(sprd[k] for k in late); print('late mean',sum(xl)/len(xl),'zero',sum(x==0 for x in xl))
m=sum(xs)/len(xs)
for add in(0,m,.5,1,1.5,2,3): stat({k:P[k]-(5*add if k in late else 0) for k in K},f'late entries +{add:.2f}% spread')
for add in(.5,1,1.3,2,2.6): stat({k:P[k]-5*add for k in K},f'all entries +{add:.2f}% spread')
print('--- time');
def grp(f):
    g=collections.OrderedDict()
    for k in sorted(K,key=lambda k:k[1]): g.setdefault(f(k),[]).append(k)
    return g
fl={k for k in K if F(rows['x8 base'][k]['up_filled'])+F(rows['x8 base'][k]['dn_filled'])>0}
for nm,f in(('half',lambda k:k[1][:4]+('a' if int(k[1][5:7])<=6 else 'b')),('window',lambda k:se[k]['window_min']),('month',lambda k:k[1][:7])):
    for g,ks in grp(f).items(): print(nm,g,'c',len(ks),'T',len({k[1] for k in ks}),'filled',len(set(ks)&fl),'$',round(sum(P[k] for k in ks),1),'per c',round(sum(P[k] for k in ks)/len(ks),1),'per filled',round(sum(P[k] for k in ks if k in fl)/max(1,len(set(ks)&fl)),1))
M={}
for k in K: M[k[1][:7]]=M.get(k[1][:7],0)+P[k]
tot=sum(P.values()); print('months with',len(M),'above',sum(x>0 for x in M.values()),'best',max(M.items(),key=lambda x:x[1]),'share',max(M.values())/tot)
b=sorted(T(P).values(),reverse=True); c=0
for i,x in enumerate(b,1):
    c+=x
    if tot-c<=0: print('T to remove until zero',i); break
c=sorted(P.values(),reverse=True); print('top10 contracts',sum(c[:10])/tot,'top 1/2/3',c[0]/tot,sum(c[:2])/tot,sum(c[:3])/tot)
print('last quarter 2025-10..12',sum(P[k] for k in K if k[1]>='2025-10')/tot,'last quarter of span(>=2025-06-18)',sum(P[k] for k in K if k[1]>='2025-06-18')/tot)
for nm,ks in(('30-min avg',[k for k in K if se[k]['window_min']=='30']),('60',[k for k in K if se[k]['window_min']=='60'])): stat({k:P[k] for k in ks},nm)
for nm,vs in(('three parts 5/8/12',('x5 base','x8 base','x12 base')),('three parts 3/5/8',('x3 base','x5 base','x8 base'))): stat({k:sum(pnl(v)[k] for v in vs)/3 for k in K},nm)
print('--- short alone'); so=pnl('x8 short_only'); pl=P
print('short only filled',sum(F(rows['x8 short_only'][k]['dn_filled'])>0 for k in K),'losses<-20',sum(x<-20 for x in so.values()),'pair losses<-20',sum(x<-20 for x in P.values()))
for v in('x8 base','x8 short_only','x8 long_only','x3 base'):
    print(v,'against max',max(F(rows[v][k]['against_pct']) for k in K),'need max',max(F(rows[v][k]['need_usd']) for k in K),'n against>10',sum(F(rows[v][k]['against_pct'])>10 for k in K))
for nm,ks in(('filled contracts',fl),('unfilled',set(K)-fl)): print(nm,'short',round(sum(so[k] for k in ks)),'pair',round(sum(P[k] for k in ks)))
print('ban lead min',collections.Counter(int((__import__('datetime').datetime.fromisoformat(se[k]['T_utc'])-__import__('datetime').datetime.fromisoformat(se[k]['ban_utc'])).total_seconds()//60) for k in K))
from datetime import datetime as dt
ld=sorted((dt.fromisoformat(se[k]['ban_utc'])-dt.fromisoformat(se[k]['post_utc'])).total_seconds()/3600 for k in K); print('hours post to ban min/med/max',ld[0],ld[42],ld[-1])
P=pnl('x8 base'); so=pnl('x8 short_only'); lo=pnl('x8 long_only')
a=T(P); b=T(so)
def corr(x,y):
    mx,my=sum(x)/len(x),sum(y)/len(y); return sum((p-mx)*(q-my) for p,q in zip(x,y))/(sum((p-mx)**2 for p in x)*sum((q-my)**2 for q in y))**.5
print('corr T pair vs short',corr(list(a.values()),list(b.values())))
for nm in('60','30'):
    ks=[k for k in K if se[k]['window_min']==nm]; m=sorted(abs(F(ix[k]['move_over_the_hour_pct'])) for k in ks); st=sorted(F(ix[k]['largest_minute_step_pct']) for k in ks)
    print(nm,'median |index move hour|',m[len(m)//2],'median largest step',st[len(st)//2])
fl=[k for k in K if F(rows['x8 base'][k]['up_filled'])+F(rows['x8 base'][k]['dn_filled'])>0]
for lo_,hi in((0,3),(3,8),(8,15),(15,100)):
    ks=[k for k in K if lo_<=abs(F(ix[k]['move_over_the_hour_pct']))<hi]
    print('index hour move',lo_,hi,'c',len(ks),'filled',len(set(ks)&set(fl)),'$',round(sum(P[k] for k in ks),1),'short alone',round(sum(so[k] for k in ks),1), 'in 30min era',len([k for k in ks if se[k]['window_min']=='30']))
print('fell',sum(F(ix[k]['move_over_the_hour_pct'])<0 for k in K),'pair $ in fell',sum(P[k] for k in K if F(ix[k]['move_over_the_hour_pct'])<0),'rose',sum(P[k] for k in K if F(ix[k]['move_over_the_hour_pct'])>=0))
fm=[]
for k in K:
    r=rows['x8 base'][k]
    for c in('up_first_min','dn_first_min'):
        if r[c]!='-': fm.append(-int(r[c]))
print('first fills by minute before T',sorted(fm,reverse=True),'in first 6',sum(x>=25 for x in fm),len(fm))
wins=[x for k,x in P.items() if x>0]; print('avg plus',sum(wins)/len(wins),'median',sorted(wins)[len(wins)//2])
print('periods: pair/short', {h:(round(sum(P[k] for k in K if f(k))),round(sum(so[k] for k in K if f(k)))) for h,f in (('60',lambda k:se[k]['window_min']=='60'),('30',lambda k:se[k]['window_min']=='30'),('<6.8.25',lambda k:k[1]<'2025-08-06'),('>=',lambda k:k[1]>='2025-08-06'))})
stat({k:P[k] for k in K if k[0]!='AMB'},'no AMB'); stat({k:so[k] for k in K if k[0]!='AMB'},'short no AMB')
srt=sorted(so.values(),reverse=True); print('short top10 share',sum(srt[:10])/sum(srt),'top1',srt[0])
cc=collections.Counter(k[1] for k in K); print('contracts per T',sorted(cc.values(),reverse=True)[:8])
ks=[k for k in K if se[k]['window_min']=='30' and k[1]<'2025-08-06']; stat({k:P[k] for k in ks},'30-min average before 6.08.2025')
stat({k:P[k] for k in K if k[1]>='2025-08-06'},'from 6.08.2025')
