# tcscrc

Every CRC, for Python: the reveng catalogue's algorithms by name or by any
alias, and any other by its parameters, of any width from 1 to 128 bits;
and the simple checksums, the sum of the bytes (`SUM-8`, `SUM-16`,
`SUM-32`) and their exclusive or (`XOR-8`).

```python
import tcscrc

kermit = tcscrc.find("crc-16/ccitt")  # any name, any case
print(kermit.name)  # CRC-16/KERMIT
crc = tcscrc.Crc(kermit.params)  # or tcscrc.Crc("CRC-16/CCITT")
assert crc.checksum(b"123456789") == kermit.check

digest = tcscrc.Crc(tcscrc.Params(16, 0x1021, init=0xFFFF)).digest()
digest.update(b"1234")
digest.update(b"56789")
print(hex(digest.finish()))  # 0x29b1
```

The package is the Rust crate [tcscrc](https://crates.io/crates/tcscrc),
through a compiled extension module, so that it computes exactly what Rust,
C and C++ do. Each wheel serves every Python from 3.10 on.

Installing
----------
```
python3 -m pip install tcscrc
```

**PyPI publication is pending.** Until tcscrc is on PyPI, pip answers
`No matching distribution found for tcscrc`; take the package from
tcscrc's `.deb` or `.rpm`, or build it from a checkout, as
[the manual](https://vomlehn.github.io/tcscrc/docs/tcscrc.html) says.

**Where pip has no wheel for your system it builds the package from its
source, and that needs a Rust compiler, Rust 1.85 or later, and a C
linker.** The wheels are for Linux with glibc 2.17 or later, on x86-64
and 64-bit ARM, and Python 3.10 or later. Elsewhere -- macOS, Windows,
Alpine and other musl systems, other processors -- and whenever you build
from a checkout, install Rust first:

1. Have a C compiler and linker: `sudo apt install build-essential` on
   Debian and Ubuntu, `sudo dnf install gcc` on Fedora and RHEL, or
   `xcode-select --install` on macOS.
2. Install Rust with rustup, the Rust project's own installer, as
   [rust-lang.org](https://www.rust-lang.org/tools/install) describes:

   ```
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

   It asks how to install; the default is right. On Windows, download and
   run `rustup-init.exe` from [rustup.rs](https://rustup.rs) instead.
3. Open a new terminal, or run `. "$HOME/.cargo/env"`, so that `cargo`
   is on your path, and check the version: `rustc --version` must say
   1.85 or later. If Rust was already installed with rustup,
   `rustup update stable` brings it up to date.
4. Run `python3 -m pip install tcscrc` again. Building takes a minute or
   so.

A distribution's own Rust package (`rustc` and `cargo`) serves too, if it
is 1.85 or later; many long-term releases' are older, which is why rustup
is the way given here.

- `find(name)`: an algorithm of Greg Cook's
  [catalogue](https://reveng.sourceforge.io/crc-catalogue/) by its name or
  an alias; `catalogue()`: all 113.
- `Params(width, poly, init=0, refin=False, refout=False, xorout=0)`: any
  CRC of the Rocksoft model; `ParamsError`, a `ValueError`, says what is
  wrong with one that is not.
- `Crc(params or name)`: `checksum(data)`, and `digest()` for data in
  pieces.
- `Simple(name)`: the checksums that are not CRCs, the sum of the bytes
  (`SUM-8`, `SUM-16`, `SUM-32`) and their exclusive or (`XOR-8`);
  `simple()`: all four.
- `put(value, order, n)` and `get(order, data)`: a CRC as bytes.

See the [user guide](https://vomlehn.github.io/tcscrc/docs/tcscrc.html) and
the [repository](https://github.com/vomlehn/tcscrc).

Licensed under either of Apache-2.0 or MIT, at your option.
