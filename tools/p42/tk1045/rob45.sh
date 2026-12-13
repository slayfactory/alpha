#!/bin/bash
# TK-1045: the monthly table + robustness block of the headline cells, by the reused TK-1036 reader (tools/p42/tk1036/robust36.py; its header text says TK-1036).
#   systemd-run --unit=tk1045-rob-<fam> --collect -p MemoryMax=20G -p Nice=10 bash /data/tk1045/code/rob45.sh h418|h383
export PYTHONPATH=/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3
export ROB_COMPACT=1
N=/data/tk1045/out/robust; mkdir -p $N
if [ "$1" = h418 ]; then
  NEI="base=x_e25_cn"; for D in 0 30 60 100; do for X in 5 10 20 30; do NEI="$NEI;D$D X$X=b_d${D}x$X"; done; done
  export ROB_NEIGH="$NEI;own-price Y30=t_y30;own-price Y60=t_y60;own-price Y100=t_y100"
  export ROB_CELLS=b_d0x10,b_d0x20,b_d30x10,b_d30x20,t_y60,t_y100
else
  export ROB_NEIGH="base=x_e25_cn;F0a H0 s2.5 fzf0=f0a;F0b H0 s6 fzf0=f0b;F1 H1 k6 s2.5 fzf0=f1;F1k H1 k4 s2.5 fzf0=f1k;F1s H1 k6 s6 fzf0=f1s;F2 H2 s2.5 fzf0=f2;F2s H2 s6 fzf0=f2s;F3 H3 s2.5 fzf0=f3;F3s H3 s6 fzf0=f3s;F0n H0 s6 fzf-1=f0n;F1n H1 k6 s6 fzf-1=f1n;F1kn H1 k4 s6 fzf-1=f1kn;F2n H2 s6 fzf-1=f2n;F3n H3 s6 fzf-1=f3n"
  export ROB_CELLS=f1n,f0n,f2n,f3n,f1kn,f1,f0a
fi
/data/tk592/venv/bin/python /data/tk1045/code/robust36.py /data/tk1045/run/$1/run > $N/robust_$1.md 2> $N/robust_$1.err
