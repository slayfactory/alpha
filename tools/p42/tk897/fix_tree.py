import os, struct, shutil, sys, json
win, src, dst = sys.argv[1:4]
S='/data/p42-tk599/tick-store'
src=os.path.realpath(src)
shutil.rmtree(dst, ignore_errors=True); os.makedirs(dst)
dead=fixed=nofile=0; szeq=szne=0; ne=[]
for s in sorted(os.listdir(src)):
    d=f'{src}/{s}'
    if not os.path.isdir(d): continue
    os.makedirs(f'{dst}/{s}')
    for f in os.listdir(d):
        fp=f'{d}/{f}'; out=f'{dst}/{s}/{f}'
        if f.endswith('.zip') and os.path.islink(fp) and not os.path.exists(fp):
            dead+=1; day=f[-14:-4]
            for c in (f'/data/tk897/dl/aggtrades/{s}/{f}', f'/data/p42-tk686/dl/aggtrades/{s}/{f}'):
                if os.path.exists(c) and os.path.getsize(c)>0: break
            else: nofile+=1; continue
            os.symlink(c,out); fixed+=1
            tk=f'{S}/{s}/{s}-{day}.tk'
            if os.path.exists(tk):
                sz=struct.unpack('<Q',open(tk,'rb').read(16)[8:16])[0]
                if sz==os.path.getsize(c): szeq+=1
                else: szne+=1; ne.append((s,day,sz,os.path.getsize(c)))
        else:
            os.symlink(os.readlink(fp) if os.path.islink(fp) else fp, out)
print(win,'dead',dead,'fixed',fixed,'no downloaded file',nofile,'size == store header',szeq,'differs',szne,ne[:5])
