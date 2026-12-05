import pandas as pd, numpy as np
pd.set_option('display.width',250); pd.set_option('display.max_columns',50)
d=pd.read_csv('/data/tk888/line.csv')
d['ent']=pd.to_datetime(d.ent_ms,unit='ms')+pd.Timedelta(hours=4)
d['ext']=pd.to_datetime(d.ext_ms,unit='ms')+pd.Timedelta(hours=4)
print(d.kind.value_counts().to_dict())
cols=['w','sym','ent','ext','kind','level','takes','pnl_line','size','net_x5','gross','fees','mfe','mae']
print(d[d.pnl_line<-30][cols].to_string())
print(d.groupby('kind').pnl_line.agg(['count','sum','mean']))
