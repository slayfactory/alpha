import os, sys
MAP = {"/data/p42-tk695": "/data/tk1055/r/p42-tk695", "/data/p42-tk686": "/data/tk1055/r/p42-tk686", "/data/p42-past06": "/data/tk1055/r/p42-past06", "/data/tk897": "/data/tk1055/r/tk897"}
n = dead = 0
for root in sys.argv[1:]:
    for dp, dns, fns in os.walk(root):
        for e in dns + fns:
            p = os.path.join(dp, e)
            if os.path.islink(p):
                t = os.readlink(p)
                for a, b in MAP.items():
                    if t.startswith(a + "/") or t == a:
                        os.unlink(p)
                        os.symlink(b + t[len(a):], p)
                        n += 1
                        break
                if not os.path.exists(p):
                    dead += 1
print("relinked", n, "dead", dead)
