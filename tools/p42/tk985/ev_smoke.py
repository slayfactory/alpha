"""TK-985 amendment 10: the reader proof of the smoke of `ev_tape.py` (no rule is fired, no count is read).

  python3 ev_tape.py /data/tk985/p3/run /data/tk985/ev-smoke/out --per-store 5 --windows y08,m01
  python3 ev_smoke.py /data/tk985/ev-smoke/out

Per extracted record: (a) the order-log reader rebuilds the engine net x 5 (`recon_error`, $); (b) the engine entry price / final exit price lie inside the stored tape around the
engine fill ms (time bases agree: the short entry fill = the signal trade price x (1 - 1 bp slip_bps), so `ent_px / (1 - 1e-4)` is a price of the tape at the signal second);
(c) bars per trade, missing days, liquidation seconds without a file, BTC minutes without a close.
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import ev_cf as C  # noqa: E402
import ev_rules as R  # noqa: E402
import ev_tape as T  # noqa: E402
import ev_twin as W  # noqa: E402


def main(out: str):
    stores = {"25": T.Store(T.ROOT25, T.ROOT26), "26": T.Store(T.ROOT26, T.ROOT25)}
    for ln in open(f"{out}/meta.jsonl", encoding="utf-8"):
        m = json.loads(ln)
        if m["n"] == 0:
            print(m["id"], "iso", m["iso"])
            continue
        ctx = W.load_ctx(m, out, None)
        lots = R.parse_lots(m["orders"])
        st = stores["25" if m["w"] in T.W2025 else "26"]
        ent_px = lots[0]["ent_px"]
        a = m["ent"]
        t, p, _v, _b, _ok = st.span(m["sym"], a - 3000, a + 6000)
        w1 = (t >= a - 1000) & (t <= a + 1000)
        lo1, hi1 = (int(p[w1].min()), int(p[w1].max())) if w1.any() else (0, 0)
        proxy = ent_px / (1 - 1e-4)
        fin = max((o for k, L in lots.items() if k >= 0 for o in L["outs"]), key=lambda o: o[0])
        t2, p2, _v2, _b2, _ok2 = st.span(m["sym"], fin[0] - 6000, fin[0] + 6000)
        print(m["id"], m["w"], m["line"], "bars", ctx.n, "nonempty", m.get("bars_nonempty"), "miss_days", m["miss_days"], "liq_miss_s", m["liq_miss_s"], "btc_miss_min", m.get("btc_missing"),
              "| recon_err $ %.1e" % C.recon_error(ctx), "| entry proxy in tape +-1s", bool(lo1 * 0.9995 <= proxy <= hi1 * 1.0005), "| exit px in tape +-6s", bool(len(p2) and p2.min() * 0.999 <= fin[1] <= p2.max() * 1.001),
              "| ks", ctx.ks, "tape reaches exit", bool(ctx.t_end[-1] >= m["ext"]), "| xp at entry > 0", bool(ctx.xp[ctx.ke] > 0))


if __name__ == "__main__":
    main(sys.argv[1])
