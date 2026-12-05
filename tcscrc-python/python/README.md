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
