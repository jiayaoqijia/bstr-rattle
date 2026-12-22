# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `bstr`

By Andrew Gallant and the crate's other authors, under the [MIT](licenses/bstr/LICENSE-MIT) license or the [Apache
License 2.0](licenses/bstr/LICENSE-APACHE), as [COPYING](licenses/bstr/COPYING) says. This port takes it under the MIT
license.

| Files | Follow |
|:--|:--|
| `bstr/src` | The interface of `ByteSlice` in version 1.14.0, as functions: the names, what each gives, and the rule for a fault in UTF-8 (the longest start of a character), from `src/ext_slice.rs` and `src/utf8.rs` |
| `bstr/specs` | The same behaviour, written as definitions |

The file headers say GPL-3.0-only, which covers what is new in them. The parts that follow the crate stay under its
MIT license as well, and are marked as changed by this list. The code is new: the crate decodes with a table-driven
automaton and trims with one, and this port uses Rattle's `first_char` and `char::is_whitespace`.

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## `memchr`, from memchr-rattle

The folder `memchr` is a copy, with its proofs, of the folder of the same name in
[memchr-rattle](https://github.com/jiayaoqijia/memchr-rattle/tree/70a47f8bef258f4eae153a3c6f4dd6046ebe2cfa/memchr),
which is under the GPL-3.0 as well. One change: `memmem::is_at` is public here, for `starts_with_str` and
`ends_with_str`.

memchr-rattle follows the Rust crate `memchr` 2.8.4. Copyright (c) 2015 Andrew Gallant, under the [MIT
license](licenses/memchr/LICENSE-MIT) or the [Unlicense](licenses/memchr/UNLICENSE), as you choose.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them. The definition of UTF-8 and of
White_Space that the contracts use is Rattle's.
