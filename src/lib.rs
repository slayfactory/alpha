//! alpha: the П-42 breakout engine (`breakout`) and the market collectors
//! (`collector`, on hold). Architecture — `docs/ARCHITECTURE.md`.

pub mod alloc_count;
pub mod breakout;
pub mod wickentry;
pub mod wickfit;
pub mod wickwalk;
pub mod wickwin;
// Коллекторы — epoll, AF_PACKET, eventfd, sched_setaffinity: только Linux
// (живут на srv). На Windows модуль не собирается (TK-635).
#[cfg(target_os = "linux")]
pub mod collector;
pub mod wicknull;

/// Гейт GC требует мерить аллокации на горячем пути счётчиком на глобальном
/// аллокаторе. Обёртка стоит один инкремент потоковой переменной на выделение,
/// поэтому включена всегда: под `cfg(test)` она мерила бы сборку, которая
/// в бою не работает.
#[cfg(not(feature = "mimalloc"))]
#[global_allocator]
static GLOBAL: alloc_count::CountingAllocator = alloc_count::CountingAllocator;

#[cfg(feature = "mimalloc")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;
