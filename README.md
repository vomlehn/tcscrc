# tcscrc

Operational code: every CRC -- the reveng catalogue's algorithms by name or
by any alias, and any other by its parameters, of any width from 1 to 128
bits -- and the simple checksums, the sum of the bytes (SUM-8, SUM-16,
SUM-32) and their exclusive or (XOR-8), in Rust, for C and C++, and for
Python, allocating nothing to compute.

Summary
=======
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

Languages
---------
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

Memory and threads
------------------
Computing a CRC allocates nothing, in any language. A CRC's table, 4 KiB,
is made once: in Rust by a `const fn`, so it can be a `static`; in C by
`tcscrc_crc_new`, as a program starts. Everything may be shared between
threads, except a digest, a CRC running over data in pieces, which one
thread uses at a time.

Documentation
=============
- [tcscrc User Guide](docs/tcscrc.html): installing it, and using it from
  each language.
- [The Catalogue of CRCs](docs/catalogue.html): every algorithm.
- [tcscrc Design](docs/tcscrc-design.html): its requirements, and how it
  meets them.
- The crate's API: [docs.rs/tcscrc](https://docs.rs/tcscrc). The C and
  C++ API: the Doxygen comments in
  [`tcscrc-c/include/tcscrc-c.h`](tcscrc-c/include/tcscrc-c.h). The Python
  API: `help(tcscrc)`.

Deliverables
============
None is published yet.

- **crates.io:**
  - `tcscrc`, the library (not yet published). Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - nothing else.
- **rpm** and **deb:**
  - `tcscrc` (not yet published): the C/C++ library `libtcscrc-c`, shared
    and static, its header `tcscrc-c.h` and `tcscrc-c.pc`; the Python
    package `tcscrc`; the documents; the C and C++ examples. Needs:
    - the C library: the distribution; installed with it.
    - Python 3.10 or later (`python3`): the distribution; recommended, for
      the Python package.
- **PyPI:**
  - `tcscrc` (not yet published): the Python package, with the compiled
    library in each wheel. Needs:
    - Python 3.10 or later: [python.org](https://www.python.org) or the
      system; not supplied.
    - where pip finds no wheel for the system, which it then builds from
      the sdist: Rust 1.85 or later and a C linker, from
      [rustup](https://rustup.rs); not supplied. The user guide's
      "Installing Rust" gives the steps.

Building
========
From the repository root:

1. Have a Rust toolchain, the newest stable, and a C compiler: the user
   guide's
   [Installing Rust](https://vomlehn.github.io/tcscrc/docs/tcscrc.html#installing-rust)
   gives the steps. Have Python 3.10 or later, with `ruff` and `mypy` for
   the checks.
2. Have [tcs-helpers](https://github.com/vomlehn/tcs-helpers) checked out
   beside this repository, or set `TCS_HELPERS` to where it is: the checks
   and the packaging use it from its checkout.
3. Build and test:

   ```
   make build     # the crates, and the Python module in place
   make test      # Rust, C and C++ (needs gcc and g++), and Python
   make check     # everything make test does, and clippy, rustfmt, ruff,
                  # mypy, line widths, the HTML pages and the names
   ```

   `make help` lists every target.

4. To build the packages, `make packages` (needs `dpkg-deb` and
   `rpmbuild`); they are written to `build/packages`. To build the Python
   wheel and sdist, `make python-dist`, which needs `maturin` and `twine`.

Changing the catalogue
----------------------
The catalogue's four generated files are committed. When the reveng
catalogue changes:

1. Save its page of every algorithm,
   https://reveng.sourceforge.io/crc-catalogue/all.htm, somewhere outside
   this repository.
2. Run `make catalogue PAGE=<that file>`.
3. Run `make check`. The test against the `crc-catalog` crate fails where
   that crate has not caught up; update it in `tcscrc/Cargo.toml` when it
   has.

Publishing a release
--------------------
Publishing is outward and cannot be taken back, so it is done by hand:

1. Set the version in `Cargo.toml`'s `[workspace.package]`, the
   `version = "=..."` of each crate's `tcscrc` dependency, and
   `tcscrc-python/python/pyproject.toml`; add the release's entry to
   `CHANGELOG.md` and `docs/release-notes/<version>.md`; `make check`.
2. crates.io: `cargo publish -p tcscrc`.
3. PyPI: take the wheels and the sdist from the release commit's run of
   the Wheels workflow (`.github/workflows/wheels.yml`), which builds them
   in the manylinux2014 containers, for x86-64 and 64-bit ARM, and tests
   each installed on an old and a new system: `gh run download <run-id>
   -D dist`, then `python3 -m twine upload dist/*/*`. Not
   `make python-dist`'s wheel, which is for this machine's glibc and newer
   alone, and which pip refuses on most systems.
4. The .deb and .rpm: `make publish-release RELEASE_TAG=v<version>
   RELEASE_NOTES=docs/release-notes/<version>.md`, which builds the packages
   and publishes them as the GitHub release.

License
=======
Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE)
or the [MIT license](LICENSE-MIT), at your option.

The catalogue's figures -- each algorithm's parameters, check value,
residue, class and names -- are from Greg Cook's
[catalogue of parametrised CRC algorithms](https://reveng.sourceforge.io/crc-catalogue/),
and are checked against the [crc-catalog](https://crates.io/crates/crc-catalog)
crate's.
