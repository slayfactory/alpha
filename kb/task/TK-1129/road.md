# TK-1129: the bot's own road, from the print's receive stamp to the order's write (В-407, 1.01.2027)

## The split before the cuts (commit 87b36c076; srv, loopback, spinning thread, n 1 000, load 5: under load; µs p50 / p99, measured)

- stamp → read 12.3 / 45 · record opened 1.5 / 4.3 · WebSocket + JSON 1.1 / 2.9 · core 1.4 / 4.3
- hands' checks + order text 7.7 / 31 · frame + seal 3.2 / 6.4 · write syscall 29 / 132 · **whole 59 / 177**
- Loopback's own receiving side, inside the write, no network card has it: ≈ 23 µs (write 38.5 → 15.5 with it moved to another CPU).
