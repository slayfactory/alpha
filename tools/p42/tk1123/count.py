import csv,collections,random,statistics as st,sys
rows=list(csv.DictReader(open('docs/research/reviews/tk1001-critic-2026-12-11/critic_trades.csv')))
for r in rows:
    r['pct']=float(r['pct']); r['m']=r['day'][:7]; r['hold']=float(r['hold_min'])
    try: r['rng']=float(r['rng24'])
    except: r['rng']=None
P=[r['pct'] for r in rows]; n=len(P)
cls=collections.Counter(r['class'] for r in rows)
mean={c:st.mean([r['pct'] for r in rows if r['class']==c]) for c in cls}
rate={c:cls[c]/n for c in cls}
print('pooled n',n,'mean/trade %.4f sd %.4f'%(st.mean(P),st.pstdev(P)),'rates',{c:round(rate[c],4) for c in cls},'means',{c:round(mean[c],3) for c in mean})
months=sorted(set(r['m'] for r in rows))
print('\n1) decomposition vs pooled odds (pp of deposit): N, expected net, actual, gap = count effect (stops, small, wins) + size effect (L,S,W)')
def dec(sel,label):
    N=len(sel); exp=N*st.mean(P); act=sum(r['pct'] for r in sel); out=[label,'N=%d'%N,'exp %+.2f'%exp,'act %+.2f'%act,'gap %+.2f'%(act-exp)]
    for c in ('stop','small','win'):
        v=[r['pct'] for r in sel if r['class']==c]
        cnt=(len(v)-N*rate[c])*mean[c]; siz=sum(v)-len(v)*mean[c]
        out.append('%s n %d (exp %.1f) count %+.2f size %+.2f'%(c,len(v),N*rate[c],cnt,siz))
    print(' | '.join(out))
for m in months[:5]: dec([r for r in rows if r['m']==m],m)
dec([r for r in rows if r['m'] in ('2025-08','2025-09','2025-10')],'Aug-Oct25')
dec([r for r in rows if r['m'] in ('2025-11','2025-12')],'Nov-Dec25')
print('\n2) variance share of the month result by vessel (pooled per-trade): ')
mu=st.mean(P); var=st.pvariance(P)
for c in cls:
    s=sum((r['pct']-mu)**2 for r in rows if r['class']==c)/n
    print(c,'share of variance %.1f %%'%(100*s/var))
print('\n3) bootstrap months: k x trades a month at pooled odds (iid draws), month N=38*k; mean, sd, P(>=3), P(<0), P(most: >=9 of 16 months >=3)')
random.seed(1123)
def sim(pop,N,B=40000,add=None):
    res=[]
    for _ in range(B):
        s=sum(random.choice(pop) for _ in range(N))
        res.append(s)
    return res
def rep(label,res):
    p3=sum(x>=3 for x in res)/len(res); p0=sum(x<0 for x in res)/len(res)
    # P(>=9 of 16 months >=3) binomial
    from math import comb
    pm=sum(comb(16,k)*p3**k*(1-p3)**(16-k) for k in range(9,17))
    pm12=sum(comb(16,k)*p3**k*(1-p3)**(16-k) for k in range(12,17))
    print('%-42s mean %+.2f sd %.2f P(>=3%%) %.0f%% P(<0) %.0f%% P(>=9 of 16) %.0f%% P(>=12 of 16) %.0f%%'%(label,st.mean(res),st.pstdev(res),100*p3,100*p0,100*pm,100*pm12))
for k in (1,1.5,2,3,4):
    rep('trades x%.1f (N=%d)'%(k,round(38*k)),sim(P,round(38*k)))
print('\n4) same N=38, a vessel changed (never-errs arithmetic, not a rule):')
def mod(f): return [f(r) for r in rows]
rep('base',sim(P,38))
rep('all stops -> 0 (stop ceiling)',sim(mod(lambda r:0 if r['class']=='stop' else r['pct']),38))
rep('half of stops -> 0',sim([ (0 if (r['class']=='stop' and i%2==0) else r['pct']) for i,r in enumerate(sorted(rows,key=lambda r:(r['class'],r['day'])))],38))
rep('all small -> 0 (small ceiling)',sim(mod(lambda r:0 if r['class']=='small' else r['pct']),38))
rep('wins x1.5',sim(mod(lambda r:1.5*r['pct'] if r['class']=='win' else r['pct']),38))
rep('wins x2',sim(mod(lambda r:2*r['pct'] if r['class']=='win' else r['pct']),38))
print('\n5) wide coins (rng24>=35.1) by month: n, stops, sum; calm beside')
tot=collections.defaultdict(lambda:[0,0,0.0,0,0,0.0]); 
for r in rows:
    if r['rng'] is None: continue
    t=tot[r['m']]
    if r['rng']>=35.1: t[0]+=1; t[1]+=r['class']=='stop'; t[2]+=r['pct']
    else: t[3]+=1; t[4]+=r['class']=='stop'; t[5]+=r['pct']
for m in months: t=tot[m]; print(m,'wide n %d stops %d sum %+.2f | calm n %d stops %d sum %+.2f'%tuple(t))
W=[r['pct'] for r in rows if r['rng'] is not None and r['rng']>=35.1]
print('wide pooled n',len(W),'sum %.2f'%sum(W),'mean %.3f sd %.3f'%(st.mean(W),st.pstdev(W)))
rep('wide only (N=12.5/month)',sim(W,12)+sim(W,13))
print('\n6) deposit busy time: hold hours by month / 720 h; setups overlap')
h=collections.defaultdict(float)
for r in rows: h[r['m']]+=r['hold']/60
print(' '.join('%s %.1fh'%(m[2:],h[m]) for m in months)); print('total %.1f h of %d days = %.2f %% busy'%(sum(h.values()),497,100*sum(h.values())/(497*24)))
