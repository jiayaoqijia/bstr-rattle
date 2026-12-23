---
name: bstr-rattle
description: "Use bstr-rattle, proved byte strings for Rattle. Use when Rattle code (.rt files) reads bytes that may not be valid UTF-8, such as file names, logs or network input: decoding a character from either end, lossy conversion, searching, splitting, lines, replacing or trimming; when porting Rust code that uses the `bstr` crate; or when a proof has to say what such a function gives."
license: GPL-3.0-only
---

# bstr-rattle

The functions of the Rust crate `bstr` 1.14.0 on `[u8]`, as functions that take the bytes first and as methods. Bytes needn't be
UTF-8: a fault is reported or becomes U+FFFD, and the rest is kept. Every contract is proved.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `bstr-rattle`. If there is none, clone `https://github.com/jiayaoqijia/bstr-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "bstr_rattle")
   local_path_override(module_name = "bstr_rattle", path = "../bstr-rattle")
   ```

3. Add `"@bstr_rattle//bstr"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
let name: &[u8] = b"caf\xc3\xa9 \xff log";
bstr::to_str_lossy(name);                     // "café � log"
bstr::decode_utf8(&name[3..]);                // (Some('é'), 2)
bstr::decode_utf8(&name[6..]);                // (None, 1): one bad byte
bstr::find(name, b"log");                     // Some(8)
bstr::split_str(b"a,b,,c", b",");             // a Vec of 4 slices
bstr::lines(b"one\r\ntwo\n");                 // [b"one", b"two"]
bstr::trim(b" \t x \n");                      // b"x"
```

- **Functions and methods**: `bstr::find(text, needle)`, or with `use bstr::ByteSlice`, `text.find(needle)` on a
  `&[u8]` or a `Vec<u8>`. The method has the function's contract, over the trait's ghost member `bytes_of`.
- **`BStr` and `BString`**: `Display` is proved to write the text of `to_str_lossy`; `Debug` is tested against the crate.
- **Many results come as a `Vec`**: `chars`, `find_iter`, `split_str`, `lines` and `lines_with_terminator`. There are
  no iterators.
- `decode_utf8` gives `(None, 0)` for empty bytes, and otherwise a length of at least 1, so a loop that adds it goes on.
- `to_str` returns Rattle's `Utf8Error`, with `valid_up_to()` and `error_len()`.
- `trim` removes White_Space characters at both ends, and stops at a fault.
- There is no `ByteVec`, no Unicode case mapping, no graphemes or words, and no `fields`.

## Prove with it

`Rattle.bstr.specs` has the definitions. Import them in a `ghost { from Rattle.bstr.specs use … };` line, one module
per line.

| Word | Meaning |
|:--|:--|
| `Decodes bytes found len` | `decode_utf8` gives `(found, len)`: the first character and its length, or none and the length of the fault |
| `DecodesLast bytes found len` | The same from the end; for a fault, no character ends the bytes and `len` is 1 to 3 |
| `Lossy bytes characters` | The characters of the bytes, with U+FFFD (`0xfffd`) for each fault |
| `finds fuel needle text 0` | The places of the needle, left to right, without overlap |
| `cut sep text 0 places`, `lines_with fuel text`, `map_lines` | The pieces between places, the lines with their `\n`, and lines without `\n` or `\r\n` |
| `replacen needle by text 0 count places` | The text with `by` at the first `count` places |
| `texts pieces` | The bytes of each slice in a `Vec<&[u8]>` |
| `utf8.encode_all characters` | The UTF-8 of a list of characters (Rattle's `Text.Utf8`) |

| After | The fact is |
|:--|:--|
| `decode_utf8(b)` | `Decodes b.now result.0 result.1`, and `fits`: `result.1 ≤ length b.now`, at least 1 if `b` isn't empty |
| `to_str_lossy(b)` | `(cs : List ℕ) × Lossy b.now cs × (result ≡ encode_all cs)` |
| `chars(b)` | `Lossy b.now result` |
| `find(h, n)`, `rfind(h, n)` | `result ≡ find n.now h.now`, `rfind` likewise, from `Rattle.memchr.specs` |
| `find_iter(h, n)` | `result ≡ finds (length h.now + 1) n.now h.now 0` |
| `split_str(h, s)` | `texts result ≡ cut s.now h.now 0 (finds (length h.now + 1) s.now h.now 0)` |
| `lines(b)` | `texts result ≡ map_lines (lines_with (length b.now) b.now)` |
| `trim(b)` | `pattern.Trims char.is_whitespace b.now result.now` |

That these definitions are the crate's is tested against the crate, not proved.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes several minutes on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
