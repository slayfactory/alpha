# Runs on the bot's machine as root: asks the exchange for the day's orders of the named coins. Never prints the key.
import hashlib,hmac,json,sys,time,urllib.request
k,s=open('/home/bot/bot.key').read().split()[:2]
for coin in sys.argv[2:]:
    q=f'symbol={coin}&startTime={sys.argv[1]}&limit=1000&recvWindow=5000&timestamp={int(time.time()*1000)}'
    q+='&signature='+hmac.new(s.encode(),q.encode(),hashlib.sha256).hexdigest()
    r=urllib.request.urlopen(urllib.request.Request('https://fapi.binance.com/fapi/v1/allOrders?'+q,headers={'X-MBX-APIKEY':k}),timeout=10)
    for o in json.load(r): print(json.dumps(o,separators=(',',':'),ensure_ascii=False))
