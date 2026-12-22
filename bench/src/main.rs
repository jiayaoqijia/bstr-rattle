// Copyright 2026 The bstr-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

pub(crate) fn is_utf8(t: &[u8]) -> bool {
    bstr::is_utf8(t)
}

pub(crate) fn lossy(t: &[u8]) -> usize {
    bstr::to_str_lossy(t).len()
}

pub(crate) fn count(t: &[u8], needle: &[u8]) -> usize {
    bstr::find_iter(t, needle).len()
}

pub(crate) fn lines(t: &[u8]) -> usize {
    bstr::lines(t).len()
}

pub(crate) fn trim_lines(t: &[u8]) -> usize {
    let mut total = 0;
    for line in bstr::lines(t) {
        total += bstr::trim(line).len();
    }
    total
}

pub(crate) fn replace(t: &[u8], needle: &[u8], by: &[u8]) -> usize {
    bstr::replace(t, needle, by).len()
}

fn main() {
    times::all();
}
