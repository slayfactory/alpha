#!/usr/bin/env python3
"""TK-760: «Конфиг прогона» — все параметры прогона, чьи сделки стоят на вкладке «Сделки» :8090, в виде конфига; из разобранных движком параметров (`params` в meta.json клетки — Debug всех полей,
с умолчаниями), командной строки движка (engine.json партии: данные, монеты, окружение) и описи сделок страницы. Значения руками не пишутся: всё из файлов прогона и констант кода (src/lob/costs.rs, src/breakout/trade.rs).

  python tools/p42/eq_config.py build --run <каталог review_loop.sh на srv> [--other-meta <meta.json прочих периодов>] [--out config.txt]   # печатает число полей params и строк конфига
  python tools/p42/eq_config.py publish ...то же...      # + data/trades/config.txt страницы и блок «Конфиг прогона» на «Эквити» (eq_block.py)
  python tools/p42/eq_config.py keys <config.txt>         # строка ключей движка из конфига (для повтора прогона: review_loop.sh --keys "…")

Строка конфига: `ключ = значение [единица]  # пояснение`; ключ — ключ варианта движка (подаётся в движок как есть); в тексте блока `!` в конце — строка видна в свёрнутом виде (в config.txt меток нет).
"""
from __future__ import annotations

import argparse
import base64
import json
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import engine_keys as E  # noqa: E402
import eq_config_keys as K  # noqa: E402
import position as P  # noqa: E402
REPO = os.path.dirname(os.path.dirname(HERE))
HOST = "root@5.231.25.224"
HOME = os.path.expanduser("~")
SSH = ["ssh", "-i", os.path.join(HOME, ".ssh", "id_rsa"), "-o", "UserKnownHostsFile=" + os.path.join(HOME, ".ssh", "known_hosts"), "-o", "BatchMode=yes", "-o", "ConnectTimeout=15", HOST]
PAGE = "/data/pages/ml"

# Params field → (engine key, conversion, unit, explanation, section); conversion: u — as is, b — 0/1, e — enumeration, pm — ÷1000, h — min → h, mu — ×1e-11 (M $), s — string.
# TK-804 (audit D4): from engine_keys.json (`alpha breakout keys --json`, src/breakout/keys.tsv) — all `Params::set` keys and the Debug fields with no key of their own (jw of the exit, je);
# OFF0 — 0 means «off»
F = K.FIELDS
OFF0 = {"lx", "lw", "lk", "ld", "lsl", "lm", "ap", "fh", "fm", "fg", "nf", "ev", "vx", "hw", "fw", "ft", "fc", "fx", "nq", "nr", "ex", "e2", "tpk", "tj", "ls", "sn", "sg", "sb", "sr", "sd", "tt", "tb", "rf", "tl",
        "reentry", "ns", "t24", "t1h", "natr_min", "ew", "latx", "lat", "ww", "c", "tpg", "fq", "fqb", "ra", "raw"}
OFF0 -= {"lat", "latx", "c", "tpg", "ns"}     # for these 0 is a value, not a switch
BRIEF = ["e", "s", "rf", "t_low", "t_high", "a", "rr", "fw"]       # rows of the collapsed block: entry zone, stop, return-to-level exit, take ladder, trail, freshness
UNUSED_SEC = "Не используется в прогоне"
UNUSED = {"lx", "lw", "lk", "ld", "lsl", "bt"}      # TK-761 (coordinator): keys of other level sources and the exchange step — into the collapsed group of the «Config» tab
SECTIONS = ["Правила владельца", "Данные", "Монеты", "Уровень", "Сигнал и фильтры", "Вход", "Выход", "Портфель", "Издержки", "Периоды", UNUSED_SEC]
PERIOD_RU = {"D30": "30 дней", "FJ": "фев–июн", "SEL": "июл–13.11", "JAN": "январь", "N1": "14–24.11"}


