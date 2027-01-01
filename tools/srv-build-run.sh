#!/usr/bin/env bash
# TK-499 (В-103): раннер сборки на сервере 5.231.25.224 (вместо calc-build-run.sh). Клиенты (tools/vps-check.sh,
# tools/p42/build-srv.sh) выкладывают его версией /opt/rbuild/run-srv.<md5>.sh (TK-614: общий run-srv.sh не перезаписывается)
# и зовут по ssh:
#   [RBUILD_ID=<id>] [RBUILD_PRIO=0|1|2] run-srv.<md5>.sh <архив исходников> <файл команды>
# One build per slot (lock build.lock / build-2.lock), shared warm target-srv. JOBS = SRV_CORES (of 8): 6 jobs; a build that starts beside another gets 3, the first keeps its 6 (6 + 3);
# a run on the engine lock does not lower it: CPUWeight=10 on the build scope gives the run its cores (TK-1057, numbers below). nice 19, disk best-effort lowest, memory <= 12 GB.
# Очередь (TK-614, аудит TK-612 §4):
#  - порядок: приоритет (0 — бинарь критического пути, 1 — ворота/проверки, 2 — `all`), при равном — по приходу запроса
#    (файл $B/queue/<приоритет>-<нс прихода>-<id>); замок берёт только голова очереди;
#  - сборка идёт в именованном scope `rbuild-<id>`; `bash $B/cancel.sh <id>` снимает запрос из очереди или останавливает
#    только этот scope (rc 73, результат не сохраняется, `install` не выполняется);
#  - в файл команды экспортируется RBUILD_T0 — время прихода запроса (tools/rbuild-install.sh: старый запрос не затирает новый);
#  - сирота: клиент (ssh) умер, пока запрос ждал в очереди, — выходим, не собирая впустую (rc 74);
#  - одно содержимое: запросы с тем же деревом и той же командой, пришедшие до начала чужой сборки, берут её результат
#    (ключ — хеш содержимого файлов без mtime + файл команды); результат собранный ДО прихода запроса не берётся —
#    проверки E-011 («пересборка не зависит от прежней сборки») подряд идущие шаги пересобирают, а не читают кэш.
#  - кэш бинарей (TK-1057): файл команды со строкой «# rbuild-cache-probe» сначала идёт в распакованном дереве с RBUILD_CACHE_PROBE=1;
#    попадание в /opt/rbuild/cache (tools/rbuild-cache.sh) отдаёт бинарь без очереди и без слота.
# Совместимость: раннеры старой версии берут build.lock напрямую, без очереди — очередь их не видит.
# RBUILD_DIR — каталог раннера (по умолчанию /opt/rbuild; другой — только для проверки самого раннера).
set -u
ARC="$1"; CMDF="$2"
B="${RBUILD_DIR:-/opt/rbuild}"
export RUSTUP_HOME=$B/rustup CARGO_HOME=$B/cargo PATH=$B/cargo/bin:$PATH LC_ALL=C RBUILD_DIR=$B   # RBUILD_DIR: the binary cache (tools/rbuild-cache.sh) follows the runner directory
P0=$PPID
T0="${RBUILD_T0:-$(date +%s.%N)}"; TNS=$(date +%s%N)   # RBUILD_T0: the time of the request when it first went to Sofia (TK-1057), so that a late fallback never replaces a newer binary
Q=$B/queue; RUN=$B/running; CAN=$B/cancel
mkdir -p "$Q" "$RUN" "$CAN" "$B/res"
ID=$(printf '%s' "${RBUILD_ID:-$$}" | tr -c 'A-Za-z0-9_.' '_')
PRIO="${RBUILD_PRIO:-2}"; case "$PRIO" in [0-9]) ;; *) PRIO=2 ;; esac
alive() { [ -n "$1" ] && [ -d "/proc/$1" ]; }
# id занят живым запросом — добавляем свой pid (отмена адресует id)
for f in "$Q"/?-*-"$ID" "$RUN/$ID"; do [ -e "$f" ] && alive "$(cat "$f" 2>/dev/null)" && { ID=$ID.$$; break; }; done
ME=$PRIO-$TNS-$ID
gone() { [ "$(ps -o ppid= -p $$ | tr -d ' ')" != "$P0" ]; }   # клиентская сессия sshd закрылась — нас усыновил init
PRE=$B/pre-$$
cleanup() { rm -rf "$PRE"; rm -f "$ARC" "$CMDF" "$Q/$ME" "$RUN/$ID" "$CAN/$ID" "$Q/.$ME.tmp"; }
trap cleanup EXIT
trap 'exit 143' TERM HUP INT
echo $$ > "$Q/.$ME.tmp" && mv "$Q/.$ME.tmp" "$Q/$ME"
echo "rbuild: id=$ID prio=$PRIO, отмена: bash $B/cancel.sh $ID"
rm -rf "$PRE" && mkdir -p "$PRE" && tar --warning=no-timestamp -xzf "$ARC" -C "$PRE" || exit 70
KEY=$( { (cd "$PRE" && find . -type f -print0 | sort -z | xargs -0 -r sha256sum); cat "$CMDF"; } | sha256sum | cut -c1-16)
# TK-1057: cache probe. A command file that carries the exact line "# rbuild-cache-probe" is first run in the unpacked tree with
# RBUILD_CACHE_PROBE=1 (tools/rbuild-cache.sh): rc 0 = the binary came from /opt/rbuild/cache and is installed — no queue, no slot, no compiler;
# rc 99 = a miss, go on to the queue; any other rc = a broken probe, ignored (the real run shows the error).
if grep -qx "# rbuild-cache-probe" "$CMDF"; then
  PO=$(cd "$PRE" && RBUILD_CACHE_PROBE=1 RBUILD_T0=$T0 bash "$CMDF" 2>&1); PRC=$?
  if [ $PRC -eq 0 ]; then printf '%s\n' "$PO"; echo "rbuild: cache hit, no build ($(awk -v a="$T0" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b - a}') s)"; exit 0; fi
  [ $PRC -ne 99 ] && { echo "rbuild: cache probe rc=$PRC (ignored):"; printf '%s\n' "$PO" | tail -5; }
