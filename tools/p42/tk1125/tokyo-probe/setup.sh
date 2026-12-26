#!/usr/bin/env bash
# TK-1125, В-378: the machine in Google Cloud Tokyo, from the owner's PC. `setup.sh <address>`: takes the binary from srv and puts it, the pool file
# and the two scripts there by one ssh call, which installs chrony and starts the three units (install.sh).
set -euo pipefail
IP="${1:?address of the probe machine}"
HERE="$(cd "$(dirname "$0")" && pwd)"
. "$HERE/common.sh"
STAGE="$(mktemp -d)"; trap 'rm -rf "$STAGE"' EXIT
# The binary with the loader and libc of its build side (srv): Debian 12 has glibc 2.36, the build asks for 2.39. Nothing of the machine's libc is used.
ssh -n "${SSH_ID[@]}" root@5.231.25.224 "rm -rf /dev/shm/tk1125-bundle && mkdir -p /dev/shm/tk1125-bundle/lib && cp -L $SRV_BIN /dev/shm/tk1125-bundle/alpha && cd /lib/x86_64-linux-gnu && cp -L ld-linux-x86-64.so.2 libc.so.6 libm.so.6 libgcc_s.so.1 /dev/shm/tk1125-bundle/lib/ && tar -C /dev/shm/tk1125-bundle -cf - alpha lib; rm -rf /dev/shm/tk1125-bundle" | tar -C "$STAGE" -xf -
cp "$HERE/install.sh" "$HERE/clock.sh" "$HERE/pool.json" "$STAGE/"
tar -C "$STAGE" -czf - alpha lib install.sh clock.sh pool.json |
  ssh "${PROBE_SSH[@]}" "probe@$IP" 'mkdir -p tk1125 && tar -xzf - -C tk1125 && sudo bash tk1125/install.sh'
