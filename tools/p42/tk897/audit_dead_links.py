import os, struct, sys
T='/data/p42-tk621'
wins={w:f'{T}/{w}/aggtrades' for w in ['m01','m02','m03','m04','m05','m06','wa','wb','wc','n1']}
wins['fwd']='/data/tk855/bot/tree/aggtrades'
wins['m06_rebuilt']='/data/p42-tk686/wj/aggtrades'
for w,p in wins.items():
    rp=os.path.realpath(p)
    tot=dead=0; days={}; syms=set(); tgt={}
    for s in os.listdir(rp):
        d=f'{rp}/{s}'
        if not os.path.isdir(d): continue
        for f in os.listdir(d):
            if not f.endswith('.zip'): continue
            tot+=1
            fp=f'{d}/{f}'
            if os.path.islink(fp) and not os.path.exists(fp):
                dead+=1; syms.add(s); dd=f[-14:-4]; days[dd]=days.get(dd,0)+1
                t=os.readlink(fp); k='/'.join(t.split('/')[:4]); tgt[k]=tgt.get(k,0)+1
    print(w,rp,'files',tot,'dead',dead,'coins',len(syms),'days',(min(days),max(days),len(days)) if days else None,tgt)
