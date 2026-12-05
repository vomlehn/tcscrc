# tcscrc

Every CRC: the reveng catalogue's algorithms by name or by any alias, and
any other by its parameters, of any width from 1 to 128 bits; and the
simple checksums, the sum of the bytes (`SUM-8`, `SUM-16`, `SUM-32`) and
their exclusive or (`XOR-8`). `no_std`, allocation-free, and usable in a
`static`.

```rust
// Any of an algorithm's names, in any case, with or without punctuation.
let kermit = tcscrc::find("crc-16/ccitt").expect("an alias of KERMIT");
assert_eq!(kermit.name, "CRC-16/KERMIT");
let crc = tcscrc::Crc::new(kermit.params);
assert_eq!(crc.checksum(b"123456789"), kermit.check);

// Any CRC of the Rocksoft model, checked.
let params = tcscrc::Params::new(16, 0x1021, 0xffff, false, false, 0)
    .expect("a CRC");
let mut digest = tcscrc::Crc::new(params).digest();
digest.update(b"1234");
digest.update(b"56789");
assert_eq!(digest.finish(), 0x29b1);
```

- `CATALOGUE`: all 113 algorithms of Greg Cook's
  [catalogue](https://reveng.sourceforge.io/crc-catalogue/), each with its
  aliases, class, parameters, check value and residue, generated from it
  and checked against the [crc-catalog](https://crates.io/crates/crc-catalog)
  crate.
- `find`: an algorithm by its name or an alias, ignoring case and
  everything but letters and digits.
- `Crc`: a table-driven CRC, one byte a step, for any width from 1 to 128;
  `Crc::new` is a `const fn`.
- `Digest`: a CRC over data that arrives in pieces.
- `SIMPLE` and `find_simple`: the checksums that are not CRCs, the sum of
  the bytes (`SUM-8`, `SUM-16`, `SUM-32`) and their exclusive or (`XOR-8`).
- `Checksum::named`: a CRC or a simple checksum, by any of its names.
- `put` and `get`: a CRC as bytes, in either order.

tcscrc is the CRC of the TCS software, and has bridges for C and C++ and
for Python in its [repository](https://github.com/vomlehn/tcscrc). Its
[user guide](https://vomlehn.github.io/tcscrc/docs/tcscrc.html) says more.

Licensed under either of Apache-2.0 or MIT, at your option.