fi
# голова очереди: первая живая запись — моя; мёртвые записи (раннер убит) подчищаем
qhead() {
  local f
  for f in $(ls "$Q"); do
    [ "$f" = "$ME" ] && return 0
    alive "$(cat "$Q/$f" 2>/dev/null)" && return 1
    rm -f "$Q/$f"
  done
  return 1
}
# чужая сборка того же содержимого, начатая после прихода запроса, — берём её результат (замок содержимого — только на чтение/запись, не на ожидание)
reuse() {
  [ -e "$B/res/$KEY.rc" ] || return 1
  exec 8>"$B/res/$KEY.lock"; flock -n 8 || return 1
  if [ -e "$B/res/$KEY.rc" ] && awk -v s="$(cat "$B/res/$KEY.start")" -v t="$T0" 'BEGIN{exit !(s >= t)}'; then
    echo "rbuild: результат сборки того же содержимого ($KEY), начатой после прихода запроса"
    cat "$B/res/$KEY.out"; RC=$(cat "$B/res/$KEY.rc"); exec 8>&-; exit "$RC"
  fi
  exec 8>&-; return 1
}
# TK-755 (владелец: «а почему очередь стояла вообще у нас же есть и софия и срв»): два слота — две сборки одновременно.
# Слот 1 (SL="") — прежние build.lock / target-srv / src-srv / out-srv.log (раннеры старой версии берут только его),
# слот 2 (SL="-2") — build-2.lock / target-srv-2 / src-srv-2 / out-srv-2.log. Замок слота берёт голова очереди — первый свободный.
slot_try() { exec 9>"$B/build$1.lock" && flock -n 9; }
SL=
W=0
while :; do
  reuse
  if qhead; then
    if slot_try ""; then SL=; break; fi
    if slot_try "-2"; then SL=-2; break; fi
  fi
  [ -e "$Q/$ME" ] || { echo "rbuild: запрос $ID снят с очереди (cancel)"; exit 73; }
  gone && { echo "rbuild: клиент ушёл — запрос $ID снят"; exit 74; }
  sleep 1; W=$((W + 1)); [ $W -ge 7200 ] && { echo "rbuild: очередь/замки $B/build*.lock заняты > 2 ч"; exit 75; }