# ── Debug Rust → dictionary (Name { a: 1, b: Some(2), c: None, d: "x", e: Inner { … } })
def parse_debug(s):
    pos = [0]

    def ws():
        while pos[0] < len(s) and s[pos[0]] in " \n\t":
            pos[0] += 1

    def ident():
        ws()
        m = re.compile(r"[A-Za-z_][A-Za-z0-9_]*").match(s, pos[0])
        pos[0] = m.end()
        return m.group(0)

    def value():
        ws()
        c = s[pos[0]]
        if c == '"':
            m = re.compile(r'"((?:[^"\\]|\\.)*)"').match(s, pos[0])
            pos[0] = m.end()
            return m.group(1)
        m = re.compile(r"-?\d+(\.\d+)?(e-?\d+)?").match(s, pos[0])
        if m:
            pos[0] = m.end()
            return float(m.group(0)) if (m.group(1) or m.group(2)) else int(m.group(0))
        name = ident()
        ws()
        if name in ("true", "false"):
            return name == "true"
        if name == "None":
            return None
        if name == "Some":
            pos[0] += 1          # (
            v = value()
            ws()
            pos[0] += 1          # )
            return v
        if pos[0] < len(s) and s[pos[0]] == "{":
            pos[0] += 1
            d = {}
            while True:
                ws()
                if s[pos[0]] == "}":
                    pos[0] += 1
                    return d
                k = ident()
                ws()
                pos[0] += 1      # :
                d[k] = value()
                ws()
                if s[pos[0]] == ",":
                    pos[0] += 1
        return name              # enumeration without fields

    return value()


def leaves(d, pre=""):
    for k, v in d.items():
        if isinstance(v, dict):
            yield from leaves(v, pre + k + ".")
        else:
            yield pre + k, v


def ru(x):
    return ("+" if x > 0 else "") + fmt_num(x).replace(".", ",").replace("-", "−")


def fmt_num(x):
    s = ("%.6f" % x).rstrip("0").rstrip(".")
    return "0" if s in ("-0", "") else s


def conv(kind, v):
    if v is None:
        return "—"
    if kind == "b":
        return "1" if v else "0"
    if kind == "e":          # TK-783: an enumeration 0/1/2; the engine prints 1 as the former flag `true`
        return str(int(v))
    if kind == "pm":
        return fmt_num(v / 1000.0)
    if kind == "h":
        return fmt_num(v / 60.0)
    if kind == "mu":
        return fmt_num(v / 1e11)
    if kind == "s":
        return str(v) if v != "" else "—"
    return str(v)


def line(key, val, unit, note, brief=False, w=26):
    left = "%s = %s%s" % (key, val, (" " + unit) if unit and val != "—" else "")
    return "%s  # %s%s" % (left.ljust(w), note, " !" if brief else "")


def const_of(path, name):
    m = re.search(r"pub const %s: [^=]+= ([^;]+);" % name, open(os.path.join(REPO, path), encoding="utf-8").read())
    return m.group(1).replace("_", "")


def ssh_py(code, *args):
    b = base64.b64encode(code.encode("utf-8")).decode()
    r = subprocess.run(SSH + ["python3 -c \"import base64;exec(base64.b64decode('%s'))\" %s" % (b, " ".join(args))], capture_output=True)
    if r.returncode:
        raise SystemExit(r.stderr.decode("utf-8", "replace"))
    return r.stdout.decode("utf-8")


