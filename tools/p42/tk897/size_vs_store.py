import struct,os
n=e=0
for l in open('/data/tk893/miss-wj/missing.tsv'):
    k,s,d,sz,_=l.rstrip('\n').split('\t')
    if k!='aggTrades': continue
    z=f'/data/p42-tk686/dl/aggtrades/{s}/{s}-aggTrades-{d}.zip'
    h=open(f'/data/p42-tk599/tick-store/{s}/{s}-{d}.tk','rb').read(16)
    n+=1; e+= struct.unpack('<Q',h[8:16])[0]==os.path.getsize(z)
print(n,e)
