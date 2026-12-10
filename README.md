# tcscrc

Operational code: every CRC -- the reveng catalogue's algorithms by name or
by any alias, and any other by its parameters, of any width from 1 to 128
bits -- and the simple checksums, the sum of the bytes (SUM-8, SUM-16,
SUM-32) and their exclusive or (XOR-8), in Rust, for C and C++, and for
Python, allocating nothing to compute.

> **Status:** 0.1.0 is on [crates.io](https://crates.io/crates/tcscrc),
> and its .deb and .rpm are on the
> [GitHub releases](https://github.com/vomlehn/tcscrc/releases). The
> Python package is not on PyPI yet.

tcscrc computes CRCs. It has every algorithm of Greg Cook's
[catalogue of parametrised CRC algorithms](https://reveng.sourceforge.io/crc-catalogue/),
113 of them, each found by its name or any of its aliases in any case, with
or without its punctuation: `CRC-16/IBM-3740`, `crc16_ibm_3740` and
`CRC-16/CCITT-FALSE` are one algorithm. Any other CRC is stated by its
parameters, in the Rocksoft model the catalogue uses. Beside them are the
simple checksums that are not CRCs, by name too: the sum of the bytes
(`SUM-8`, `SUM-16`, `SUM-32`) and their exclusive or (`XOR-8`).

```rust
let kermit = tcscrc::find("CRC-16/CCITT").expect("an alias of KERMIT");
let crc = tcscrc::Crc::new(kermit.params);
assert_eq!(crc.checksum(b"123456789"), kermit.check);
```

It is the CRC of the TCS software, used by
[tcspecial](https://github.com/vomlehn/tcspecial) and
[expectb](https://github.com/vomlehn/expectb), so that a CRC is named and
computed one way across them.

## Installing

The [user guide's Installing](https://vomlehn.github.io/tcscrc/docs/tcscrc.html#installing) gives each way step by
step, and its [Getting Started](https://vomlehn.github.io/tcscrc/docs/tcscrc.html#getting-started) a first program in
each language. In short:

- **Rust:** `cargo add tcscrc`.
- **C, C++ and Python:** download the .deb or .rpm from the latest
  [release](https://github.com/vomlehn/tcscrc/releases) and install it
  with `sudo apt install ./tcscrc_<version>-1_amd64.deb` or
  `sudo dnf install ./tcscrc-<version>-1.x86_64.rpm`; then log in again.

## Documentation

- [tcscrc User Guide](https://vomlehn.github.io/tcscrc/docs/tcscrc.html): installing it, a first program, naming a
  CRC, using it from each language, troubleshooting, and building it.
- [The Catalogue of CRCs](https://vomlehn.github.io/tcscrc/docs/catalogue.html):
  every algorithm.
- [tcscrc Design](https://vomlehn.github.io/tcscrc/docs/tcscrc-design.html):
  its requirements, and how it meets them.
- The crate's API: [docs.rs/tcscrc](https://docs.rs/tcscrc). The C and
  C++ API: the Doxygen comments in
  [`tcscrc-c/include/tcscrc-c.h`](tcscrc-c/include/tcscrc-c.h). The Python
  API: `help(tcscrc)`.

## Languages

One library, written once, in Rust, with bridges to it:

- Rust: the `tcscrc` crate, `no_std`.
- C and C++: `libtcscrc-c`, built from `tcscrc-c`, with one header,
  `tcscrc-c.h`, for both languages; a test compiles a program against it as
  C and as C++ and runs both.
- Python 3.10 and later: the `tcscrc` package, the crate through the
  extension module `tcscrc._native`, built from `tcscrc-python`.

All three are operational code, which a mission depends on while it
operates; the catalogue's generator, `tools/gen-catalogue`, is a software
tool, and the tests are verification tools. `categories.toml` puts each
directory in its category, as "Code categories" in
[tcs-helpers' README](https://github.com/vomlehn/tcs-helpers#code-categories)
defines them.

## Memory and threads

Computing a CRC allocates nothing, in any language. A CRC's table, 4 KiB,
is made once: in Rust by a `const fn`, so it can be a `static`; in C by
`tcscrc_crc_new`, as a program starts. Everything may be shared between
threads, except a digest, a CRC running over data in pieces, which one
thread uses at a time.

## Deliverables

- **crates.io:**
  - [`tcscrc`](https://crates.io/crates/tcscrc), the library. Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - nothing else.
- **rpm** and **deb:**
  - `tcscrc`, from the
    [GitHub releases](https://github.com/vomlehn/tcscrc/releases): the
    C/C++ library `libtcscrc-c`, shared
    and static, its header `tcscrc-c.h` and `tcscrc-c.pc`; the Python
    package `tcscrc`; the documents; the C and C++ examples. Needs:
    - the C library: the distribution; installed with it.
    - Python 3.10 or later (`python3`): the distribution; recommended, for
      the Python package.
- **PyPI:**
  - `tcscrc` (not yet published; until it is, the .deb and .rpm carry
    the Python package): the Python package, with the compiled
    library in each wheel. Needs:
    - Python 3.10 or later: [python.org](https://www.python.org) or the
      system; not supplied.
    - where pip finds no wheel for the system, which it then builds from
      the sdist: Rust 1.85 or later and a C linker, from
      [rustup](https://rustup.rs); not supplied. The user guide's
      "Installing Rust" gives the steps.

## Building

[Building from the Source](https://vomlehn.github.io/tcscrc/docs/tcscrc.html#building-from-the-source) in the user
guide says what building needs and how; in short, with
[tcs-helpers](https://github.com/vomlehn/tcs-helpers) checked out beside
this repository, `make check` builds everything and runs every check,
and `make help` lists every target. Changing the catalogue and publishing
a release are in its
[Maintaining tcscrc](https://vomlehn.github.io/tcscrc/docs/tcscrc.html#maintaining-tcscrc).

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE)
or the [MIT license](LICENSE-MIT), at your option.

The catalogue's figures -- each algorithm's parameters, check value,
residue, class and names -- are from Greg Cook's
[catalogue of parametrised CRC algorithms](https://reveng.sourceforge.io/crc-catalogue/),
and are checked against the [crc-catalog](https://crates.io/crates/crc-catalog)
crate's.
