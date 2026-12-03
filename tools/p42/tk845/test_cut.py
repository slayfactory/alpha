#!/usr/bin/env python3
"""TK-845: test of the two cutting functions of gatec_run.py (cut_zip: trades with transact_time <= cut kept, header kept; cut_b42: minutes >= m_sig emptied, earlier untouched).
The functions are loaded from the source by ast (the module itself reads the m02 feature tables at import and runs on srv only).   python test_cut.py"""
import ast, os, struct, sys, tempfile, zipfile

here = os.path.dirname(os.path.abspath(__file__))
tree = ast.parse(open(os.path.join(here, "gatec_run.py"), encoding="utf-8").read())
NMIN = 80 * 1440
ns = {"struct": struct, "zipfile": zipfile, "NMIN": NMIN}
for n in tree.body:
    if isinstance(n, ast.FunctionDef) and n.name in ("cut_zip", "cut_b42"):
        exec(compile(ast.Module([n], []), "gatec_run.py", "exec"), ns)

with tempfile.TemporaryDirectory() as d:
    # cut_zip
    rows = [b"%d,1.0,1.0,1,1,%d,true\n" % (i, 1000 + 10 * i) for i in range(10)]
    src, dst = f"{d}/s.zip", f"{d}/c.zip"
    with zipfile.ZipFile(src, "w") as z:
        z.writestr("x.csv", b"agg_trade_id,price,quantity,first_trade_id,last_trade_id,transact_time,is_buyer_maker\n" + b"".join(rows))
    kept = ns["cut_zip"](src, dst, 1040)  # times 1000..1090; <= 1040 -> ids 0..4
    got = zipfile.ZipFile(dst).read("x.csv").splitlines()
    assert kept == 5 and len(got) == 6 and got[0].startswith(b"agg_trade_id") and got[-1].startswith(b"4,"), (kept, got)
    assert ns["cut_zip"](src, dst, 999) == 0 and ns["cut_zip"](src, dst, 10**9) == 10
    # cut_b42
    b = bytearray(b"B42\x01" + struct.pack("<I", NMIN))
    for k in range(5):
        b += struct.pack(f"<{NMIN}q", *([k + 1] * NMIN))
    open(f"{d}/a.b42", "wb").write(b)
    ns["cut_b42"](f"{d}/a.b42", f"{d}/b.b42", 100)
    o = open(f"{d}/b.b42", "rb").read()
    assert len(o) == len(b) and o[:8] == bytes(b[:8])
    for k in range(5):
        col = struct.unpack_from(f"<{NMIN}q", o, 8 + k * NMIN * 8)
        assert all(v == k + 1 for v in col[:100]) and all(v == 0 for v in col[100:]), k
print("test_cut: ok")
