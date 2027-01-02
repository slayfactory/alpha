V=/root/tk1129-hlverify; cd $V; rm -f o-*.txt
run() { V_SEEDS=40 V_WORLD=$3 ./t-$1 $2 --nocapture --test-threads=1 2>&1 | grep -o "H[0-9]* .*\|test result.*\|panicked.*" > o-$1-$2$3.txt; }
export -f run
{ for t in h12_ h11_ h3_ h9_ h8_ h5_ h2_; do for b in old mid new fix; do echo $b $t; done; done; for w in 0 1 2 3 4 5; do for b in old mid new fix; do echo $b h1_ $w; done; done; } | xargs -P 3 -L 1 bash -c 'run "$@"' _
echo "done $SECONDS s"
