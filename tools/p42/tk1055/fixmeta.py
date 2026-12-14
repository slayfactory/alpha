# TK-1055: restore the mtime (ns) of the restored aggTrades zips to the value recorded in the tick-store header (the store key = size + mtime of the zip; sftp keeps whole seconds only). Own copies only; size mismatches are reported, never touched.
import os, struct, sys
STORE = "/data/p42-tk599/tick-store"
fixed = same = nostore = badsize = 0; ex = []
for root in sys.argv[1:]:
    for sym in sorted(os.listdir(root)):
        for z in os.listdir(f"{root}/{sym}"):
            if not z.endswith(".zip") or "-aggTrades-" not in z:
                continue
            date = z.rsplit("-aggTrades-", 1)[1][:-4]
            tk = f"{STORE}/{sym}/{sym}-{date}.tk"
            if not os.path.exists(tk):
                nostore += 1; continue
            h = open(tk, "rb").read(32)
            size, ms, mns = struct.unpack_from("<Q", h, 8)[0], struct.unpack_from("<Q", h, 16)[0], struct.unpack_from("<I", h, 24)[0]
            p = f"{root}/{sym}/{z}"
            st = os.stat(p)
            if st.st_size != size:
                badsize += 1; ex.append((p, st.st_size, size)); continue
            if st.st_mtime_ns == ms * 1_000_000_000 + mns:
                same += 1; continue
            tgt = os.path.realpath(p)
            os.utime(tgt, ns=(st.st_atime_ns, ms * 1_000_000_000 + mns))
            fixed += 1
print("same", same, "fixed", fixed, "no store file", nostore, "size mismatch", badsize, ex[:5])
