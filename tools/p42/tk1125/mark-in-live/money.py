import csv,os
W='/dev/shm/tk1125-mark-in-live/site'
keep='end_usd gain_pct dd_usd dd_pct sharpe trades won plus_over_minus worst_pct mfe_pct_dep mae_pct_dep oct_usd nov_usd dec_usd long_usd short_usd'.split()
print('\t'.join(['set','cell','deposit','grids']+keep+['worst_lot_usd']))
for st in ('fine','all'):
    for cell,name in (('3404','live'),('3611','a'),('3612','b'),('3613','c')):
        for dep,d in (('fixed','f1'),('reinvest','r1/last')):
            p=f'{W}/{st}/{cell}/{d}/money.tsv'
            if not os.path.exists(p): continue
            rows=[r for r in csv.DictReader(open(p),delimiter='\t') if r['price']=='cut_own']
            worst=min(float(r['usd_real']) for r in csv.DictReader(open(f'{W}/{st}/{cell}/{d}/lots.tsv'),delimiter='\t') if r['coin']!='LYNUSDT')
            vals=[sum(float(r[k]) for r in rows)/len(rows) for k in keep]
            print('\t'.join([st,name,dep,str(len(rows))]+[f'{v:.4f}' for v in vals]+[f'{worst:.2f}']))
