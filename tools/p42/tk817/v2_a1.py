"""TK-817 v2 step 1: per-trade view of every stop and the worst non-stop losers (at-entry facts, one line each).
  python3 v2_a1.py -> prints; /data/p42-tk817/v2/table.csv is the input (R2, 552 trades 01.01-30.11, position 1 500 $)."""
import pandas as pd, numpy as np
pd.set_option("display.width", 250); pd.set_option("display.max_columns", 50); pd.set_option("display.max_rows", 500)
t = pd.read_csv("/data/p42-tk817/v2/table.csv")
t["hh"] = (t.sig_min_of_day // 60).astype(int); t["mm"] = (t.sig_min_of_day % 60).astype(int)
t["when"] = t.day.str[5:] + " " + t.hh.astype(str).str.zfill(2) + ":" + t.mm.astype(str).str.zfill(2)
t["t24M"] = (t.t24 / 1e6).round(0); t["t1hM"] = (t.t1h / 1e6).round(2)
cols = ["when", "sym", "kind", "net", "hold_min", "lvl_e_bp", "natr_bp", "age_born_min", "n_piv", "mv24", "app15", "app60", "rng1h", "rng4h", "t24M", "t1hM", "btc24", "btc1h",
        "coin_n", "coin_sum", "coin_last_kind", "day_n", "day_sum", "open_n", "prev60_n"]
fmt = lambda d: d[cols].round(2).to_string(index=False)
st = t[t.kind == "stop"].sort_values(["day", "sig_min_of_day"])
print(f"== STOPS {len(st)}  sum {st.net.sum():.2f}  avg {st.net.mean():.2f}"); print(fmt(st))
sm = t[(t.kind != "stop") & (t.net < 0)].sort_values("net").head(40)
print(f"\n== WORST 40 NON-STOP LOSERS  sum {sm.net.sum():.2f}  (all non-stop losers n={((t.kind!='stop')&(t.net<0)).sum()} sum {t[(t.kind!='stop')&(t.net<0)].net.sum():.2f})"); print(fmt(sm))
print("\n== kind x sign"); print(t.assign(sg=np.where(t.net > 0, "+", "-")).groupby(["kind", "sg"]).net.agg(["count", "sum", "mean"]).round(2))
