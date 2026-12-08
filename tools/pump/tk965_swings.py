# TK-965 critic: FIGHT swing durations / sizes vs template holds (mark 1m klines, srv /data/tk965/raw/vision). Run on srv: python3 tk965_swings.py
import zipfile,glob,io,csv,math,statistics as st
rows=[]
for f in sorted(glob.glob('/data/tk965/raw/vision/markPriceKlines/FIGHTUSDT-1m-*.zip')):
    z=zipfile.ZipFile(f); r=csv.reader(io.TextIOWrapper(z.open(z.namelist()[0])))
    next(r)
    for x in r: rows.append((int(x[0])//1000,float(x[2]),float(x[3]),float(x[4])))
import datetime as dt
ts=lambda s: int(dt.datetime(*s,tzinfo=dt.timezone.utc).timestamp())
w0,w1=ts((2026,11,28,22)),ts((2026,12,3,8))
lead=ts((2026,11,28,10))
R=[r for r in rows if lead<=r[0]<w1]
W=[r for r in R if r[0]>=w0]
c=[r[3] for r in W]; t=[r[0] for r in W]
print('W minutes',len(W),'hours',(w1-w0)/3600)
print('HOLD %.1f%%  max %.4g min %.4g  peak/start %.1f%%  end/peak %.1f%%'%(100*(c[-1]/c[0]-1),max(c),min(c),100*(max(c)/c[0]-1),100*(c[-1]/max(c)-1)))
# sigma5
lr=[math.log(R[i][3]/R[i-1][3]) for i in range(1,len(R))]
off=len(R)-len(W)
sig=[]
for i in range(len(W)):
    j=off+i-1; seg=lr[max(0,j-60):j]
    if len(seg)>=30: sig.append(max(st.pstdev(seg)*math.sqrt(5),0.002))
q=lambda a,p: sorted(a)[int(p*(len(a)-1))]
print('sigma5 (1R at k_sl 1) median %.2f%% p10 %.2f%% p90 %.2f%%'%(100*q(sig,.5),100*q(sig,.1),100*q(sig,.9)))
def zigzag(th):
    piv=[(0,c[0])]; d=0; ext=0
    for i in range(1,len(c)):
        if d>=0 and c[i]>c[ext] or d<=0 and c[i]<c[ext]:
            ext=i
        if d==0:
            if c[i]/c[0]-1>=th: d=1;ext=i
            elif 1-c[i]/c[0]>=th: d=-1;ext=i
            continue
        if d==1 and c[i]<=c[ext]*(1-th): piv.append((ext,c[ext])); d=-1; ext=i
        elif d==-1 and c[i]>=c[ext]*(1+th): piv.append((ext,c[ext])); d=1; ext=i
    piv.append((ext,c[ext]))
    return piv
def best_sub(a,b,up,H):
    # best move in direction within <=H minutes inside [a,b]
    best=0
    for i in range(a,b):
        for j in range(i+1,min(b,i+H)+1):
            m=(c[j]/c[i]-1) if up else (1-c[j]/c[i])
            if m>best: best=m
    return best
for th in (.03,.05,.10,.20):
    p=zigzag(th); legs=[]
    for k in range(1,len(p)):
        a,pa=p[k-1]; b,pb=p[k]; up=pb>pa
        size=abs(pb/pa-1); dur=b-a
        # max adverse retrace inside the leg (from running extreme)
        ext=c[a]; dd=0
        for i in range(a,b+1):
            if up: ext=max(ext,c[i]); dd=max(dd,1-c[i]/ext)
            else: ext=min(ext,c[i]); dd=max(dd,c[i]/ext-1)
        s=sig[min(a,len(sig)-1)]
        legs.append((up,size,dur,dd,s,best_sub(a,b,up,60)/size if size else 0))
    up=[l for l in legs if l[0]]; dn=[l for l in legs if not l[0]]
    durs=[l[2] for l in legs]; sz=[l[1] for l in legs]
    print(f'zigzag {th:.0%}: legs {len(legs)} (up {len(up)} dn {len(dn)}); dur min median {q(durs,.5)} p90 {q(durs,.9)} max {max(durs)}; size median {100*q(sz,.5):.1f}% p90 {100*q(sz,.9):.1f}%; legs <=60min {sum(d<=60 for d in durs)}; '
          f'retrace in leg median {100*q([l[3] for l in legs],.5):.1f}% p90 {100*q([l[3] for l in legs],.9):.1f}%; retrace>2R(k_sl2) {sum(l[3]>2*l[4] for l in legs)}/{len(legs)}; best60/leg median {q([l[5] for l in legs],.5):.2f}; sum|legs| {100*sum(sz):.0f}%')
# trend capture with H<=60 chained: return in up-direction per 60-min block
for H in (5,15,60,240,720):
    blocks=[c[min(i+H,len(c)-1)]/c[i]-1 for i in range(0,len(c)-1,H)]
    print(f'H {H}: blocks {len(blocks)}, sum of positive-block returns {100*sum(b for b in blocks if b>0):.0f}%, round-trip cost at ~10 bps each {len(blocks)*0.1:.0f}% if always in')
