#!/bin/sh
# Runs on srv, inside the crate's directory: `sh srv.sh build` or `sh srv.sh run`.
set -eu
export PATH="/root/.cargo/bin:$PATH"
case "$1" in
build)
    cargo build --release -q
    ;;
run)
    d=$(mktemp -d)
    openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -days 2 -subj /CN=localhost \
        -addext subjectAltName=DNS:localhost -addext basicConstraints=critical,CA:FALSE \
        -keyout "$d/key.pem" -out "$d/cert.pem" 2>/dev/null
    # busy % of all cores over 10 s
    busy() {
        a=$(awk '/^cpu /{print $2+$3+$4+$7+$8+$9, $5+$6}' /proc/stat)
        sleep 10
        b=$(awk '/^cpu /{print $2+$3+$4+$7+$8+$9, $5+$6}' /proc/stat)
        echo "$a $b" | awk '{printf "%d", 100 * ($3 - $1) / ($3 - $1 + $4 - $2)}'
    }
    # start after a minute under 8 %, wait for it at most 90 minutes
    n=0
    tries=0
    while [ $n -lt 6 ]; do
        if [ "$(busy)" -lt 8 ]; then n=$((n + 1)); else n=0; fi
        tries=$((tries + 1))
        [ $tries -lt 540 ] || { echo "srv never quiet"; exit 1; }
    done
    uptime
    # an engine run on the machine would spoil the figures
    pgrep -x alpha && { echo "an engine run is on"; exit 1; }
    # the machine's load through the run: the bench itself is at most 3 of 8 cores (38 %)
    (while :; do echo "load $(date +%T) busy $(busy) %" >>"$d/load"; done) &
    w=$!
    ./target/release/robot-speed /data/p42-tk599/tick-store 2026-12-04 "$d"
    kill $w
    cat "$d/load"
    uptime
    rm -r "$d"
    ;;
esac
