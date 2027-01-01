//! The day's archive is read as a stream (TK-1129): the machine is smaller than a large coin's day. The allocator counts what
//! this thread alone asks for.

use alpha_bot_live::warm::{step_of_csv, step_of_zip};
use alpha_bot_live::zip::first_file;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::io::Write;

struct Counting;

thread_local! {
    static COUNTING: Cell<bool> = const { Cell::new(false) };
    static BYTES: Cell<usize> = const { Cell::new(0) };
}

fn note(bytes: usize) {
    let _ = COUNTING.try_with(|c| {
        if c.get() {
            BYTES.with(|b| b.set(b.get() + bytes));
        }
    });
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        note(l.size());
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l)
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        note(n);
        System.realloc(p, l, n)
    }
}

#[global_allocator]
static A: Counting = Counting;

/// A zip of one deflated file, as far as the reader goes: the local header, the data, the directory and its end.
fn zip_of(text: &[u8]) -> Vec<u8> {
    let mut packer = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::fast());
    packer.write_all(text).unwrap();
    let packed = packer.finish().unwrap();
    let mut sum = flate2::Crc::new();
    sum.update(text);
    let le32 = |n: usize| u32::try_from(n).unwrap().to_le_bytes();
    // version, flags, method 8, time, date, sum, two lengths, the lengths of the name and of the extra
    let mut head = vec![20, 0, 0, 0, 8, 0, 0, 0, 0, 0];
    head.extend(sum.sum().to_le_bytes());
    head.extend(le32(packed.len()));
    head.extend(le32(text.len()));
    head.extend([1, 0, 0, 0]);
    let mut z = b"PK\x03\x04".to_vec();
    z.extend(&head);
    z.push(b'a');
    z.extend(&packed);
    let directory = z.len();
    z.extend(b"PK\x01\x02\x14\x00");
    z.extend(&head);
    z.extend([0; 10]); // comment, disk, attributes
    z.extend(le32(0)); // where the local header is
    z.push(b'a');
    let end = z.len();
    z.extend(b"PK\x05\x06\x00\x00\x00\x00\x01\x00\x01\x00");
    z.extend(le32(end - directory));
    z.extend(le32(directory));
    z.extend([0, 0]);
    z
}

#[test]
fn two_hundred_megabytes_are_counted_in_under_sixteen() {
    const TEXT: usize = 200 * 1024 * 1024;
    let zip = {
        let mut text = String::from("agg_trade_id,price,quantity,first_trade_id,last_trade_id,transact_time,is_buyer_maker\n");
        let mut i = 0_u64;
        while text.len() < TEXT {
            text += &format!(
                "{i},1.2{:03},1,{i},{i},1798675200000,true\n",
                345 + 5 * (i % 10)
            );
            i += 1;
        }
        zip_of(text.as_bytes())
    };
    COUNTING.with(|c| c.set(true));
    let step = step_of_zip(&zip).unwrap();
    COUNTING.with(|c| c.set(false));
    assert_eq!(step, Some(50_000));
    let asked = BYTES.with(Cell::get);
    assert!(asked > 0 && asked < 16 * 1024 * 1024, "{asked}");
}

#[test]
fn a_real_days_step_is_what_the_whole_file_gave() {
    let zip = include_bytes!("archive/CTKUSDT-aggTrades-2026-12-31.zip");
    let text = first_file(zip).unwrap();
    let before = step_of_csv(std::str::from_utf8(&text).unwrap());
    assert!(before.is_some());
    assert_eq!(step_of_zip(zip).unwrap(), before);
}

#[test]
fn a_cut_or_wrong_file_counts_nothing() {
    let good = zip_of(b"1,1.2345,1\n2,1.2350,1");
    assert!(step_of_zip(&good).unwrap().is_some());
    for cut in 0..good.len() - 2 {
        assert!(step_of_zip(&good[..cut]).is_err(), "cut at {cut}");
    }
    // the directory's sum, then its length of the text
    let directory = good.windows(4).position(|w| w == b"PK\x01\x02").unwrap();
    for at in [directory + 16, directory + 24] {
        let mut bad = good.clone();
        bad[at] ^= 1;
        assert!(step_of_zip(&bad).is_err(), "byte {at}");
    }
}
