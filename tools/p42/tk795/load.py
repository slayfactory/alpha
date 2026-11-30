import gzip, json, datetime
D = json.load(gzip.open('collect.json.gz','rt',encoding='utf-8'))
TZ = datetime.timezone(datetime.timedelta(hours=4))
def fmt(ms): return datetime.datetime.fromtimestamp(ms/1000, TZ).strftime('%m-%d %H:%M:%S')
def bps(a,b): return (a/b-1)*1e4
