#!/usr/bin/env python3
"""TK-866 stage 1 (descriptive, no engine): per trade of «База 2,5 % · плечо 5» (436) the coin's relation to BTC (ETH as a check).

Causal rule: every pre-entry feature uses only 1m bars CLOSED before the entry minute (last closed minute = entry minute - 1).
Coin 1m closes = last tick of each minute from the tick store (REST fapi klines only for days the store lacks); BTC / ETH 1m closes =
Binance klines of TK-864 (`/data/tk864/kl`).  Returns are simple 1m (and 5m) returns.  In-trade columns are descriptive only.
Output: OUT/trades_link.csv (one row per trade), OUT/coverage.json.
"""
from __future__ import annotations

import csv
import json
import os
import sys
import time
import urllib.request

import numpy as np
import pandas as pd

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk864"))
import tape as TP  # noqa: E402
import tk864_btc_eth as T864  # noqa: E402

IDX = os.environ.get("TK866_IDX", "/data/pages/ml/data/trades-b25/index.json")
PAGE = os.environ.get("TK866_PAGE", "/data/pages/ml/data/trades-b25")
F864 = os.environ.get("TK866_F864", "/data/tk864/out/trades_features.csv")
OUT = os.environ.get("TK866_OUT", "/data/tk866/out")
REST = os.environ.get("TK866_REST", "/data/tk866/rest")
MIN, DAY = 60_000, 86_400_000
LOOK = 10080 + 1440 + 60          # minutes of history kept before the last closed minute
W7, W24 = 10080, 1440
NAN = float("nan")


# ------------------------------------------------------------------ coin 1m closes
def rest_klines(sym: str, a_ms: int, b_ms: int, path: str) -> pd.DataFrame:
    if os.path.exists(path):
        return pd.read_csv(path)
    rows, t = [], a_ms
    while t < b_ms:
        u = f"https://fapi.binance.com/fapi/v1/klines?symbol={sym}&interval=1m&startTime={t}&endTime={b_ms}&limit=1500"
        for att in range(4):
            try:
                with urllib.request.urlopen(u, timeout=30) as r:
                    k = json.load(r)
                break
            except Exception as e:  # noqa: BLE001
                if att == 3:
                    raise
                time.sleep(2 + 3 * att)
        if not k:
            break
        rows += k
        t = k[-1][0] + MIN
        time.sleep(0.15)
        if len(k) < 1500:
            break
    df = pd.DataFrame(rows, columns=["open_time", "open", "high", "low", "close", "volume", "close_time", "qv", "count", "tbv", "tbqv", "ig"])
    df.to_csv(path, index=False)
    return df


