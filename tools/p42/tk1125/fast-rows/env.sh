# Glue: TK-1125 fast rows, srv. The compiler of /opt/rbuild; nothing is written under / (its disk is full).
B=/opt/rbuild; W=/dev/shm/tk1125-rows
export RUSTUP_HOME=$B/rustup CARGO_HOME=$B/cargo PATH=$B/cargo/bin:$PATH LC_ALL=C CARGO_INCREMENTAL=0 HOME=/root
