# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Decoding follows the rules of UTF-8.** [`bstr/specs/Bytes.antt`](bstr/specs/Bytes.antt) defines what `decode_utf8`
gives: the first character and the length of its encoding, or, when the bytes start with no character, the length of
the fault, which is one byte if that byte can begin no character and else the longest start of the bytes that could.
`decode_last_utf8` gives the last character and its length, or says that no character ends the bytes and gives from one
to three bytes to drop. What a character's encoding is, and which bytes begin one, are Rattle's definitions, which
follow section 3.9 of the Unicode standard.

**Lossy conversion keeps every character and marks every fault.** `chars` and `to_str_lossy` give the characters that
decoding one after another gives, with U+FFFD for each fault, and `to_str_lossy` gives their UTF-8. `is_utf8` and
`to_str` say whether the bytes are UTF-8, and `to_str` gives the place and length of the first fault as Rattle's
`from_utf8` does.

**Search, cutting and trimming give what their definitions give.** The places of `find`, `rfind`, `find_byte`,
`rfind_byte` and `find_char` are those of the definitions in memchr-rattle. `find_iter` gives the places from left to
right without overlap. `split_str`, `split_once_str`, `rsplit_once_str`, `lines`, `lines_with_terminator`, `replace`
and `replacen` give the pieces and the text defined from those places. `trim`, `trim_start` and `trim_end` meet
Rattle's `TrimsStart` and `TrimsEnd` with `char::is_whitespace`: they remove whole White_Space characters, and stop at
the first character that is not one or at a fault.

**The methods and `Display` say the same.** The trait `ByteSlice` puts each function's contract on a method, over the
ghost member `bytes_of`, and its impls for `&[u8]` and `Vec<u8>` are proved to meet them. `Display` of `BStr` and of
`BString` states, through Rattle's `shows`, that a plain `{}` writes the text of `to_str_lossy`.

**All of it ends, and nothing panics or overflows**, for every input. The crate is total.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has `unsafe` code, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does `Debug` of `BStr` and `BString` spell the bytes as the crate does? | The vector test compares it in 20,000 cases. It has no contract beyond ending without a panic |
| Are the definitions the crate's? | The vector test compares 32 answers in each of 20,000 cases with the crate's, among them bytes cut short, surrogates, overlong encodings and numbers above U+10FFFF |
| How many bytes does `decode_last_utf8` drop for a fault at the end? | The contract allows one to three, and says that no character ends the bytes. The number is tested |
| Is Rattle's `char::is_whitespace` the property White_Space that the crate trims by? | The tests trim around U+0085, U+00A0, U+1680, U+2028 and U+3000, and leave U+200B and U+FEFF |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory? | Nothing. That ends the program, and the theorem allows it |

## What the proofs rest on

- **The definitions** in [`bstr/specs`](bstr/specs) and those of Rattle that they use. They are the part to review
  against the crate's documentation.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