COLLECT = r'''
import csv, glob, json, os, sys
run, other = sys.argv[1], sys.argv[2]
rv = json.load(open(run + "/meta.json"))
out = dict(rv=rv, wins={})
for w in rv["wins"]:
    d = glob.glob("%s/trades/*/%s" % (run, w))[0]
    out["wins"][w] = dict(meta=json.load(open("%s/%d-meta.json" % (d, rv["cid"]))), engine=json.load(open(d + "/engine.json")),
                          t0=json.load(open(os.path.dirname(d) + "/t0.json"))[w], funding=sum(float(x["funding"]) for x in csv.DictReader(open("%s/%d-trades.csv" % (d, rv["cid"])))))
out["summary"] = json.load(open(run + "/summary.json"))
ix = json.load(open("/data/pages/ml/data/trades/index.json"))
c = ix["cols"]; per = {}
for t in ix["trades"]:
    p = per.setdefault(t[c.index("per")], [0, 0.0, None, None]); p[0] += 1; p[1] += t[c.index("pnl")]
    e = t[c.index("entry_ms")]; p[2] = e if p[2] is None else min(p[2], e); p[3] = e if p[3] is None else max(p[3], e)
out["index"] = dict(v=ix["v"], per=per)
if other != "-":
    out["other"] = json.load(open(other))
    sys.path.insert(0, "/data/p42-review/code"); os.environ.setdefault("TK741_ROOT", "/data/p42-tk741")
    import tk741_lib as T, tk741_cells as C
    out["scopes"] = {k: [list(v[0]), v[1], v[2]] for k, v in T.SCOPES.items()}
    out["other_bin"] = "/data/p42-tk683/bin/alpha-tk706pgo-plain.06367f45"
    out["other_cid"] = T.CID["nt"]
print(json.dumps(out))
'''


def row(sec, key, val, unit="", note="", state="", allowed="", brief=False, inrun=True, other=None, kind="info"):
    return dict(sec=sec, key=key, val=val, unit=unit, note=note, state=state, allowed=allowed, brief=brief, inrun=inrun, other=other, kind=kind)


def state_of(key, kind, v, val):
    if kind == "s":
        return "выкл." if val == "—" else "вкл."
    if key == "bm":
        return {0: "прежний", 1: "выкл.", 2: "после 2-го тейка", 3: "за уровнем"}.get(v, "")
    if kind == "b":
        return "вкл." if v else "выкл."
    if key == "kd":
        return {0: "выбросить пробитый (база)", 1: "запрет зоны на l суток", 2: "выбросить пробитый (база)"}.get(int(v), "")
    if key in OFF0 or key in K.OFF0_EXTRA:
        return "выкл." if val == "0" else "вкл."
    return ""


