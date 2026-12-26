cd /dev/shm/tk1125-ev18; D=d/incremental_book_L2
one() { zcat d/incremental_book_L2-$1-$2.csv.gz | ./fb_v csv $1 $2 $3 $4; }; export -f one
pair() { one $1 $2 - /dev/shm/tk1125-ev18/$1-$2.end; one $1 $3 /dev/shm/tk1125-ev18/$1-$2.end -; }; export -f pair
( one XPLUSDT 20758 - - ; one MAGMAUSDT 20762 - -; one 1000CATUSDT 20759 - - ) > csv-a.out 2>&1 &
( pair MAGMAUSDT 20758 20759; pair BTWUSDT 20759 20760 ) > csv-b.out 2>&1 &
pair JCTUSDT 20758 20759 > csv-c.out 2>&1 &
pair ARIAUSDT 20762 20763 > csv-d.out 2>&1 &
wait; echo done > csv.ok
