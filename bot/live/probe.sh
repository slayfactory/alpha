#!/bin/sh
# TK-1129: on srv, from a copy of the repository: `sh bot/live/probe.sh build` builds `lines-probe`;
# `sh bot/live/probe.sh run <binary> <minutes>` listens on cores 3-4 and writes /data/tk1129-lines/<start>.csv.
set -eu
D=/data/tk1129-lines
export PATH="/root/.cargo/bin:$PATH"
case "$1" in
build)
    systemd-run --wait --collect --unit=tk1129-lines-build -p MemoryMax=12G --working-directory="$PWD" \
        -E HOME=/root -E BOT_COMMIT="${BOT_COMMIT:-unknown}" \
        /bin/sh -c "/root/.cargo/bin/cargo build -p alpha-bot-live --release --bin lines-probe -j 4 > $D/build.log 2>&1" || true
    tail -n 12 "$D/build.log"
    install -m 755 target/release/lines-probe "$D/bin/lines-probe"
    md5sum "$D/bin/lines-probe"
    ;;
run)
    out="$D/$(date -u +%Y%m%d-%H%M).csv"
    systemd-run --collect --unit=tk1129-lines -p AllowedCPUs=3-4 -p MemoryMax=1G \
        "$2" run --out "$out" --minutes "$3"
    echo "$out"
    ;;
*)
    echo "probe.sh build | run <binary> <minutes>" >&2
    exit 2
    ;;
esac
