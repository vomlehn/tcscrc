"""tcscrc for Python: every CRC of the reveng catalogue by name or alias,
and any other by its parameters, of any width from 1 to 128 bits, and the
simple checksums, the sum and the exclusive or of the bytes.

The package is the Rust crate tcscrc, through the extension module
``tcscrc._native``, so that a CRC computed here is the one Rust, C and C++
compute: there is one implementation, and this is a bridge to it.

>>> import tcscrc
>>> kermit = tcscrc.find("CRC-16/CCITT")
>>> kermit.name
'CRC-16/KERMIT'
>>> crc = tcscrc.Crc(kermit.params)
>>> crc.checksum(b"123456789") == kermit.check
True

:func:`find` takes a name or an alias in any case, with or without its
hyphens, slashes and underscores. :class:`Crc` takes a :class:`Params` or a
name, and its :meth:`Crc.digest` runs a CRC over bytes that arrive in
pieces. :func:`put` and :func:`get` write and read a value as bytes, in
either order. :class:`ParamsError`, a :class:`ValueError`, says what is
wrong with parameters that describe no CRC.

:class:`Simple` is a checksum that is not a CRC, the sum of the bytes
(``SUM-8``, ``SUM-16``, ``SUM-32``) or their exclusive or (``XOR-8``), by
its name; :func:`simple` lists them.

>>> hex(tcscrc.Simple("xor8").checksum(b"123456789"))
'0x31'

Every class may be shared between threads.
"""

from tcscrc._native import (
    Algorithm,
    Crc,
    Digest,
    Params,
    ParamsError,
    Simple,
    catalogue,
    find,
    get,
    put,
    simple,
)

__all__ = [
    "Algorithm",
    "Crc",
    "Digest",
    "Params",
    "ParamsError",
    "Simple",
    "catalogue",
    "find",
    "get",
    "put",
    "simple",
]
