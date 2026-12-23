// Copyright 2026 The bstr-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `bstr` 1.14.0. Each line is one case:
//!
//! `xTEXT xNEEDLE xBY COUNT CHAR :` and then the answers, each after a space, in this order:
//!
//! - `decode_utf8` and `decode_last_utf8` of the text, each as the character's number (or `-`) and the length;
//! - `is_utf8`, as 0 or 1, and `to_str`: `-` when it is UTF-8, else `valid_up_to` and `error_len` (0 for none);
//! - `to_str_lossy`, and the number of `chars` (whose UTF-8 must be the lossy text);
//! - `find`, `rfind`, `find_byte` and `rfind_byte` of the needle's first byte (or `a`), `find_char` of CHAR, each a
//!   place or `-`; `contains_str`, `starts_with_str` and `ends_with_str`, each 0 or 1;
//! - `find_iter`, as a count and the places; `split_str`, `lines` and `lines_with_terminator`, each as a count and the
//!   pieces; `split_once_str` and `rsplit_once_str`, each as `-` or the two pieces;
//! - `replace` with BY, `replacen` with BY and COUNT, `trim`, `trim_start`, `trim_end`, `to_ascii_lowercase` and
//!   `to_ascii_uppercase`, and `is_ascii` as 0 or 1.
//!
//! Texts are written as `x` and hex.

use bstr::{BStr, ByteSlice};

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }
}

fn hex(out: &mut String, bytes: &[u8]) {
    out.push_str(" x");
    for b in bytes {
        out.push_str(&format!("{:02x}", b));
    }
}

fn number(out: &mut String, n: usize) {
    out.push_str(&format!(" {}", n));
}

fn place(out: &mut String, p: Option<usize>) {
    match p {
        Some(p) => number(out, p),
        None => out.push_str(" -"),
    }
}

fn decoded(out: &mut String, (c, n): (Option<char>, usize)) {
    match c {
        Some(c) => number(out, c as usize),
        None => out.push_str(" -"),
    }
    number(out, n);
}

fn pieces(out: &mut String, all: &[&[u8]]) {
    number(out, all.len());
    for p in all {
        hex(out, p);
    }
}

fn pair(out: &mut String, p: Option<(&[u8], &[u8])>) {
    match p {
        Some((a, b)) => {
            hex(out, a);
            hex(out, b);
        }
        None => out.push_str(" -"),
    }
}

const PIECES: &[&[u8]] = &[
    b"a", b"b", b"ab", b"ba", b"a", b"b", b"\n", b"\r\n", b"\r", b" ", b" ", b"\t", b"\x0b", b"\x0c", b"\x1c", b"A",
    b"Z", b"z", b"@", b"[", "é".as_bytes(), "É".as_bytes(), "中".as_bytes(), "😀".as_bytes(), "\u{85}".as_bytes(),
    "\u{a0}".as_bytes(), "\u{1680}".as_bytes(), "\u{2028}".as_bytes(), "\u{3000}".as_bytes(), "\u{200b}".as_bytes(),
    "\u{feff}".as_bytes(), b"\x80", b"\xbf", b"\xff", b"\xc3", b"\xe4\xb8", b"\xf0\x9f\x98", b"\xed\xa0\x80",
    b"\xc0\x80", b"\xf4\x90\x80\x80", b"\xe0\x80", b"\xf5", b"\xc2", b"\x00",
    b"\"", b"\\", b"'", b"\x7f", b"\x1b", "\u{301}".as_bytes(), "\u{fffd}".as_bytes(), "\u{ad}".as_bytes(),
    "\u{e000}".as_bytes(), "\u{10ffff}".as_bytes(),
];

const NEEDLES: &[&[u8]] = &[b"a", b"b", b"ab", b"\n", b" ", "é".as_bytes(), b"\xc3", b"\x80", b"aa", b"\r\n"];

const CHARS: &[char] = &['a', 'b', '\n', ' ', 'é', '中', '😀', '\u{fffd}', '\u{85}', 'z'];

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    let cases: u64 = std::env::args().nth(2).map(|c| c.parse().unwrap()).unwrap_or(20000);
    let mut r = Random { state: 0x6273_7472 };
    let mut out = String::new();
    for case in 0..cases {
        let mut text = Vec::new();
        let size = if case % 50 == 0 { r.below(40) } else { r.below(10) };
        for _ in 0..size {
            text.extend_from_slice(PIECES[r.below(PIECES.len() as u64) as usize]);
        }
        let mut needle = Vec::new();
        for _ in 0..r.below(3) {
            needle.extend_from_slice(NEEDLES[r.below(NEEDLES.len() as u64) as usize]);
        }
        let mut by = Vec::new();
        for _ in 0..r.below(3) {
            by.extend_from_slice(NEEDLES[r.below(NEEDLES.len() as u64) as usize]);
        }
        let count = r.below(4) as usize;
        let ch = CHARS[r.below(CHARS.len() as u64) as usize];
        let t: &[u8] = &text;
        let mut line = String::new();
        hex(&mut line, t);
        hex(&mut line, &needle);
        hex(&mut line, &by);
        number(&mut line, count);
        number(&mut line, ch as usize);
        line.push_str(" :");
        decoded(&mut line, bstr::decode_utf8(t));
        decoded(&mut line, bstr::decode_last_utf8(t));
        number(&mut line, t.is_utf8() as usize);
        match t.to_str() {
            Ok(_) => line.push_str(" -"),
            Err(e) => {
                number(&mut line, e.valid_up_to());
                number(&mut line, e.error_len().unwrap_or(0));
            }
        }
        hex(&mut line, t.to_str_lossy().as_bytes());
        number(&mut line, t.chars().count());
        let byte = needle.first().copied().unwrap_or(b'a');
        place(&mut line, t.find(&needle));
        place(&mut line, t.rfind(&needle));
        place(&mut line, t.find_byte(byte));
        place(&mut line, t.rfind_byte(byte));
        place(&mut line, t.find_char(ch));
        number(&mut line, t.contains_str(&needle) as usize);
        number(&mut line, t.starts_with_str(&needle) as usize);
        number(&mut line, t.ends_with_str(&needle) as usize);
        let found: Vec<usize> = t.find_iter(&needle).collect();
        number(&mut line, found.len());
        for p in found {
            number(&mut line, p);
        }
        pieces(&mut line, &t.split_str(&needle).collect::<Vec<_>>());
        pieces(&mut line, &t.lines().collect::<Vec<_>>());
        pieces(&mut line, &t.lines_with_terminator().collect::<Vec<_>>());
        pair(&mut line, t.split_once_str(&needle));
        pair(&mut line, t.rsplit_once_str(&needle));
        hex(&mut line, &t.replace(&needle, &by));
        hex(&mut line, &t.replacen(&needle, &by, count));
        hex(&mut line, t.trim());
        hex(&mut line, t.trim_start());
        hex(&mut line, t.trim_end());
        hex(&mut line, &ByteSlice::to_ascii_lowercase(t));
        hex(&mut line, &ByteSlice::to_ascii_uppercase(t));
        number(&mut line, ByteSlice::is_ascii(t) as usize);
        hex(&mut line, format!("{}", BStr::new(t)).as_bytes());
        hex(&mut line, format!("{:?}", BStr::new(t)).as_bytes());
        out.push_str(&line[1..]);
        out.push('\n');
    }
    if let Some(dir) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(dir).expect("make the folder of the cases");
    }
    std::fs::write(&path, out).expect("write the cases");
}
