#!/usr/bin/env bash
# TK-794: окно n2 (сутки после 24.11) — листинг Binance → c539 → докачка в общий dl → дерево (T0 = 05.11) → `breakout convert`. Только srv, без движка счёта.
# Шаги как у `tk710_thru.sh` (listing / universe / tk621_dl / tk621_restfill), дерево — `tk626_prep.build_tree` без охраны заморозки (окно не из freeze; сделки не читаются).
# Запуск: systemd-run --unit=tk794-prep --collect -p Nice=19 -p CPUQuota=200% -p MemoryMax=24G bash tk794_n2_prep.sh [D]    (D — последние ЗАВЕРШЁННЫЕ сутки UTC, по умолчанию вчера)
set -uo pipefail
C=${C:-/data/p42-tk710/code/tools/p42}                               # tk621_*.py, tk626_prep.py, tk616_forward.py (копия master TK-710)
R=${R:-/data/p42-tk794}
DL=${DL:-/data/p42-tk616/fwd/dl}
REST=${REST:-/data/p42-tk616/fwd/rest}
PY=${PY:-/data/tk592/venv/bin/python}
BIN=${BIN:-/data/p42-tk616/alpha-mk.396989e9}                        # тот же бинарь `convert`, что у кэшей n1 / wc (md5 396989e9…)
BASE=${BASE:-/data/p42-tk621/universe}
T0=${T0:-2026-11-05}                                                 # 20 суток истории до 25.11 (как у m0N)
D=${1:-$(date -u -d yesterday +%F)}
mkdir -p "$R/list" "$R/n2"
LOG=$R/prep.log
say() { echo "$(date -u +%FT%TZ) n2 $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
[ "$(date -u +%F)" \> "$D" ] || fail "сутки $D ещё не закончились"
[ ! -e "$R/n2/tree" ] || fail "$R/n2/tree уже есть"
rm -f "$R/READY"
say "старт D=$D T0=$T0"
[ "${SKIP_LIST:-0}" = 1 ] && [ -s "$R/list/files.tsv" ] || { python3 "$C/tk621_list.py" "$R/list" 2026-07-01 "$D" >> "$LOG" 2>&1 || fail list; }
PREVDAY=$(date -u -d "$D - 1 day" +%F)
ND=$(awk -F'\t' -v d="$D" '$1=="aggTrades" && $3==d' "$R/list/files.tsv" | wc -l)
NP=$(awk -F'\t' -v d="$PREVDAY" '$1=="aggTrades" && $3==d' "$R/list/files.tsv" | wc -l)
say "опубликовано aggTrades: $D — $ND файлов, $PREVDAY — $NP"
[ "$NP" -gt 0 ] && [ $((ND * 100)) -ge $((NP * 99)) ] || fail "сутки $D опубликованы не полностью"
# минутки за D публикуются позже сделок (01.12: у 60 контрактов не было минуток за 30.11 — прогон прошёл и потерял сделку): контракт со сделками за D без минуток за D = отказ
NK=$(LC_ALL=C comm -23 <(awk -F'	' -v d="$D" '$1=="aggTrades" && $3==d {print $2}' "$R/list/files.tsv" | LC_ALL=C sort -u) <(awk -F'	' -v d="$D" '$1=="klines" && $3==d {print $2}' "$R/list/files.tsv" | LC_ALL=C sort -u) | wc -l)
[ "$NK" -eq 0 ] || fail "сутки $D: минутки опубликованы не полностью (контрактов без минуток: $NK)"
PREVU=$(ls -d /data/p42-tk616/fwd/thru-*/universe 2>/dev/null | LC_ALL=C sort | tail -1)
python3 "$C/tk626_prep.py" universe --list-dir "$R/list" --base-dir "$BASE" --d "$D" --out "$R/universe" --only crypto ${PREVU:+--prev "$PREVU"} >> "$LOG" 2>&1 || fail universe
# вселенная n2 = c539 ∩ контракты с aggTrades в сутки D (как у n1: c539 ∩ список на последние сутки); выбывшие до 14.11 монеты (17) не берутся
awk -F'\t' -v d="$D" '$1=="aggTrades" && $3==d {print $2}' "$R/list/files.tsv" | LC_ALL=C sort -u > "$R/list/live-on-D.txt"
tr ',' '\n' < "$R/universe/symbols-crypto.txt" | LC_ALL=C sort -u | LC_ALL=C comm -12 - "$R/list/live-on-D.txt" | paste -sd, > "$R/universe/symbols-n2.txt"
[ -e "$R/universe/symbols-crypto-c539.txt" ] || cp "$R/universe/symbols-crypto.txt" "$R/universe/symbols-crypto-c539.txt"
cp "$R/universe/symbols-n2.txt" "$R/universe/symbols-crypto.txt"
say "вселенная n2: c539 $(tr ',' '\n' < "$R/universe/symbols-crypto-c539.txt" | grep -c .), с сутками $D в листинге $(tr ',' '\n' < "$R/universe/symbols-crypto.txt" | grep -c .)"
# файлы ≤ 13.11, которых нет: ссылки старых деревьев мертвы (/data/p42-tk621/dl удалён до 29.11) — докачать с Binance по листингу (kind, sym, day, size, etag)
mkdir -p "$R/list-fix"
PYTHONPATH=$C $PY - "$R" "$DL" "$REST" "$T0" <<'EOF2' >> "$LOG" 2>&1 || fail restore-list
import os, sys
import tk626_prep as pr
R, DL, REST, T0 = sys.argv[1:5]
syms = pr.read_symbols(os.path.join(R, "universe", "symbols-crypto.txt"))
days = [d for d in pr.day_list(T0, pr.fw.d("2026-11-13"))]
kl, tr, _ = pr.sources(DL, REST)
need = set()
for s in syms:
    for d in days:
        if not pr.first_existing([t.format(s=s, d=d) for t in tr]):
            need.add(("aggTrades", s, d))
        if not pr.first_existing([t.format(s=s, d=d) for t in kl]):
            need.add(("klines", s, d))
rows = [l.rstrip("\n").split("\t") for l in open(os.path.join(R, "list", "files.tsv"))]
out = [r for r in rows if (r[0], r[1], r[2]) in need]
with open(os.path.join(R, "list-fix", "missing.tsv"), "w", encoding="utf-8", newline="\n") as f:
    f.writelines("\t".join(r) + "\n" for r in out)
print("восстановить (нет файла ≤ 13.11): нужно %d, есть в листинге %d" % (len(need), len(out)))
EOF2
say "докачка (общий каталог $DL, возобновляемо)"
rm -f "$DL/log/miss.tsv"
python3 "$C/tk621_dl.py" "$R/list" "$DL" 16 >> "$LOG" 2>&1 || fail download
[ ! -s "$DL/log/miss.tsv" ] || say "НЕ СКАЧАНО (строк $(wc -l < "$DL/log/miss.tsv")): $DL/log/miss.tsv"
python3 "$C/tk621_dl.py" "$R/list-fix" "$DL" 16 >> "$LOG" 2>&1 || fail download-fix
[ ! -s "$DL/log/miss.tsv" ] || say "НЕ СКАЧАНО (строк $(wc -l < "$DL/log/miss.tsv")): $DL/log/miss.tsv"
python3 "$C/tk621_restfill.py" "$R/list" "$REST" >> "$LOG" 2>&1 || fail restfill
say "дерево n2: T0 $T0, сутки до $D"
PYTHONPATH=$C $PY - "$R" "$DL" "$REST" "$T0" "$D" <<'EOF' >> "$LOG" 2>&1 || fail tree
import os, sys
import tk626_prep as pr
import tk616_forward as fw
R, DL, REST, T0, D = sys.argv[1:6]
syms = pr.read_symbols(os.path.join(R, "universe", "symbols-crypto.txt"))
days = pr.day_list(T0, fw.d(D))
kl, tr, fund = pr.sources(DL, REST)
cnt, miss = pr.build_tree(os.path.join(R, "n2", "tree"), syms, days, kl, tr, fund)
with open(os.path.join(R, "n2", "nofile.tsv"), "w", encoding="utf-8", newline="\n") as f:
    f.writelines("\t".join(r) + "\n" for r in miss)
print("n2 T0 %s: сутки %s…%s (%d), контрактов %d, минуток %d, сделок %d, funding %d, нет файла %d" % (T0, days[0], days[-1], len(days), len(syms), cnt["klines"], cnt["aggtrades"], cnt["funding"], len(miss)))
EOF
MISS=$(grep -o 'нет файла [0-9]*' "$LOG" | tail -1 | awk '{print $3}')
[ "${MISS:-1}" = 0 ] || fail "дерево неполное: нет файла ${MISS:-?} (минутки или сделки ещё не опубликованы)"
say "ворота дерева"
PYTHONPATH=$C $PY - "$R" "$D" <<'EOF' >> "$LOG" 2>&1 || fail check
import os, sys
import tk626_prep as pr
R, D = sys.argv[1:3]
syms = pr.read_symbols(os.path.join(R, "universe", "symbols-crypto.txt"))
w = os.path.join(R, "n2", "tree")
late = foreign = 0
for sub in ("aggtrades", "klines"):
    have = set(os.listdir(os.path.join(w, sub)))
    lack = [s for s in syms if s not in have]
    if lack:
        raise SystemExit("нет каталога %s: %s" % (sub, lack[:3]))
    foreign += len(have - set(syms))
    for s in syms:
        for fn in os.listdir(os.path.join(w, sub, s)):
            d = fn.split("-aggTrades-")[-1][:10] if sub == "aggtrades" else fn[:10]
            late += d.count("-") == 2 and d > D
if late or foreign:
    raise SystemExit("файлов позже %s — %d, контрактов вне вселенной — %d" % (D, late, foreign))
print("ворота дерева n2: контрактов %d, позже %s и чужих контрактов нет" % (len(syms), D))
EOF
P42_T0=$T0 "$BIN" breakout convert --src "$R/n2/tree/klines" --out "$R/n2/cache" --threads 4 > "$R/n2/convert.log" 2>&1 || fail "convert: $(tail -1 "$R/n2/convert.log")"
say "готово: $(tail -1 "$R/n2/convert.log")"
echo 0 > "$R/READY"
