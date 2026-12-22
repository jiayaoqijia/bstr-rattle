// Copyright 2026 The bstr-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

use bstr::ByteSlice;

pub(crate) fn is_utf8(t: &[u8]) -> bool {
    t.is_utf8()
}

pub(crate) fn lossy(t: &[u8]) -> usize {
    t.to_str_lossy().len()
}

pub(crate) fn count(t: &[u8], needle: &[u8]) -> usize {
    t.find_iter(needle).count()
}

pub(crate) fn lines(t: &[u8]) -> usize {
    t.lines().count()
}

pub(crate) fn trim_lines(t: &[u8]) -> usize {
    let mut total = 0;
    for line in t.lines() {
        total += line.trim().len();
    }
    total
}

pub(crate) fn replace(t: &[u8], needle: &[u8], by: &[u8]) -> usize {
    t.replace(needle, by).len()
}

fn main() {
    times::all();
}
