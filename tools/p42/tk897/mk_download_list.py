import os, collections
T='/data/p42-tk621'
trees={'wa':f'{T}/wa/aggtrades','wb':f'{T}/wb/aggtrades','wc':f'{T}/wc/aggtrades','n1':'/data/p42-tk700/n1/tree/aggtrades'}
dead=collections.defaultdict(set)
for w,p in trees.items():
    rp=os.path.realpath(p)
    for s in os.listdir(rp):
        d=f'{rp}/{s}'
        if not os.path.isdir(d): continue
        for f in os.listdir(d):
            fp=f'{d}/{f}'
            if f.endswith('.zip') and os.path.islink(fp) and not os.path.exists(fp):
                dead[(s,f[-14:-4])].add(w)
print('unique dead coin-days',len(dead))
size={}
for l in open(f'{T}/list/files.tsv',encoding='utf-8'):
    p=l.rstrip('\n').split('\t')
    if p[0]=='aggTrades': size[(p[1],p[2])]=(p[3],p[4])
have=lambda s,d: os.path.exists(f'/data/p42-tk686/dl/aggtrades/{s}/{s}-aggTrades-{d}.zip') and os.path.getsize(f'/data/p42-tk686/dl/aggtrades/{s}/{s}-aggTrades-{d}.zip')>0
out=[];nolist=[];reuse=0;tot=0
for (s,d) in sorted(dead):
    if (s,d) not in size: nolist.append((s,d,sorted(dead[(s,d)]))); continue
    if have(s,d) and os.path.getsize(f'/data/p42-tk686/dl/aggtrades/{s}/{s}-aggTrades-{d}.zip')==int(size[(s,d)][0]): reuse+=1; continue
    out.append('\t'.join(('aggTrades',s,d,size[(s,d)][0],size[(s,d)][1]))); tot+=int(size[(s,d)][0])
os.makedirs('/data/tk897/dlist',exist_ok=True)
open('/data/tk897/dlist/missing.tsv','w',encoding='utf-8').write('\n'.join(out)+'\n')
print('to download',len(out),round(tot/1e9,2),'GB; reuse from tk686/dl',reuse,'not in listing',len(nolist),nolist[:10])
