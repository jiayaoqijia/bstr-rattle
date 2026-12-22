// Copyright 2026 The bstr-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. It also compiles against the Rust crate `bstr`, with which it compares: see README.md.

use std::hint::black_box;
use std::time::Instant;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.state >> 24
    }
}

const WORDS: &[&[u8]] = &[
    b"the", b"log", b"line", b"error", b"needle", b"value", b"caf\xc3\xa9", b"\xe4\xb8\xad\xe6\x96\x87", b"  ", b"\t",
    b"\n", b"\r\n", b"x", b"12345", b"\xff",
];

// About 1 MB of text like a log file, with a few bad bytes
fn text(size: usize) -> Vec<u8> {
    let mut r = Random { state: 20261223 };
    let mut out = Vec::new();
    while out.len() < size {
        out.extend_from_slice(WORDS[(r.next() % WORDS.len() as u64) as usize]);
        out.push(b' ');
    }
    out
}

const RUNS: usize = 15;

fn timed<F: FnMut() -> usize>(name: &str, mut f: F) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        black_box(f());
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    println!("{:<40} {:>12} ns", name, best);
}

pub fn all() {
    let t = text(1 << 20);
    let mut valid = t.clone();
    for b in valid.iter_mut() {
        if *b == 0xff {
            *b = b'?';
        }
    }
    timed("is_utf8, 1 MB", || crate::is_utf8(black_box(&valid)) as usize);
    timed("to_str_lossy, 1 MB", || crate::lossy(black_box(&t)));
    timed("find_iter \"needle\", 1 MB", || crate::count(black_box(&t), b"needle"));
    timed("lines, 1 MB", || crate::lines(black_box(&t)));
    timed("trim each line, 1 MB", || crate::trim_lines(black_box(&t)));
    timed("replace \"log\" with \"LOG\", 1 MB", || crate::replace(black_box(&t), b"log", b"LOG"));
}
