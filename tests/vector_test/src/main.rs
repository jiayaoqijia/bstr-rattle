// Copyright 2026 The bstr-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use bstr::{BStr, BString, ByteSlice};

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

fn nibble(b: u8) -> u8 {
    if b >= b'a' { b - b'a' + 10 } else { b - b'0' }
}

impl<'a> Reader<'a> {
    fn end(&mut self) -> usize {
        let mut i = self.at;
        while i < self.data.len() && self.data[i] != b' ' && self.data[i] != b'\n' {
            i += 1;
        }
        i
    }

    // The next item as a number, or `None` for `-`.
    fn place(&mut self) -> Option<usize> {
        let end = self.end();
        let mut value: usize = 0;
        let mut none = false;
        for i in self.at..end {
            if self.data[i] == b'-' {
                none = true;
            } else {
                value = value.wrapping_mul(10).wrapping_add((self.data[i] - b'0') as usize);
            }
        }
        self.at = end + 1;
        if none { None } else { Some(value) }
    }

    fn number(&mut self) -> usize {
        match self.place() {
            Some(n) => n,
            None => usize::MAX,
        }
    }

    fn bytes(&mut self) -> Vec<u8> {
        let end = self.end();
        let mut out = Vec::new();
        let mut i = self.at + 1;
        while i + 1 < end + 1 && i < end {
            out.push(nibble(self.data[i]) * 16 + nibble(self.data[i + 1]));
            i += 2;
        }
        self.at = end + 1;
        out
    }

    // `-`, or two texts.
    fn pair(&mut self) -> Option<(Vec<u8>, Vec<u8>)> {
        if self.data[self.at] == b'-' {
            self.at += 2;
            return None;
        }
        let a = self.bytes();
        let b = self.bytes();
        Some((a, b))
    }

    fn pieces(&mut self) -> Vec<Vec<u8>> {
        let n = self.number();
        let mut out = Vec::new();
        for _ in 0..n {
            out.push(self.bytes());
        }
        out
    }
}

fn decoded(found: (Option<char>, usize)) -> (Option<usize>, usize) {
    match found.0 {
        Some(c) => (Some(c as usize), found.1),
        None => (None, found.1),
    }
}

fn same_pieces(got: &Vec<&[u8]>, want: &Vec<Vec<u8>>) -> bool {
    if got.len() != want.len() {
        return false;
    }
    for i in 0..got.len() {
        if got[i] != want[i].as_slice() {
            return false;
        }
    }
    true
}

fn same_pair(got: Option<(&[u8], &[u8])>, want: Option<(Vec<u8>, Vec<u8>)>) -> bool {
    match (got, want) {
        (None, None) => true,
        (Some((a, b)), Some((c, d))) => a == c.as_slice() && b == d.as_slice(),
        _ => false,
    }
}

