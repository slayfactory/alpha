#!/bin/sh
# TK-1129, on srv: both days' orders through the three doors, the live door's orders and answers through the real connection
# (the verifier's doors_wire.rs and its peer), with the head's bot/ in /root/tk1129-full/work. usage: road-days.sh
# Out: /root/tk1129-road/days, beside the verifier's files of bbb93d036 (/root/tk1129-verify-road/out-r-doors).
set -e
export PATH=/root/.cargo/bin:$PATH CARGO_BUILD_JOBS=3
V=/root/tk1129-verify-road W=/root/tk1129-full/work O=/root/tk1129-road/days
cd $W
mkdir -p bot/replay/examples ../fuzz/src $O
cp $V/doors_wire.rs bot/replay/examples/doors.rs
cp $V/fuzz/src/peer.rs ../fuzz/src/peer.rs
cp bot/replay/Cargo.toml $O/Cargo.toml.was
cat >>bot/replay/Cargo.toml <<'T'
alpha-bot-hands = { path = "../hands" }
alpha-bot-net = { path = "../net" }
alpha-bot-wire = { path = "../wire" }
libc = "0.2"
ring = "0.17"
rustls = { version = "0.23", default-features = false, features = ["ring", "std", "tls12"] }
rcgen = { version = "0.13", default-features = false, features = ["crypto", "pem", "ring"] }
T
nice cargo build --release -p alpha-bot-replay --example doors 2>$O/build.log || { grep -A12 "^error" $O/build.log | head -40; cp $O/Cargo.toml.was bot/replay/Cargo.toml; exit 1; }
cp $O/Cargo.toml.was bot/replay/Cargo.toml
for d in 2026-12-28 2026-04-14; do
  mkdir -p $O
  nice target/release/examples/doors /dev/shm/tk1125-day30/store $d flat $O >$O/$d.log 2>&1
  echo "exit $?"
  grep -E "^replay|^dry|^live|requests|wires" $O/$d.log | cut -c1-260
  for k in replay dry live; do
    cmp -s $O/$d-flat-$k.tsv $V/out-r-doors/$d-flat-$k.tsv && echo "$d $k: the same file" || echo "$d $k: DIFFERS"
  done
done
echo END