class Coin:
    """1m closes + trade counts of one coin over a set of UTC days (abs minute index = ms // 60000)."""

    def __init__(self, sym: str, days: list[int]):
        self.sym = sym
        self.d_lo, self.d_hi = min(days), max(days)
        n = (self.d_hi - self.d_lo + 1) * 1440
        self.c = np.full(n, np.nan)
        self.cnt = np.zeros(n)
        self.src: dict[int, str] = {}
        tape = TP.Tape(sym, keep=2)
        for d in sorted(days):
            v = tape.day(d)
            if v is None or len(v[0]) == 0:
                self.src[d] = "none"
                continue
            t, p = v[0], v[1]
            mm = ((t - d * DAY) // MIN).astype(np.int64)
            last = np.r_[mm[1:] != mm[:-1], True]
            base = (d - self.d_lo) * 1440
            self.c[base + mm[last]] = p[last] / 1e8
            self.cnt[base:base + 1440] += np.bincount(mm, minlength=1440)
            self.src[d] = "tick"
        # REST for missing days (only where the coin is plausibly listed: not before its first tick day)
        miss = [d for d in sorted(days) if self.src[d] == "none"]
        ticks = [d for d in days if self.src[d] == "tick"]
        first_tick = min(ticks) if ticks else None
        miss = [d for d in miss if first_tick is None or d >= first_tick]
        runs: list[list[int]] = []
        for d in miss:
            if runs and d == runs[-1][-1] + 1:
                runs[-1].append(d)
            else:
                runs.append([d])
        os.makedirs(REST, exist_ok=True)
        now_ms = int(time.time() * 1000)
        for r in runs:
            a, b = r[0] * DAY, min((r[-1] + 1) * DAY - 1, now_ms - 2 * MIN)
            df = rest_klines(sym, a, b, f"{REST}/{sym}-{r[0]}-{r[-1]}.csv")
            for _, k in df.iterrows():
                i = int(k.open_time // MIN) - self.d_lo * 1440
                if 0 <= i < len(self.c):
                    self.c[i] = float(k.close)
                    self.cnt[i] = float(k["count"])
            for d in r:
                base = (d - self.d_lo) * 1440
                self.src[d] = "rest" if np.isfinite(self.c[base:base + 1440]).any() else "none"

    def window(self, m_end: int, length: int):
        """closes (ffilled), counts of abs minutes [m_end - length + 1, m_end]; NaN before the coin's first bar."""
        m0 = m_end - length + 1
        i0 = m0 - self.d_lo * 1440
        c = np.full(length, np.nan)
        k = np.zeros(length)
        lo, hi = max(i0, 0), min(i0 + length, len(self.c))
        if hi > lo:
            c[lo - i0:hi - i0] = self.c[lo:hi]
            k[lo - i0:hi - i0] = self.cnt[lo:hi]
        # carry the last close before the window start (if any) so that a window starting inside a quiet stretch has a price
        day0 = max((i0 // 1440) * 1440, 0)                  # carry only within the loaded day of the window start (no stale prices)
        if not np.isfinite(c[0]) and i0 > day0:
            prev = self.c[day0:min(i0, len(self.c))]
            nz = np.flatnonzero(np.isfinite(prev))
            if len(nz):
                c[0] = prev[nz[-1]]
        return pd.Series(c).ffill().to_numpy(), k


def load_mkt(sym: str):
    t0, o, h, l, c, v, gaps = T864.grid(T864.load_klines(sym))
    return t0 // MIN, c


def seg(arr, a_min, base_min, n):
    i0 = a_min - base_min
    return arr[i0:i0 + n]


# ------------------------------------------------------------------ statistics
def reg(rc: np.ndarray, rb: np.ndarray):
    if len(rc) < 30:
        return NAN, NAN, NAN
    sb, sc = rb.std(), rc.std()
    if sb == 0 or sc == 0:
        return NAN, NAN, NAN
    cov = ((rc - rc.mean()) * (rb - rb.mean())).mean()
    rho = cov / (sb * sc)
    return float(rho), float(cov / sb**2), float(rho**2)


def updn(rc: np.ndarray, rb: np.ndarray):
    up, dn = rb > 0, rb < 0
    bu = float((rc[up] * rb[up]).sum() / (rb[up] ** 2).sum()) if up.sum() >= 100 else NAN
    bd = float((rc[dn] * rb[dn]).sum() / (rb[dn] ** 2).sum()) if dn.sum() >= 100 else NAN
    return bu, bd


def pear(a, b):
    if len(a) < 30 or a.std() == 0 or b.std() == 0:
        return NAN
    return float(np.corrcoef(a, b)[0, 1])


def pct(x):
    return (np.exp(x) - 1) * 100


# ------------------------------------------------------------------ main
def main():
    os.makedirs(OUT, exist_ok=True)
    idx = json.load(open(IDX))
    lev = int(idx["lev"])
    tr = pd.DataFrame(idx["trades"], columns=idx["cols"])
    tr["usd"] = tr.pnl * lev
    tr["notional"] = tr.lots * 250 * lev
    tr["dur_s"] = (tr.exit_ms - tr.entry_ms) / 1000
    tr["coin_tr"] = (tr.exit_px / tr.entry_px - 1) * 100
    f864 = pd.read_csv(F864)[["i", "BTC_tr", "ETH_tr", "BTC_src"]]
    tr = tr.merge(f864, on="i", how="left")
    print("trades", len(tr), "Σ$", round(tr.usd.sum(), 2))

    # NATR30 at the signal minute (engine value on the page chart json, 0.001 % units; -1 = undefined)
    nat = []
    for i in tr.i:
        d = json.load(open(f"{PAGE}/{int(i)}.json"))
        v = d["nat"][d["sg"]] if d.get("sg") is not None and d["sg"] < len(d["nat"]) else -1
        nat.append(v / 1000 if v >= 0 else NAN)
    tr["natr30"] = nat
    print("natr30 missing", int(tr.natr30.isna().sum()))

    # BTC / ETH
    bt_base, bt_c = load_mkt("BTCUSDT")
    et_base, et_c = load_mkt("ETHUSDT")

    btape = TP.Tape("BTCUSDT", keep=3)
    rows = []
    cov = dict(tick_days=0, rest_days=0, none_days=0)
    coins = {}
    for sym, g in tr.groupby("sym"):
        days = set()
        for _, x in g.iterrows():
            d0 = (int(x.entry_ms) // MIN - LOOK - 10) * MIN // DAY
            d1 = int(x.exit_ms) // DAY
            days.update(range(d0, d1 + 1))
        coins[sym] = Coin(sym, sorted(days))
        for s in coins[sym].src.values():
            cov[{"tick": "tick_days", "rest": "rest_days", "none": "none_days"}[s]] += 1
    print("coin-days", cov)
    ctape = {}

    for _, x in tr.iterrows():
        ea, xa = int(x.entry_ms), int(x.exit_ms)
        e_abs = ea // MIN - 1                        # last closed minute (abs minute number)
        L = LOOK + 1
        cc, ck = coins[x.sym].window(e_abs, L)
        bb = seg(bt_c, e_abs - L + 1, bt_base, L)
        ee = seg(et_c, e_abs - L + 1, et_base, L)
        e = L - 1                                    # index of the last closed minute
        fv = int(np.flatnonzero(np.isfinite(cc))[0]) if np.isfinite(cc).any() else 10**9
        age_d = (e - fv) / 1440 if fv < 10**9 else NAN
        f = dict(i=int(x.i), age_d=age_d, natr30=x.natr30)

        def rets(arr):
            return arr[1:] / arr[:-1] - 1               # return k is index k+1

        rc, rb, re_ = rets(cc), rets(bb), rets(ee)

        def win(N, end=e):
            """slice of returns ending at index `end` (returns[k] = close[k+1]/close[k]-1) with N returns; valid if coin has a close at end-N."""
            a, b = end - N, end                          # returns k = a .. b-1 -> closes a .. b
            return (a, b) if a >= max(fv, 0) else None

        for nm, N in (("24h", W24), ("7d", W7)):
            w = win(N)
            if w is None:
                for k in ("rho", "beta", "r2", "rho_eth", "beta_eth", "bup", "bdn", "act"):
                    f[f"{k}_{nm}"] = NAN
                continue
            a, b = w
            f[f"rho_{nm}"], f[f"beta_{nm}"], f[f"r2_{nm}"] = reg(rc[a:b], rb[a:b])
            f[f"rho_eth_{nm}"], f[f"beta_eth_{nm}"], _ = reg(rc[a:b], re_[a:b])
            f[f"bup_{nm}"], f[f"bdn_{nm}"] = updn(rc[a:b], rb[a:b])
            f[f"act_{nm}"] = float((ck[a + 1:b + 1] > 0).mean())
        f["asym_24h"] = f["bdn_24h"] - f["bup_24h"] if np.isfinite(f["bdn_24h"]) and np.isfinite(f["bup_24h"]) else NAN
        f["asym_7d"] = f["bdn_7d"] - f["bup_7d"] if np.isfinite(f["bdn_7d"]) and np.isfinite(f["bup_7d"]) else NAN
        # 5-minute returns (check against non-synchronous trading of thin coins)
        for nm, K in (("24h", 288), ("7d", 2016)):
            if e - 5 * K < max(fv, 0):
                f[f"rho5_{nm}"] = NAN
                continue
            ix = e - 5 * np.arange(K, -1, -1)
            f[f"rho5_{nm}"] = pear(cc[ix[1:]] / cc[ix[:-1]] - 1, bb[ix[1:]] / bb[ix[:-1]] - 1)
        # decoupling: last 24h vs the 7 d that ended 24h before the signal
        w = win(W7, e - W24)
        if w is not None:
            a, b = w
            r0, b0, _ = reg(rc[a:b], rb[a:b])
            f["rho_p7"], f["beta_p7"] = r0, b0
            f["dec_rho"] = f["rho_24h"] - r0 if np.isfinite(f["rho_24h"]) else NAN
            f["dec_beta"] = f["beta_24h"] - b0 if np.isfinite(f["beta_24h"]) else NAN
        else:
            f["rho_p7"] = f["beta_p7"] = f["dec_rho"] = f["dec_beta"] = NAN
        # cross-correlation over the last 24h: coin return at t vs BTC return at t-k (k>0: BTC leads)
        if win(W24) is not None:
            a, b = win(W24)
            cks = {}
            for k in range(-3, 11):
                if k >= 0:
                    cks[k] = pear(rc[a:b], rb[a - k:b - k])
                else:
                    cks[k] = pear(rc[a:b + k], rb[a - k:b])
            pos = {k: v for k, v in cks.items() if k >= 0 and np.isfinite(v)}
            if pos:
                kp = max(pos, key=pos.get)
                f["lag_peak"], f["corr0"], f["corr_peak"] = kp, cks[0], pos[kp]
                f["lead5"] = float(np.nansum([cks[k] for k in range(1, 6)]))
                f["lagger"] = int(kp >= 1 and pos[kp] - cks[0] >= 0.02)
            else:
                f["lag_peak"] = f["corr0"] = f["corr_peak"] = f["lead5"] = NAN
                f["lagger"] = -1
        else:
            f["lag_peak"] = f["corr0"] = f["corr_peak"] = f["lead5"] = NAN
            f["lagger"] = -1
        # residual (coin - beta*BTC) over W minutes; beta from the window of 7 d (else 24 h) that ENDS at the start of the residual window
        for W in (5, 15, 30, 60, 240, 1440):
            cw = np.log(cc[e] / cc[e - W]) if e - W >= fv else NAN
            bw = np.log(bb[e] / bb[e - W])
            ew = np.log(ee[e] / ee[e - W])
            bet, src = NAN, ""
            w = win(W7, e - W)
            if w is not None:
                bet, src = reg(rc[w[0]:w[1]], rb[w[0]:w[1]])[1], "7d"
            else:
                w = win(W24, e - W)
                if w is not None:
                    bet, src = reg(rc[w[0]:w[1]], rb[w[0]:w[1]])[1], "24h"
            f[f"coin_{W}"], f[f"btc_{W}"], f[f"eth_{W}"] = pct(cw), pct(bw), pct(ew)
            f[f"res_{W}"] = 100 * (cw - bet * bw) if np.isfinite(cw) and np.isfinite(bet) else NAN
            f[f"bsrc_{W}"] = src
            if W in (30, 60):
                f[f"beta_pre_{W}"] = bet
        f["btc_part_60"] = f["beta_pre_60"] * f["btc_60"] if np.isfinite(f["beta_pre_60"]) else NAN
        f["btc_part_30"] = f["beta_pre_30"] * f["btc_30"] if np.isfinite(f["beta_pre_30"]) else NAN
        f["own_share_60"] = f["res_60"] / f["coin_60"] if np.isfinite(f["res_60"]) and abs(f["coin_60"]) >= 0.3 else NAN
        f["own_share_30"] = f["res_30"] / f["coin_30"] if np.isfinite(f["res_30"]) and abs(f["coin_30"]) >= 0.3 else NAN
        f["catch_dn"] = int(f["btc_15"] <= -0.20 and np.isfinite(f["res_15"]) and f["res_15"] >= 0.20)   # BTC fell, coin has not followed
        f["catch_up"] = int(f["btc_15"] >= 0.20 and np.isfinite(f["res_15"]) and f["res_15"] <= -0.20)   # BTC rose, coin has not followed
        # in-trade (descriptive): BTC part vs own part of the coin move
        bet = f["beta_pre_30"]
        f["btc_tr"], f["eth_tr"], f["coin_tr"] = x.BTC_tr, x.ETH_tr, x.coin_tr
        f["own_tr"] = x.coin_tr - bet * x.BTC_tr if np.isfinite(bet) else NAN
        f["usd_btc_part"] = -bet * x.BTC_tr / 100 * x.notional if np.isfinite(bet) else NAN
        f["usd_own_part"] = -f["own_tr"] / 100 * x.notional if np.isfinite(bet) else NAN
        # in-trade 1m correlation: bars from the entry minute to the exit minute (returns between their closes)
        ie, ix_ = ea // MIN, xa // MIN
        nret = ix_ - ie
        f["n_ret_1m_in"] = nret
        f["rho_1m_in"] = NAN
        if nret >= 8:
            cwin, _ = coins[x.sym].window(ix_, nret + 1)
            bwin = seg(bt_c, ie, bt_base, nret + 1)
            if np.isfinite(cwin).all():
                f["rho_1m_in"] = pear(cwin[1:] / cwin[:-1] - 1, bwin[1:] / bwin[:-1] - 1)
        # in-trade 5 s bars (ticks of coin and BTC)
        f["n_ret_5s_in"] = int(x.dur_s // 5)
        f["rho_5s_in"] = NAN
        if x.dur_s >= 55 and x.BTC_src == "tick":
            ct = ctape.setdefault(x.sym, TP.Tape(x.sym, keep=2))
            tc, pc, _, _ = ct.span(ea - 120_000, xa)
            tb, pb, _, _ = btape.span(ea - 120_000, xa)
            if len(tc) and len(tb):
                grid = ea + 5000 * np.arange(0, int(x.dur_s // 5) + 1)
                gc = pc[np.clip(np.searchsorted(tc, grid, "right") - 1, 0, len(tc) - 1)].astype(float)
                gb = pb[np.clip(np.searchsorted(tb, grid, "right") - 1, 0, len(tb) - 1)].astype(float)
                f["rho_5s_in"] = pear(gc[1:] / gc[:-1] - 1, gb[1:] / gb[:-1] - 1)
        rows.append(f)
        if len(rows) % 50 == 0:
            print(len(rows), "done", flush=True)

    F = pd.DataFrame(rows)
    out = tr.merge(F, on="i", how="left")
    out["kind3"] = np.where(out.kind == "stop", "stop", np.where(out.usd > 0, "win", "loss"))
    out.drop(columns=["feats"], errors="ignore").to_csv(f"{OUT}/trades_link.csv", index=False)
    json.dump(dict(coin_days=cov, coins=len(coins), n=len(out)), open(f"{OUT}/coverage.json", "w"))
    print("written", len(out), "cols", out.shape[1])


if __name__ == "__main__":
    main()
