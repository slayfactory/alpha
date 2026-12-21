import sys,csv
f=sys.argv[1]; ids=sys.argv[2].split(',')
R={r['cell']:r for r in csv.DictReader(open(f),delimiter='\t')}
g=lambda r,k: float(r.get(k,0) or 0)
print('cell | hold mean/med/p90 s | common n, cell$, off$ | lots cell>off | prot$ ptake$ oracle$ | coins gt/all, >=20 lots gt/all')
for i in ids:
    r=R[i]
    print(f"{i} | {r['hold_mean']}/{r['hold_med']}/{r['hold_p90']} | {g(r,'n_c'):.0f} {g(r,'c_cell'):.0f} {g(r,'c_off'):.0f} | {g(r,'win_n'):.0f} | {g(r,'prot'):.0f} {g(r,'ptake'):.0f} {g(r,'best'):.0f} | {r['coins_cell_gt_off']}/{r['coins']} {r['coins20_gt']}/{r['coins20']}")
for pre,name in (('oh','OFF hold bucket (<10s,<60s,<10m,<1h,<6h,>=6h)'),('ow','OFF exit kind'),('om','OFF mae bucket (<-1000,<-500,<-200,<-100,<-50,>=-50 bps)'),('sd','side'),('mo','month'),('ol','OFF lot sign')):
    tags=sorted({k[:-2] for k in R['0'] if k.startswith(pre) and k.endswith('_n') and g(R['0'],k)>0})
    print('--',name)
    for t in tags:
        print(f"  {t}: n={g(R['0'],t+'_n'):.0f} off={g(R['0'],t+'_off'):.0f} | "+' '.join(f"{i}:{g(R[i],t+'_cell'):.0f}" for i in ids if i!='0'))
