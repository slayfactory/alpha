"""TK-965: find recent long + volatile pumps on Binance USDT-M perps from 1h klines (REST, last N days).
Usage (srv): python3 scan.py <out.csv> [--days 21]
Pump candidate per symbol: the window [low_i, high_j], j > i, j - i in 6..96 h, maximising the rise high/low - 1;
reported with duration, rise, hourly realized vol inside, count of >=3 % pullbacks (swings), quote volume."""
import argparse, json, time, urllib.request
import numpy as np

API = "https://fapi.binance.com"


def get(path):
    with urllib.request.urlopen(API + path, timeout=20) as r:
        return json.loads(r.read())


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out")
    ap.add_argument("--days", type=int, default=21)
    ap.add_argument("--after", default=None, help="ISO UTC: only windows whose low is at or after this time (TK-965 clean transfer pump)")
    a = ap.parse_args()
    info = get("/fapi/v1/exchangeInfo")
    syms = [s["symbol"] for s in info["symbols"] if s["contractType"] == "PERPETUAL" and s["quoteAsset"] == "USDT" and s["status"] == "TRADING"]
    end = get("/fapi/v1/time")["serverTime"]
    start = end - a.days * 86_400_000
    rows = []
    for k, s in enumerate(syms):
        try:
            kl = get(f"/fapi/v1/klines?symbol={s}&interval=1h&startTime={start}&limit=1000")
        except Exception as e:  # noqa
            print("skip", s, e, flush=True)
            continue
        time.sleep(0.12)
        if len(kl) < 48:
            continue
        t = np.array([x[0] for x in kl], np.int64)
        h = np.array([float(x[2]) for x in kl]); l = np.array([float(x[3]) for x in kl]); c = np.array([float(x[4]) for x in kl])
        qv = np.array([float(x[7]) for x in kl])
        best = (0.0, 0, 0)
        n = len(kl)
        i0 = 0
        if a.after:
            import datetime as dt
            i0 = int(np.searchsorted(t, int(dt.datetime.fromisoformat(a.after).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)))
        for i in range(i0, n):
            j0, j1 = i + 6, min(n, i + 97)
            if j0 >= n:
                break
            jj = j0 + int(np.argmax(h[j0:j1]))
            r = h[jj] / l[i] - 1
            if r > best[0]:
                best = (r, i, jj)
        r, i, j = best
        if r <= 0:
            continue
        seg = c[i:j + 1]
        lr = np.diff(np.log(seg))
        # swings: count pullbacks >= 3 % from a running high inside the window
        hi, sw, inpb = seg[0], 0, False
        for x in seg:
            if x > hi:
                hi, inpb = x, False
            elif x <= hi * 0.97 and not inpb:
                sw, inpb = sw + 1, True
        rows.append((s, int(t[i]), int(t[j]), j - i, r, float(lr.std() * np.sqrt(24)) if len(lr) > 1 else 0.0, sw, float(qv[i:j + 1].sum()), float(qv.mean() * 24)))
        if k % 50 == 0:
            print(k, len(syms), flush=True)
    rows.sort(key=lambda x: -x[4])
    with open(a.out, "w") as f:
        f.write("sym,t_low,t_high,hours,rise,dvol,swings3,qv_window,qv_day_avg\n")
        for x in rows:
            f.write(",".join(str(v) for v in x) + "\n")


if __name__ == "__main__":
    main()
