#!/usr/bin/env python3
"""TK-825: приёмка ключа `breakout tick --ext-entries` (заказ TK-822, п. (1)–(2)).

  ext_accept.py make <base_root> <out_dir> [окно ...]   файлы внешних входов из собственных принятых сигналов R2: `<out_dir>/<окно>.csv`
  ext_accept.py cmp  <base_root> <run_root> [окно ...]  сверка `<base_root>/<окно>/<v>/short-trades.csv` с прогоном `<run_root>/<окно>/<v>/short-trades.csv`
  ext_accept.py same <base_root> <run_root> [окно ...]  п. (1): побайтное равенство short-trades.csv

`base_root` — прогон R2 с `--keep-orders` (`/data/p42-tk822/base`): `sym, sig_ms` — из `short-trades.csv`, `lp_e8` — строка `zone_near` в `short-setup.csv`
(ключ `sym,level,sig_ms`), `id` — номер строки сделки (порядок обработки R2 → при равных `sig_ms` тот же порядок). Сверка: столбцы
sym, sig_ms, entry_ms, exit_ms, entry_px_e8, kind, takes, gross, fees, funding, net по паре (sym, sig_ms); строка не сошлась — любое поле иное или пары нет
с одной из сторон; |Δ Σ net| — по сумме `net` окна.
"""
import csv
import sys
from pathlib import Path

WINS = ["m01", "m02", "m03", "m04", "m05", "m06", "wa", "wb", "wc", "n1"]
COLS = ["sym", "sig_ms", "entry_ms", "exit_ms", "entry_px_e8", "kind", "takes", "gross", "fees", "funding", "net"]
VAR = "r2"


def rows(p):
    with open(p, newline="", encoding="utf-8") as f:
        return list(csv.DictReader(f))


def make(base, out, wins):
    out.mkdir(parents=True, exist_ok=True)
    for w in wins:
        d = base / w / VAR
        near = {}
        for r in rows(d / "short-setup.csv"):
            if r["role"] == "zone_near":
                near[(r["sym"], r["level"], r["sig_ms"])] = r["px_e8"]
        lines = ["id,sym,sig_ms,side,lp_e8"]
        for i, r in enumerate(rows(d / "short-trades.csv"), start=1):
            lp = near[(r["sym"], r["level"], r["sig_ms"])]
            lines.append(f"{i},{r['sym']},{r['sig_ms']},short,{lp}")
        (out / f"{w}.csv").write_text("\n".join(lines) + "\n", encoding="utf-8")
        print(f"{w}: {len(lines) - 1} строк")


def cmp(base, run, wins):
    tot_bad = tot_n = 0
    for w in wins:
        a = rows(base / w / VAR / "short-trades.csv")
        b = rows(run / w / VAR / "short-trades.csv")
        kb = {}
        for r in b:
            kb.setdefault((r["sym"], r["sig_ms"]), []).append(r)
        bad, used = 0, set()
        for r in a:
            cand = kb.get((r["sym"], r["sig_ms"]), [])
            hit = next((c for c in cand if id(c) not in used and all(c[k] == r[k] for k in COLS)), None)
            if hit is None:
                bad += 1
            else:
                used.add(id(hit))
        extra = len(b) - len(used)
        sa, sb = sum(float(r["net"]) for r in a), sum(float(r["net"]) for r in b)
        pct = 100.0 * (len(a) - bad) / len(a) if a else 100.0
        print(f"{w}: R2 {len(a)} / ext {len(b)}; несовпавших строк R2 {bad}, лишних в ext {extra}; совпало {pct:.2f} %; Σ net R2 {sa:.2f} / ext {sb:.2f} / Δ {sb - sa:+.4f}")
        tot_bad += bad + extra
        tot_n += len(a)
    print(f"итого: строк R2 {tot_n}, несовпавших (R2 без пары + лишних) {tot_bad}")


def same(base, run, wins):
    ok = True
    for w in wins:
        x = (base / w / VAR / "short-trades.csv").read_bytes()
        y = (run / w / VAR / "short-trades.csv").read_bytes()
        print(f"{w}: {'идентично' if x == y else 'РАЗНЫЕ'} ({len(x)} / {len(y)} байт)")
        ok &= x == y
    print("итого:", "10 из 10 побайтно равны" if ok and len(wins) == 10 else ("все равны" if ok else "ЕСТЬ РАЗЛИЧИЯ"))
    return 0 if ok else 1


if __name__ == "__main__":
    if len(sys.argv) < 4 or sys.argv[1] not in ("make", "cmp", "same"):
        sys.exit(__doc__)
    cmd, a, b = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
    ws = sys.argv[4:] or WINS
    sys.exit({"make": make, "cmp": cmp, "same": same}[cmd](a, b, ws) or 0)
