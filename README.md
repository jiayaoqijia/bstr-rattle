<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">bstr-rattle</h1>

<p align="center">
  <strong>Byte strings that are mostly UTF-8, with a proof of what each function gives</strong>
  <br />
  The Rust crate <a href="https://github.com/BurntSushi/bstr"><code>bstr</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20bstr%201.14.0-20%2C000%20cases-blue" alt="tested against bstr 1.14.0: 20,000 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/BurntSushi/bstr"><img src="https://img.shields.io/badge/port%20of-bstr-dea584?logo=rust&amp;logoColor=white" alt="port of: bstr" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Tested, but not proved:** that the definitions in [`bstr/specs`](bstr/specs) describe what the crate does, for
> example how many bytes `decode_utf8` reports for a fault. Each function is proved to meet its definition.
> **Only tested:** `Debug` of `BStr` and `BString`, which spells the bytes as the crate does.
> **Missing:** `ByteVec`, Unicode case mapping, graphemes, words and sentences, `fields`, `escape_bytes` and the `io`
> module. The [whole list](#what-is-missing) is below.
> **Limits:** `ByteSlice` is implemented for `&[u8]` and `Vec<u8>`, since Rattle takes no impl for the unsized `[u8]`,
> and `BStr` holds a slice instead of being one. `Display` ignores width and fill. The contracts of `Display` say what
> a plain `{}` writes.

File names, logs and network input are often UTF-8 with a few bytes that are not. `bstr` reads such bytes as text
without failing: a bad sequence becomes U+FFFD, or is skipped, and the rest is kept. Here each of those functions has a
contract that says exactly what it gives, from the rules of UTF-8 and the Unicode property White_Space, and every
contract is proved for every input.

```rust
use bstr::{BStr, BString, ByteSlice};

let name: &[u8] = b"caf\xc3\xa9 \xff\xfe log.txt";
println!("{}", shown(name));                                                  // café �� log.txt
println!("{:?}", bstr::decode_utf8(&name[3..]));                              // (Some('é'), 2)
println!("{:?}", bstr::decode_utf8(&name[6..]));                              // (None, 1)
println!("{:?}", bstr::decode_last_utf8(b"ab\xe2\x82"));                      // (None, 2)
println!("{:?}", bstr::find(name, b"log"));                                   // Some(9)
println!("{}", bstr::split_str(b"a,b,,c", b",").len());                       // 4
println!("{}", bstr::lines(b"one\r\ntwo\nthree").len());                      // 3
println!("{}", shown(bstr::trim(b" \t\xe3\x80\x80 padded \n")));              // padded
println!("{}", shown(&bstr::replace(b"a-b-c", b"-", b"+")));                  // a+b+c
match bstr::to_str(b"ok \xc3") {
    Ok(_) => println!("UTF-8"),
    Err(e) => println!("valid up to {}", e.valid_up_to()),                    // valid up to 3
}

// The same functions as methods, and byte strings that show as text
let log: &[u8] = b"  warn: disk \xff full  ";
println!("{:?}", log.find(b"disk"));                                          // Some(8)
println!("{}", BStr::new(log.trim()));                                        // warn: disk � full
println!("{:?}", BStr::new(log.trim()));                                      // "warn: disk \xff full"
let owned = BString::new(b"say \"hi\"".to_vec());
println!("{} {:?}", owned, owned);                                            // say "hi" "say \"hi\""
```

`shown` is `to_str_lossy` with a contract of its own, in [`example`](example/src/main.rt).

| Claim | Basis |
|:--|:--|
| `decode_utf8` and `decode_last_utf8` give the character at the start or end, or the length of the fault, by the rules of UTF-8 | **Proved**, for all bytes |
| `to_str_lossy` and `chars` give each character in order, with U+FFFD for each fault; `is_utf8` and `to_str` say whether the bytes are UTF-8, and where they stop being so | **Proved**, for all bytes |
| `find`, `rfind`, `find_iter`, `find_byte`, `find_char` and the tests of prefix, suffix and content give the places that the definition of a match gives | **Proved**, for all bytes and needles |
| `split_str`, `split_once_str`, `lines`, `replace` and `replacen` give the pieces and the text that their definitions give | **Proved**, for all bytes |
| `trim`, `trim_start` and `trim_end` remove the White_Space characters at the ends, and stop at a fault | **Proved**, for all bytes |
| The methods of `ByteSlice` on `&[u8]` and `Vec<u8>` have the contracts of the functions | **Proved**, for all bytes |
| `Display` of `BStr` and `BString` writes the text of `to_str_lossy` | **Proved**, for all bytes |
| `Debug` of `BStr` and `BString` writes the bytes quoted and escaped as the crate does | **Tested** |
| Nothing panics or overflows, and every call ends | **Proved**, for every input |
| It gives the answers of the Rust crate in 20,000 cases, 32 answers each | **Tested** |
| `is_utf8` and trimming were faster than the crate here, and the rest took 1.3 to 3 times as long | **Measured**, on one machine |

Rattle's standard library has `str::from_utf8`, but not these functions for bytes that are only mostly UTF-8.

## Features

- **Decoding that never fails**: the first or last character of any bytes, or the length of the fault, as the crate
  gives it, which is the longest start of a character that the bytes have.
- **Conversion**: `is_utf8`, `to_str` with the place and length of the fault, `to_str_lossy` and `chars`, with one
  U+FFFD for each fault, as Rust's standard library does.
- **Search** with the `memchr` that this repository also holds: `find`, `rfind`, `find_iter`, `find_byte`,
  `rfind_byte`, `find_char`, `contains_str`, `starts_with_str`, `ends_with_str`.
- **Cutting**: `split_str`, `split_once_str`, `rsplit_once_str`, `lines`, `lines_with_terminator`, `replace`,
  `replacen`.
- **Trimming** by the Unicode property White_Space, and ASCII case.
- **Methods**: the trait `ByteSlice`, with each function above as a method, for `&[u8]` and `Vec<u8>`.
- **Byte strings that show as text**: `BString` and `BStr`, with `Display` and `Debug` as in the crate.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, [rustup](https://rustup.rs) and
[Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`. Rattle has no package manager and no binary
release, so its compiler is built from source first. That takes four to six hours, needs 32 GiB of memory, and has to
be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository beside it: check every proof, and run the example
git clone https://github.com/jiayaoqijia/bstr-rattle.git
cd bstr-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/bstr.txt 20000)
bazel run //tests/vector_test -- $PWD/tests/vectors/bstr.txt
```

The first build took about twenty minutes on a shared machine with 32 cores, most of it for the proofs of Rattle's
standard library.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "bstr_rattle")
local_path_override(module_name = "bstr_rattle", path = "../bstr-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@bstr_rattle//bstr",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on
definitions in [`bstr/specs`](bstr/specs), and those rest on Rattle's definition of UTF-8, which follows section 3.9 of
the Unicode standard. This is the core:

```
-- What `decode_utf8` gives: the first character and its length, or no character and the length of the fault
Decodes bytes (some c) len = IsFirst bytes c (drop len bytes) × (len ≡ length (encode c))
Decodes bytes none len = ((bytes ≡ []) × (len ≡ 0)) ⊎ ((bytes ≢ []) × IsBad bytes len)

-- The fault: the first byte if it can begin no character, else the longest start of the bytes that could
IsBad bytes len = HasNo IsFirst bytes × len ≤ length bytes
    × (((len ≡ 1) × ¬ (BeginsCharacter (take 1 bytes)))
        ⊎ ((1 ≤ len) × BeginsCharacter (take len bytes)
            × (len < length bytes → ¬ (BeginsCharacter (take (len + 1) bytes)))))

-- The characters of the bytes, with U+FFFD for each fault: decode a character or a fault, and go on after it
data Lossy : List ℕ → List ℕ → Type 0 where
  ended : Lossy [] []
  step : bytes ≢ [] → Decodes bytes found len → Lossy (drop len bytes) later
      → Lossy bytes (lossy_char found ∷ later)
```

```mermaid
flowchart LR
    src["<b>bstr/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>bstr/specs</b><br/>what each function gives"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>bstr/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Its contract |
|:--|:--|
| `decode_utf8(bytes)` | `Decodes bytes result.0 result.1`, above |
| `decode_last_utf8(bytes)` | The last character and its length; or no character at the end, and from one to three bytes to drop |
| `is_utf8`, `to_str` | Whether the bytes are UTF-8; and the text, or `valid_up_to` and `error_len` as Rattle's `from_utf8` defines them |
| `chars`, `to_str_lossy` | `Lossy bytes result`, and the text is the UTF-8 of those characters |
| `find`, `rfind`, `find_byte`, `rfind_byte`, `find_char` | The first or last place, by `memchr`'s definitions of a match |
| `contains_str`, `starts_with_str`, `ends_with_str` | Whether there is a match, at the start, or at the end |
| `find_iter` | `finds`: the places from left to right without overlap, and every place for an empty needle |
| `split_str`, `split_once_str`, `rsplit_once_str` | The pieces between those places, or around the first or last one |
| `lines`, `lines_with_terminator` | The lines, each up to and with its `\n`, and then without `\n` or `\r\n` |
| `replace`, `replacen` | The text with the replacement at those places, at most `count` of them |
| `trim`, `trim_start`, `trim_end` | Rattle's `TrimsStart` and `TrimsEnd` with `char::is_whitespace`: White_Space characters are removed, and the next character or a fault stops it |
| `to_ascii_lowercase`, `to_ascii_uppercase`, `make_ascii_*`, `is_ascii` | The bytes with `A` to `Z` or `a` to `z` changed, and whether all are below 128 |
| `ByteSlice`'s methods | The contract of the function of the same name, over the trait's ghost member `bytes_of`, which is the slice for `&[u8]` and the vector for `Vec<u8>` |
| `Display` for `BStr` and `BString` | `shows`: what `{}` writes is the UTF-8 of the characters of `Lossy`, the text of `to_str_lossy` |

Everything in the library ends, and nothing panics or overflows, for every input.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the contracts in [`bstr/src`](bstr/src), and the definitions above.
- **That they are the crate's.** The definitions follow the crate's documentation, and the tests compare the answers,
  but nothing proves that they agree. For a fault at the end, the contract allows one to three bytes; how many is
  tested.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones, in `bstr`:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 678 | 248 | 690 |

The `memchr` package beside it, which `find` and its kin call, was copied with its proofs from
[memchr-rattle](https://github.com/jiayaoqijia/memchr-rattle), and is not counted.

The hard part was the end of the bytes. `decode_last_utf8` steps back over at most three continuation bytes and decodes
from there, and its proof has to show that when that fails, no character ends the bytes at all: a character that did
would start at a byte that is not a continuation byte, and that is where the search stopped. The loops that cut a text
follow their definition one step per round, so most of their proofs are one equation each.

## Design

```mermaid
flowchart LR
    bytes["bytes"] --> dec["<b>decode</b><br/>first or last character,<br/>or the fault"]
    dec --> lossy["<b>to_str_lossy</b>, <b>chars</b>"]
    dec --> trim["<b>trim</b>"]
    bytes --> search["<b>memchr</b><br/>find, rfind, memchr"]
    search --> cut["<b>find_iter</b> then<br/><b>split</b>, <b>lines</b>, <b>replace</b>"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class dec,search step
    class lossy,trim,cut done
```

**Decoding** uses Rattle's `first_char`, which decodes one character or names the length of the fault. The crate uses a
table-driven automaton; the answers are the same, and that is what the tests check. `decode_last_utf8` first finds where
the last character would start, then decodes forward from there.

**Search** uses the `memchr` package, as the crate uses the `memchr` crate. `find_iter` asks for the next match after
each one, and `split_str` and `replacen` cut and join at those places.

**Methods** come from the trait `ByteSlice`. Its contracts are on the trait, over a ghost member `bytes_of`, so an
impl can't change them, and each impl only calls the function. The crate implements it for `[u8]`; Rattle takes no
impl for a type without a size, so here it is for `&[u8]` and for `Vec<u8>`, which a call such as `text.find(b"x")`
reaches either way.

**`BString` and `BStr`** hold bytes. `Display` writes the text of `to_str_lossy`, which is proved, and `Debug` follows
the crate: quotes, `\0`, the ASCII escapes, `\xNN` for each byte of a fault, and `char::escape_debug` for the rest.
That spelling is tested against the crate, not proved.

**Results are vectors.** The crate gives iterators; here `chars`, `find_iter`, `split_str` and `lines` give a `Vec`,
which a proof can name as a whole.

## API

| Part | Available |
|:--|:--|
| UTF-8 | `decode_utf8`, `decode_last_utf8`, `is_utf8`, `to_str`, `to_str_lossy`, `chars` |
| Search | `find`, `rfind`, `find_byte`, `rfind_byte`, `find_char`, `find_iter`, `contains_str`, `starts_with_str`, `ends_with_str` |
| Cutting | `split_str`, `split_once_str`, `rsplit_once_str`, `lines`, `lines_with_terminator`, `replace`, `replacen` |
| Trimming | `trim`, `trim_start`, `trim_end` |
| ASCII | `to_ascii_lowercase`, `to_ascii_uppercase`, `make_ascii_lowercase`, `make_ascii_uppercase`, `is_ascii` |
| Methods | `ByteSlice` for `&[u8]` and `Vec<u8>`: `as_bytes` and each function above but the decoders and `make_ascii_*` |
| Byte strings | `BString::new`, `as_bytes`, `into_vec`, `as_bstr`; `BStr::new`, `as_bytes`; `Display` and `Debug` for both, and `debug_text` |

Each function takes the bytes first, `bstr::find(text, b"x")`, and the method `text.find(b"x")` is the same.

### What is missing

- `ByteVec`, the impl of `ByteSlice` for `[u8]` itself, and `BStr` as an unsized type. `make_ascii_*` are functions
  only, since `&[u8]` can't be changed in place.
- Width and fill in `Display`.
- Unicode case mapping (`to_lowercase`, `to_uppercase`), graphemes, words and sentences, and `fields`.
- `char_indices`, `utf8_chunks`, the reverse iterators such as `rsplit_str` and `rfind_iter`, `splitn_str`,
  `trim_with` and the other forms that take a closure.
- `escape_bytes`, `to_os_str` and `to_path`, and the `io` module.
- Iterators: everything that gives many results gives a `Vec`.

## Use it with an AI model

[`skills/bstr-rattle`](skills/bstr-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/bstr-rattle
/plugin install bstr-rattle@bstr-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/bstr-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read a log file line by line, show each line with U+FFFD for bad bytes, and prove that no line shown is longer than
> four times the line read.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`bstr/src`](bstr/src) | The code, with its contracts |
| [`bstr/specs`](bstr/specs) | The definitions: decoding, faults, matches, pieces and lines |
| [`bstr/proofs`](bstr/proofs) | The proofs |
| [`memchr`](memchr) | Search, copied with its proofs from memchr-rattle |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 20,000 cases, and compares each with what the Rust crate 1.14.0 gave. A case is a text of
up to 40 pieces, a needle, a replacement, a count and a character. The pieces are ASCII, the line ends `\n`, `\r\n` and
`\r`, White_Space characters such as U+0085, U+00A0, U+1680, U+2028 and U+3000, characters that are not White_Space
such as U+200B and U+FEFF, letters of two to four bytes, and bad bytes: a lone continuation byte, `\xff`, a character
cut short after one, two or three bytes, an encoded surrogate, an overlong encoding and a number above U+10FFFF. For
`Debug` there are also quotes, `\`, DEL, ESC, a combining accent, U+00AD, U+FFFD itself, a private-use character and
U+10FFFF.

Each case compares 32 answers: both decodings, `is_utf8`, `to_str` with its fault, `to_str_lossy` and `chars`, the five
searches and the three tests, `find_iter`, `split_str`, `lines`, `lines_with_terminator`, `split_once_str`,
`rsplit_once_str`, `replace`, `replacen`, the three trims, ASCII case both ways and in place, `is_ascii`, and what `Display` and `Debug`
of `BStr` write. Some of the answers go through the methods of `ByteSlice`, on the slice and on the vector. All
20,000 agree.

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Thirty-two planted bugs: the build refused the thirty in proved parts, and the tests found the other two</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time, and the
build refused each of them:

- `decode_utf8` reports every fault as one byte long
- `decode_utf8` gives every character a length of one byte
- the search for the start of the last character stops one byte early
- `decode_last_utf8` drops no bytes for a fault
- `is_utf8` says yes to bytes that are not UTF-8
- a fault becomes `?` instead of U+FFFD
- `chars` skips the first byte
- `find` gives the last place
- `find_char` gives the last place
- `starts_with_str` says no when the prefix is the whole text
- `ends_with_str` looks at the start
- `find_iter` skips a byte after each match
- `split_str` steps two bytes after an empty separator
- `split_once_str` keeps the separator in the second piece
- `lines_with_terminator` drops the `\n`
- `lines` keeps the `\r` of `\r\n`
- `replacen` never counts down
- `trim_start` and `trim_end` step one byte for each character, however long it is (two bugs)
- ASCII lowercase adds 31 instead of 32
- ASCII uppercase leaves `z`
- `is_ascii` says no to byte 127
- the method `find` on a slice looks from the end
- the method `trim` on a vector trims only the start
- the method `replace` on a slice replaces only the first match
- the method `lines` on a vector keeps the line ends
- the method `as_bytes` on a vector gives no bytes
- `Display` of `BStr` leaves out the first byte
- `Display` of `BString` writes the text twice
- `BStr::new` holds no bytes

The build accepts two bugs in `Debug`, which no contract speaks of, and the vector test finds each: hex digits in
upper case (11,179 cases fail), and an invalid byte shown as U+FFFD (11,730 fail).

</details>

## Benchmarks

One call, the best of 45 runs, and the lower the better. `Rust` is `bstr` 1.14.0, compiled by rustc 1.97 with LTO.
Rattle always assumes a processor with AVX2, and the last column lets rustc assume it too. The text is 1 MB like a log
file: words, spaces, line ends, some letters of two and three bytes, and a bad byte now and then (none for `is_utf8`).

| Call | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `is_utf8` | **793 µs** | 985 µs | 977 µs |
| `to_str_lossy` | 5.38 ms | **1.80 ms** | 1.85 ms |
| `find_iter` of `needle` | 598 µs | 477 µs | **416 µs** |
| `lines` | 759 µs | 532 µs | **469 µs** |
| `trim` of each line | **2.28 ms** | 2.59 ms | 2.57 ms |
| `replace` of `log` by `LOG` | 912 µs | 660 µs | **615 µs** |

This was a shared cloud machine with 32 cores, which others were using at the time, so small differences mean little.
`to_str_lossy` is slower because it decodes and pushes one character at a time, where the crate copies each valid run
of bytes at once. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Is the meaning of each function the crate's?

The tests say so for 20,000 cases. The proofs say that each function does what its definition in `specs` says; that
the definitions are the crate's is tested, not proved.

### Are there methods on `[u8]`?

On `&[u8]` and `Vec<u8>`, through `ByteSlice`, as in the crate; `use bstr::ByteSlice` brings them in. Each is the
function of the same name, which takes the bytes first, and has its contract.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `bstr` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //bstr:bstr.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/bstr-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

bstr-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The functions, their names and their behaviour follow [`bstr`](https://github.com/BurntSushi/bstr) by Andrew Gallant
and others, which is under the [MIT](licenses/bstr/LICENSE-MIT) license or the [Apache License
2.0](licenses/bstr/LICENSE-APACHE). The `memchr` package comes from memchr-rattle, a port of
[`memchr`](https://github.com/BurntSushi/memchr) by the same author.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
