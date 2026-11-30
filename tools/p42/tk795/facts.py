import sys, json
sys.path.insert(0,'.')
from wsim import *
from met import metrics
from an import analyse
from lots import lots_table
def sigdist(R):
    z=R['zone_dist']; return int(z.split('signal dist_e8=')[1])/1e8*1e4  # bps
def run():
    out={}
    for R in D:
        R['tsx']=[a[0] for a in R['ticks']]
        a=analyse(R); R['a']=a
        m=metrics(R); m['sigdist']=sigdist(R)
        m['mfp']=a['min_from_pivot']; m['mfs']=a['min_from_set']; m['nmem']=a['n_mem']
        al=actual_lots(R)
        m['lot_net']={l:round(v['net'],3) for l,v in al.items()}
        m['lot_gross']={l:round(v['gross'],3) for l,v in al.items()}
        m['lot_fee']={l:round(v['fees'],3) for l,v in al.items()}
        if R['kind']!='trail':
            base=sum(simlot(R,l)['net'] for l in al)
            def d(**kw): return round(sum(simlot(R,l,**kw)['net'] for l in al)-base,3)
            m['w']={'pos':d(pos_take=True),'rf0':d(rf_bps=0.0),'rf5':d(rf_bps=5),'rf10':d(rf_bps=10),'rf15':d(rf_bps=15),'rf30':d(rf_bps=30),'rs5':d(rs_ms=5000),'nx300':d(nx_bps=300),'nx150':d(nx_bps=150)}
        out[R['i']]=m
    json.dump(out,open('facts.json','w'))
if __name__=='__main__': run()