def build(a):
    D = json.loads(ssh_py(COLLECT, a.run, a.other_meta or "-"))
    rv, wins = D["rv"], D["wins"]
    w0 = rv["wins"][0]
    ps = {w: wins[w]["meta"]["params"] for w in rv["wins"]}
    assert len(set(ps.values())) == 1, "окна прогона с разными params"
    L = dict(leaves(parse_debug(ps[w0])))
    P2 = dict(leaves(parse_debug(D["other"]["params"]))) if "other" in D else {}
    FF = F
    rows = []
    # owner's rules — on top
    for name, key, ref in K.OWNER_RULES:
        path = next(p for p, f in FF.items() if f[0] == key)
        kind = FF[path][1]
        val = conv(kind, L[path]) if path in L else "—"
        st = state_of(key, kind, L.get(path), val) if path in L else "нет в движке"
        rows.append(row("Правила владельца", key, val, FF[path][2] if val != "—" else "", "%s (%s)" % (name, ref), st, K.ALLOWED.get(key, ""), brief=st == "выкл.", kind="rule"))
    for name, near in K.NO_KEY:
        rows.append(row("Правила владельца", name.replace(" ", "_"), "нет такого ключа", "", near, "нет", "", brief=True, kind="rule"))
    # run parameters: every `params` field
    nfield = 0
    for path, v in L.items():
        key, kind, unit, note, sec = FF.get(path, (path.split(".")[-1], "u", "", "поле движка", "Сигнал и фильтры"))
        val = conv(kind, v)
        st = state_of(key, kind, v, val)
        if key in ("f", "r") and not L.get("sig.ban"):
            st = "не действует (ban выкл.)"
        oth = None
        if P2:
            oth = conv(kind, P2[path]) if path in P2 else "нет в движке"
        rows.append(row(sec, key, val, unit, note, st, K.ALLOWED.get(key, ""), key in BRIEF, True, oth, "param"))
        nfield += 1
    # keys available in the code that are not in the run's engine: the code default
    base = K.base_defaults(REPO)
    setkeys = re.findall(r'^\s*"([a-z0-9_]+)" =>', open(os.path.join(REPO, "src/breakout/params.rs"), encoding="utf-8").read(), re.M)
    covered = {f[0] for f in FF.values()} | {"lo", "hi"}
    miss = [k for k in setkeys if k not in covered]
    assert not miss, "ключи Params::set без описания: %s" % miss
    for path, (key, kind, unit, note, sec) in FF.items():
        if path in L:
            continue
        v = base.get(path)
        val = conv(kind, v) if path in base else "—"
        rows.append(row(sec, key, val, unit, note, "нет в движке прогона", K.ALLOWED.get(key, ""), False, False, ("нет в движке" if P2 and path not in P2 else None), "avail"))
    # data and coins — the engine command line (by windows)
    eng = {w: wins[w]["engine"] for w in rv["wins"]}
    cmd0 = eng[w0]["cmd"]
    opt = lambda c, k: c[c.index(k) + 1] if k in c else None
    rows += [row("Данные", "движок", os.path.basename(cmd0[0]), "", "md5 " + eng[w0]["md5"][:8]),
             row("Данные", "режим", " ".join(cmd0[1:3]), "", "по сделкам ленты"),
             row("Данные", "ленты", ", ".join(opt(eng[w]["cmd"], "--trades") for w in rv["wins"]), "", "aggTrades Binance USD-M"),
             row("Данные", "минутки", ", ".join(opt(eng[w]["cmd"], "--cache") for w in rv["wins"]), "", "минутки окон"),
             row("Данные", "склад_тиков", opt(cmd0, "--tick-store") or "—", "", "тики Binance")]
    for k, v in sorted(eng[w0]["env"].items()):
        if k != "P42_T0":
            rows.append(row("Данные", k, v, "", {"P42_SIDES": "сторона счёта", "P42_SIGSX": "дамп сигналов (не влияет)", "TK743_ORDERS": "журнал заявок (не влияет)"}.get(k, "окружение движка")))
    rows.append(row("Данные", "начало_окон", ", ".join("%s %s" % (w, eng[w]["env"]["P42_T0"]) for w in rv["wins"]), "", "UTC"))
    syms = {w: opt(eng[w]["cmd"], "--symbols").split(",") for w in rv["wins"]}
    s0 = syms[w0]
    rows += [row("Монеты", "монет", str(len(s0)) + ("" if all(syms[w] == s0 for w in rv["wins"]) else " (" + ", ".join("%s %d" % (w, len(syms[w])) for w in rv["wins"]) + ")"), "шт", "вселенная окна"),
             row("Монеты", "список", ",".join(s0), "", "монеты окна " + w0, kind="list")]
    for w in rv["wins"][1:]:
        if syms[w] != s0:
            rows += [row("Монеты", "нет_в_" + w, ",".join(x for x in s0 if x not in syms[w]) or "—", "", "нет в окне " + w, kind="list"),
                     row("Монеты", "лишние_в_" + w, ",".join(x for x in syms[w] if x not in s0) or "—", "", "только в " + w)]
    # costs — code constants
    mk, tk, rb = (float(const_of("src/lob/costs.rs", n)) for n in ("MAKER_FEE_BPS", "TAKER_FEE_BPS", "FEE_REBATE_SHARE"))
    stake = int(const_of("src/breakout/trade.rs", "NOTIONAL_U")) / 1e6
    assert stake == P.ENGINE_USD, ("номинал движка != position.ENGINE_USD", stake)
    fund = sum(wins[w]["funding"] for w in rv["wins"])
    rows += [row("Издержки", "мейкер", fmt_num(mk), "bps", "комиссия лимитки"), row("Издержки", "тейкер", fmt_num(tk), "bps", "комиссия рыночной"),
             row("Издержки", "возврат", fmt_num(rb * 100), "%", "возврат комиссии"), row("Издержки", "позиция", fmt_num(P.POS_USD), "$", "на сделку: маржа %s $ × плечо %d (В-238)" % (fmt_num(P.MARGIN_USD), P.LEVERAGE)),
             row("Издержки", "номинал_движка", fmt_num(stake), "$", "счёт движка; $ страниц = × %s" % fmt_num(P.SCALE)),
             row("Издержки", "фандинг", "в P&L", "", "история Binance, Σ %s $ окон" % ru(round(P.usd(fund), 2)), "вкл.")]
    # periods
    per = D["index"]["per"]
    cnt = lambda p: "%d сд., Σ %s $" % (per[p][0], ru(round(P.usd(per[p][1]), 2))) if p in per else "нет сделок"      # В-238: $ per position of 1 500 $
    rows.append(row("Периоды", "D30", "окна %s, вход %s…%s" % ("+".join(rv["wins"]), rv["lo"], rv["hi"]), "", PERIOD_RU["D30"] + ", " + cnt("D30") + ", этот конфиг"))
    if P2:
        sc = D["scopes"]
        for p in ("FJ", "SEL", "JAN", "N1"):
            if p in per:
                rows.append(row("Периоды", p, "окна %s, сутки %d…%d" % ("+".join(sc[p][0]), sc[p][1], sc[p][2]), "", PERIOD_RU[p] + ", " + cnt(p)))
        rows.append(row("Периоды", "FJ_SEL_JAN_N1", os.path.basename(D["other_bin"]), "", "движок прочих периодов"))
        diff = ["%s=%s" % (r["key"], r["other"]) for r in rows if r["kind"] == "param" and r["other"] != r["val"]]
        rows.append(row("Периоды", "отличия", " ".join(diff), "", "прочие периоды против D30"))
    for r in rows:
        if r["key"] in UNUSED and r["kind"] in ("param", "avail"):
            r["sec"] = UNUSED_SEC
    title = "Конфиг прогона «Сделки» · данные v %d · D30: %s" % (D["index"]["v"], cnt("D30"))
    text = render_text(title, rows)
    nrun = sum(1 for r in rows if r["kind"] == "param")
    print("полей в params meta.json: %d; строк параметров прогона: %d; доступных ключей вне прогона: %d; всего строк: %d" % (nfield, nrun, sum(1 for r in rows if r["kind"] == "avail"), len(text.splitlines())))
    doc = dict(title=title, v=D["index"]["v"], sections=SECTIONS, rows=rows, other_label="FJ, SEL, JAN, N1 (" + os.path.basename(D.get("other_bin", "")) + ")" if P2 else None)
    return text, doc