done
export SLOT_TGT=$B/target-srv$SL
OTH=-2; [ -n "$SL" ] && OTH=
if ( exec 7>"$B/build$OTH.lock"; flock -n 7 ) 2>/dev/null; then ALONE=1; else ALONE=0; fi   # соседний слот свободен?
echo $$ > "$RUN/$ID"; rm -f "$Q/$ME"
[ -e "$CAN/$ID" ] && { echo "rbuild: запрос $ID отменён"; exit 73; }
# Cores: all under nice 19 and CPUQuota. TK-1057 (26.12): no cap of 2 jobs while a run holds the engine lock - a run can end a minute later and the build kept the cap to its end.
# Measured 26.12 on srv (8 cores), 8 busy loops of weight 100 in system.slice, 8 rounds of 20 s: alone 142.5 CPU-s; beside one build scope 132.4 with 6 jobs (-7.1 %),
# 133.0 with 2 (-6.7 %), 135.8 with 4 (-4.7 %): the weight decides, not the job count. Two build scopes (2 rounds): -18 % at 3 + 3 and -18 % at 1 + 1.
# A run started outside system.slice (in an ssh session, not by systemd-run) is not covered by the weight: it lost 43 % with 2 jobs and 47 % with 6 (2 rounds).
# CPU time only: the loops do not load memory. A run that leaves cores idle now has up to 6 rustc beside it, not 2; what that costs it in memory speed is not measured.
JOBS=$((ALONE ? ${SRV_CORES:-6} : 3))
export JOBS RBUILD_T0=$T0
FREE=$(df --output=avail -BG "$B" | tail -1 | tr -dc 0-9)
# запас диска 10 ГБ (решение владельца по Софии В-232 — тем же правилом) + рост target одной сборки (SRV_FOOT_GB, замер TK-755), при занятом соседе — двух
NEED=$((10 + ${SRV_FOOT_GB:-2} * (2 - ALONE)))
[ "$FREE" -lt "$NEED" ] && { echo "rbuild: свободно ${FREE}G < ${NEED}G — target слота $SL сброшен"; rm -rf "$SLOT_TGT" "$SLOT_TGT-dbg" "$SLOT_TGT-lint" "$SLOT_TGT-chk"; }
SRC=$B/src-srv$SL
rm -rf "$SRC" && mv "$PRE" "$SRC" && cd "$SRC" || exit 70
# E-011: tar хранит mtime файлов, cargo считает крейт свежим, если исходники не новее прежней сборки в общем target, —
# результат должен зависеть только от содержимого дерева: исходникам своего крейта mtime = сейчас
find src looks bot -name '*.rs' -exec touch {} + 2>/dev/null; for f in build.rs Cargo.toml; do [ -e "$f" ] && touch "$f"; done   # touch без проверки создал бы пустой build.rs
echo "rbuild: слот ${SL:-1}, ядер $JOBS (сосед $([ $ALONE = 1 ] && echo свободен || echo занят)), свободно ${FREE}G, target $(du -sm "$SLOT_TGT" 2>/dev/null | cut -f1) МБ"
OUT=$B/out-srv$SL.log
START=$(date +%s.%N)
# TK-1057: CPUWeight=10: the job count is read at the start, a run that starts later gets the cores anyway (nice 19 does not count between cgroups). Trial 24.12, two cores, 8 s:
# a loaded unit against the build scope 8.0 / 8.4 CPU-s without the weight, 14.7 / 2.2 with it
systemd-run --scope -q --unit="rbuild-$ID" -p CPUQuota=$((JOBS * 100))% -p CPUWeight=10 -p MemoryMax=12G nice -n 19 ionice -c 2 -n 7 bash "$CMDF" >"$OUT" 2>&1; RC=$?
[ $RC -ne 0 ] && [ -e "$CAN/$ID" ] && { echo "rbuild: запрос $ID отменён во время сборки (rc $RC), результат не сохранён"; tail -5 "$OUT"; exit 73; }
if [ $RC -eq 0 ]; then tail -60 "$OUT"; else grep -A2 -e '^error' -e '^warning' -e FAILED -e panicked "$OUT" | head -150; echo "--- хвост"; tail -25 "$OUT"; fi > "$B/res/$KEY.out.new"
# результат пишем под замком содержимого с таймаутом: раннер старой версии мог занять его на всё ожидание, ждать его нельзя (взаимная блокировка)
if exec 8>"$B/res/$KEY.lock" && flock -w 20 8; then
  mv "$B/res/$KEY.out.new" "$B/res/$KEY.out"; echo "$START" > "$B/res/$KEY.start"; echo "$RC" > "$B/res/$KEY.rc.new"; mv "$B/res/$KEY.rc.new" "$B/res/$KEY.rc"
  exec 8>&-
else
  mv "$B/res/$KEY.out.new" "$B/res/$KEY.out.own"
fi
cat "$B/res/$KEY.out" 2>/dev/null || cat "$B/res/$KEY.out.own"
find "$B/res" -type f -mmin +1440 -delete 2>/dev/null; find "$CAN" -type f -mmin +1440 -delete 2>/dev/null
exit $RC
