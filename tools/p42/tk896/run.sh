#!/bin/bash
# usage: run.sh <unit-name> <script.py> [args...]  (srv; own systemd-run unit, 1 core, 6 GB; stdout -> /data/tk896/out/<unit>.txt)
U=$1; shift
systemd-run --unit=tk896-$U --collect --wait -p CPUQuota=100% -p MemoryMax=6G -p WorkingDirectory=/data/tk896/repo/tools/p42/tk896 \
  -p StandardOutput=file:/data/tk896/out/$U.txt -p StandardError=file:/data/tk896/out/$U.err /data/tk592/venv/bin/python "$@" >/dev/null 2>&1
echo "rc=$? unit=$U"; tail -3 /data/tk896/out/$U.err