def render_text(title, rows):
    out = ["# " + title, "# ключ = значение  # пояснение · состояние · допустимо; ключи — ключи движка"]
    for s in SECTIONS:
        rs = [r for r in rows if r["sec"] == s]
        if not rs:
            continue
        out += ["", "[%s]" % s]
        for r in rs:
            tail = " · ".join(x for x in (r["note"], r["state"], ("допустимо: " + r["allowed"]) if r["allowed"] else "", ("прочие периоды: " + r["other"]) if r.get("other") not in (None, r["val"]) and r["kind"] == "param" else "") if x)
            out.append(line(r["key"], r["val"], r["unit"], tail, r["brief"]))
    return "\n".join(out) + "\n"


def config_keys(text):
    """Строка ключей движка из конфига: разделы параметров, кроме выключенных фильтров и строк-описаний (без единиц).
    TK-804 (проверяющий FIX 2): поля Debug без своего ключа `set` (engine_keys.DEBUG_ONLY: je) — пропуск;
    прочий ключ, которого нет в `Params::set`, — ошибка (не молчаливый пропуск); ключ — один раз."""
    keys = {v[0]: v[1] for v in F.values()}
    debug = {f[0] for _, f, _ in E.DEBUG_ONLY} - set(E.BY_KEY)
    out, seen, sect = [], set(), None
    for ln in text.splitlines():
        if ln.startswith("["):
            sect = ln
            continue
        m = re.match(r"^([a-z_0-9]+) = (\S+)", ln)
        if not m or sect in ("[Правила владельца]", "[Данные]", "[Монеты]", "[Периоды]") or "нет в движке прогона" in ln:
            continue
        k, v = m.groups()
        if k in debug:
            continue                      # Debug field without a set key (je = e when jw > 0)
        if k not in E.BY_KEY:
            raise ValueError("конфиг: ключа %s нет в движке (Params::set): %s" % (k, ln.strip()))
        if keys[k] == "s" or k in seen:
            continue                      # feature filter: off (—) — there is no key; jw — a field of entry and exit, one value
        seen.add(k)
        out.append("%s=%s" % (k, v))
    return " ".join(out)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sp = ap.add_subparsers(dest="cmd", required=True)
    for n in ("build", "publish"):
        b = sp.add_parser(n)
        b.add_argument("--run", required=True)
        b.add_argument("--other-meta", default="")
        b.add_argument("--out", default="")
    k = sp.add_parser("keys")
    k.add_argument("file")
    a = ap.parse_args(argv)
    if a.cmd == "keys":
        print(config_keys(open(a.file, encoding="utf-8").read()))
        return 0
    marked, doc = build(a)
    text = re.sub(r" !$", "", marked, flags=re.M)        # config.txt and «copy» — without the marks of the collapsed view
    if a.out:
        open(a.out, "w", encoding="utf-8", newline="\n").write(text)
    if a.cmd == "publish":
        r = subprocess.run(SSH + ["cat > %s/data/trades/config.txt.tmp && mv %s/data/trades/config.txt.tmp %s/data/trades/config.txt" % (PAGE, PAGE, PAGE)], input=text.encode("utf-8"))
        if r.returncode:
            return r.returncode
        print("data/trades/config.txt выложен")
        tips = json.load(open(os.path.join(HERE, "config_tips.json"), encoding="utf-8"))
        tips.update(E.TIPS)       # TK-804: engine key hints — from engine_keys.json (keys.tsv), the other rows are in config_tips.json
        nokey = [r["key"] for r in doc["rows"] if r["key"] not in tips]
        if nokey:
            raise SystemExit("нет подсказки (config_tips.json): %s" % ", ".join(nokey))
        for name, obj in (("run.json", doc), ("tips.json", tips)):      # the «Config» tab: config rows and hints (key → text)
            r = subprocess.run(SSH + ["mkdir -p {p}/data/config && cat > {p}/data/config/{n}.tmp && mv {p}/data/config/{n}.tmp {p}/data/config/{n}".format(p=PAGE, n=name)],
                               input=json.dumps(obj, ensure_ascii=False, separators=(",", ":")).encode("utf-8"))
            if r.returncode:
                return r.returncode
        print("data/config/run.json (%d строк), tips.json (%d подсказок) выложены" % (len(doc["rows"]), len(tips) - 1))
        return push_text(marked)
    if not a.out:
        sys.stdout.write(text)
    return 0


def push_text(text):
    sys.path.insert(0, HERE)
    import eq_block
    b = dict(id="run-config", title="Конфиг прогона", type="config", order=10, collapsed=True, text=text.rstrip("\n"))
    rc = eq_block.remote("push", b["id"], json.dumps(b, ensure_ascii=False))
    print("блок run-config выложен" if rc == 0 else "блок: ошибка")
    return rc


if __name__ == "__main__":
    sys.exit(main())