// Checks one line from `from`, and gives which answer was first wrong, or 0.
fn check(data: &[u8], from: usize) -> usize {
    let mut r = Reader { data, at: from };
    let text = r.bytes();
    let needle = r.bytes();
    let by = r.bytes();
    let count = r.number();
    let ch = match char::from_u32(r.number() as u32) {
        Some(c) => c,
        None => return 99,
    };
    r.at += 2;
    let t: &[u8] = &text;
    let want = (r.place(), r.number());
    if decoded(bstr::decode_utf8(t)) != want {
        return 1;
    }
    let want = (r.place(), r.number());
    if decoded(bstr::decode_last_utf8(t)) != want {
        return 2;
    }
    if bstr::is_utf8(t) != (r.number() == 1) {
        return 3;
    }
    match r.place() {
        None => {
            if bstr::to_str(t).is_err() {
                return 4;
            }
        }
        Some(up_to) => {
            let len = r.number();
            match bstr::to_str(t) {
                Ok(_) => return 4,
                Err(e) => {
                    let got = match e.error_len() {
                        Some(n) => n,
                        None => 0,
                    };
                    if e.valid_up_to() != up_to || got != len {
                        return 4;
                    }
                }
            }
        }
    }
    let lossy = r.bytes();
    if t.to_str_lossy().as_bytes() != lossy.as_slice() {
        return 5;
    }
    let chars = bstr::chars(t);
    let mut again = String::new();
    for c in chars.iter() {
        again.push(*c);
    }
    if chars.len() != r.number() || again.as_bytes() != lossy.as_slice() {
        return 6;
    }
    let byte = if needle.len() > 0 { needle[0] } else { b'a' };
    if t.find(&needle) != r.place() {
        return 7;
    }
    if text.rfind(&needle) != r.place() {
        return 8;
    }
    if bstr::find_byte(t, byte) != r.place() {
        return 9;
    }
    if bstr::rfind_byte(t, byte) != r.place() {
        return 10;
    }
    if bstr::find_char(t, ch) != r.place() {
        return 11;
    }
    if t.contains_str(&needle) != (r.number() == 1) {
        return 12;
    }
    if bstr::starts_with_str(t, &needle) != (r.number() == 1) {
        return 13;
    }
    if bstr::ends_with_str(t, &needle) != (r.number() == 1) {
        return 14;
    }
    let found = bstr::find_iter(t, &needle);
    let n = r.number();
    if found.len() != n {
        return 15;
    }
    for i in 0..n {
        if found[i] != r.number() {
            return 15;
        }
    }
    if !same_pieces(&t.split_str(&needle), &r.pieces()) {
        return 16;
    }
    if !same_pieces(&text.lines(), &r.pieces()) {
        return 17;
    }
    if !same_pieces(&bstr::lines_with_terminator(t), &r.pieces()) {
        return 18;
    }
    if !same_pair(bstr::split_once_str(t, &needle), r.pair()) {
        return 19;
    }
    if !same_pair(bstr::rsplit_once_str(t, &needle), r.pair()) {
        return 20;
    }
    if t.replace(&needle, &by) != r.bytes() {
        return 21;
    }
    if bstr::replacen(t, &needle, &by, count) != r.bytes() {
        return 22;
    }
    if t.trim() != r.bytes().as_slice() {
        return 23;
    }
    if bstr::trim_start(t) != r.bytes().as_slice() {
        return 24;
    }
    if text.trim_end() != r.bytes().as_slice() {
        return 25;
    }
    let lower = r.bytes();
    if bstr::to_ascii_lowercase(t) != lower {
        return 26;
    }
    let upper = r.bytes();
    if bstr::to_ascii_uppercase(t) != upper {
        return 27;
    }
    let mut in_place = text.clone();
    bstr::make_ascii_lowercase(&mut in_place);
    if in_place != lower {
        return 28;
    }
    let mut in_place = text.clone();
    bstr::make_ascii_uppercase(&mut in_place);
    if in_place != upper {
        return 29;
    }
    if bstr::is_ascii(t) != (r.number() == 1) {
        return 30;
    }
    let shown = format!("{}", BStr::new(t));
    if shown.as_bytes() != r.bytes().as_slice() {
        return 31;
    }
    let quoted = format!("{:?}", BStr::new(t));
    if quoted.as_bytes() != r.bytes().as_slice() {
        return 32;
    }
    let owned = format!("{}", BString::new(text.clone()));
    if owned.as_bytes() != shown.as_bytes() {
        return 33;
    }
    let owned_quoted = format!("{:?}", BString::new(text.clone()));
    if owned_quoted.as_bytes() != quoted.as_bytes() {
        return 34;
    }
    0
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut passed = 0;
    let mut failed = 0;
    let mut from = 0;
    let mut line = 0;
    while from < data.len() {
        line += 1;
        let wrong = check(&data, from);
        let mut end = from;
        while data[end] != b'\n' {
            end += 1;
        }
        if wrong == 0 {
            passed += 1;
        } else {
            failed += 1;
            if failed < 20 {
                println!("wrong: line {}, answer {}", line, wrong);
            }
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
