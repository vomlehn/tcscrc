=================
tcscrc User Guide
=================

.. contents:: Table of Contents
   :depth: 2
   :local:

What tcscrc Is
==============
tcscrc computes CRCs: every algorithm of Greg Cook's `catalogue of
parametrised CRC algorithms <https://reveng.sourceforge.io/crc-catalogue/>`__,
found by its name or by any of its aliases, and any other CRC stated by its
parameters, of any width from 1 to 128 bits. Beside them it has the simple
checksums that are not CRCs: the sum of the bytes and their exclusive or
(see `The Simple Checksums`_).

It is one library, written in Rust, with bridges to it for C and C++ and for
Python, so that a CRC computed in any of the four languages is computed by
the same code and comes out the same. It is the CRC of the TCS software:
tcspecial's configurations name a CRC by what this library calls it, and
expectb's scripts do too.

It is operational code, which a mission depends on while it operates, so it
is built for flight software:

- Computing a CRC allocates nothing. In Rust, nothing in the library
  allocates at all, and it needs no standard library (it is ``no_std``).
- A CRC is computed a byte at a time from a table of 256 registers, 4 KiB,
  made once, before it is used.
- Everything may be shared by any number of threads at once, except a
  running CRC over data that arrives in pieces (a *digest*), which one
  thread uses at a time.

Naming a CRC
============
Any name of an algorithm finds it: its name in the catalogue, such as
``CRC-16/IBM-3740``, or one of its aliases, such as ``CRC-16/CCITT-FALSE``.
Case does not matter, and neither does anything but the letters and digits,
so these all find the same algorithm::

   CRC-16/IBM-3740
   crc-16/ibm-3740
   crc16_ibm_3740
   CRC-16/CCITT-FALSE
   crc16ccittfalse

No two of the catalogue's names are the same name when compared this way,
so a name finds one algorithm and never another's: the library's tests
check this for every pair.

People often know the protocol rather than the CRC's name. These are the
CRCs most often wanted, with their catalogue names and the aliases people
use for them; `The Catalogue of CRCs <catalogue.html>`__ lists every one.

.. list-table::
   :header-rows: 1
   :widths: 28 30 42

   * - Name
     - Often called
     - Used by
   * - ``CRC-8/SMBUS``
     - ``CRC-8``
     - SMBus packet error checking
   * - ``CRC-8/MAXIM-DOW``
     - ``CRC-8/MAXIM``, ``DOW-CRC``
     - Dallas/Maxim 1-Wire
   * - ``CRC-15/CAN``
     - ``CRC-15``
     - CAN
   * - ``CRC-16/ARC``
     - ``CRC-16``, ``ARC``, ``CRC-IBM``
     - ARC and LHA archives
   * - ``CRC-16/IBM-3740``
     - ``CRC-16/CCITT-FALSE``, ``CRC-16/AUTOSAR``
     - many embedded protocols; CCSDS space packets and frames
   * - ``CRC-16/IBM-SDLC``
     - ``CRC-16/X-25``, ``X-25``, ``CRC-B``
     - HDLC, X.25, PPP and IrDA frame checks
   * - ``CRC-16/KERMIT``
     - ``CRC-16/CCITT``, ``CRC-CCITT``, ``KERMIT``
     - Kermit; Bluetooth
   * - ``CRC-16/XMODEM``
     - ``XMODEM``, ``ZMODEM``, ``CRC-16/ACORN``
     - XMODEM and ZMODEM
   * - ``CRC-16/MODBUS``
     - ``MODBUS``
     - Modbus RTU
   * - ``CRC-16/USB``
     - --
     - USB data packets
   * - ``CRC-24/OPENPGP``
     - ``CRC-24``
     - OpenPGP ASCII armour
   * - ``CRC-32/ISO-HDLC``
     - ``CRC-32``, ``PKZIP``, ``CRC-32/V-42``
     - Ethernet, PPP, zip, gzip and PNG
   * - ``CRC-32/ISCSI``
     - ``CRC-32C``, ``CRC-32/CASTAGNOLI``
     - iSCSI, SCTP, ext4 and Btrfs
   * - ``CRC-32/BZIP2``
     - ``CRC-32/AAL5``, ``B-CRC-32``
     - bzip2 and ATM AAL5
   * - ``CRC-32/MPEG-2``
     - --
     - MPEG-2 transport streams
   * - ``CRC-32/CKSUM``
     - ``CKSUM``, ``CRC-32/POSIX``
     - POSIX ``cksum``
   * - ``CRC-64/XZ``
     - ``CRC-64/GO-ECMA``
     - xz

"CRC-16/CCITT" is a name to be careful with. The catalogue gives it to
``CRC-16/KERMIT``, but many people mean ``CRC-16/IBM-3740`` by it, which the
catalogue calls ``CRC-16/CCITT-FALSE``. The two give different CRCs. Where a
configuration says "CRC-16/CCITT", tcscrc computes Kermit's, as the
catalogue does; check a CRC against its check value (below) before relying
on it.

The classes
-----------
The catalogue says how well it knows each algorithm's parameters are right,
and tcscrc gives that as the algorithm's class:

attested
   A standard or the code of the system that uses it gives the algorithm,
   and independent sources agree.
confirmed
   Codewords from a real system confirm it, though no standard gives it
   whole.
academic
   A standard or paper gives it, with no real codewords to confirm it.
third-party
   Known only from a third party's account.

The check value
---------------
Every algorithm's *check value* is its CRC of the nine ASCII bytes
``123456789``. A CRC computed some other way, by a device or by another
program, can be compared with tcscrc's by computing both over those nine
bytes: if they differ, the two are not the same CRC.

The Simple Checksums
--------------------
Some devices check a frame with no CRC, only the sum of its bytes or their
exclusive or (an XOR, which some call a longitudinal redundancy check).
tcscrc has these too, named as the CRCs are and found the same way, in any
case and with or without the hyphen:

========  ==================================================  ===========
Name      What it is                                          Check value
========  ==================================================  ===========
SUM-8     the sum of the bytes, its low 8 bits                0xdd
SUM-16    the sum of the bytes, its low 16 bits               0x01dd
SUM-32    the sum of the bytes, its low 32 bits               0x000001dd
XOR-8     the exclusive or of the bytes                       0x31
========  ==================================================  ===========

The check value is each one's result for ``123456789``, as a CRC's is. No
simple checksum's name is a CRC's, so where a configuration or a program
takes the name of either -- a tcspecial framing node's ``checksum``, Rust's
``Checksum::named`` -- one name says which.

Neither finds what a CRC finds: two bytes swapped give the same sum, and two
errors in the same bit give the same XOR. Use one only where a device does.

Installing
==========
tcscrc is delivered four ways. Choose the one for the language you work in.

From crates.io, for Rust
------------------------
1. In your crate's directory, run::

      cargo add tcscrc

2. Build as usual, with ``cargo build``. Cargo fetches tcscrc.

As a .deb or .rpm package, for C, C++ and Python
-------------------------------------------------
The ``tcscrc`` package holds the C/C++ library, shared and static, its
header ``tcscrc-c.h`` and pkg-config file ``tcscrc-c.pc``, the Python
package, these documents, and the C and C++ examples, all under
``/opt/tcs``, the tree every TCS package shares.

1. Download the package for your system from the release on GitHub:
   ``tcscrc_<version>-1_amd64.deb`` for Debian and Ubuntu,
   ``tcscrc-<version>-1.x86_64.rpm`` for Fedora and RHEL.
2. Install it:

   - Debian or Ubuntu: ``sudo apt install ./tcscrc_<version>-1_amd64.deb``
   - Fedora or RHEL: ``sudo dnf install ./tcscrc-<version>-1.x86_64.rpm``

3. Log out and in again, or run ``. /etc/profile.d/tcscrc.sh``, so that
   ``pkg-config`` finds ``tcscrc-c.pc``.
4. Check it::

      pkg-config --modversion tcscrc-c
      python3 -c 'import tcscrc; print(tcscrc.find("CRC-32").name)'

   The first prints the version; the second prints ``CRC-32/ISO-HDLC``.

From PyPI, for Python alone
---------------------------
1. Run::

      python3 -m pip install tcscrc

   Use a virtual environment where your system's Python refuses packages
   from pip. Where there is a wheel for your system -- Linux with glibc
   2.17 or later, on x86-64 or 64-bit ARM -- it holds the compiled
   library, and nothing is built. **Anywhere else pip builds the package
   from its source, which needs Rust 1.85 or later and a C linker**:
   install them first, as `Installing Rust`_ says. A ``.deb`` or ``.rpm``
   package never needs Rust.
2. Check it::

      python3 -c 'import tcscrc; print(tcscrc.find("CRC-32").name)'

From the source
---------------
Building from a checkout always needs Rust (see `Installing Rust`_). Then
see "Building" in the `README <../index.html>`__.

Installing Rust
---------------
Rust is needed to build tcscrc from its source: to install the Python
package where pip has no wheel for your system, or to build anything from
a checkout. The Python package needs Rust 1.85 or later, the Rust library
alone 1.77 or later. The Rust project's own installer, rustup, is the way
given here, as `rust-lang.org <https://www.rust-lang.org/tools/install>`__
describes it.

1. Have a C compiler and linker, which Rust links with:

   - Debian or Ubuntu: ``sudo apt install build-essential``
   - Fedora or RHEL: ``sudo dnf install gcc``
   - macOS: ``xcode-select --install``

2. Install rustup and, with it, the newest stable Rust::

      curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

   It asks how to install; the default is right. It installs into your
   home directory, under ``~/.cargo`` and ``~/.rustup``, and needs no
   ``sudo``. On Windows, download and run ``rustup-init.exe`` from
   `rustup.rs <https://rustup.rs>`__ instead.

3. Open a new terminal, or run ``. "$HOME/.cargo/env"``, so that ``cargo``
   and ``rustc`` are on your path.

4. Check it::

      rustc --version

   It prints the version, which must be 1.85 or later for the Python
   package. If Rust was installed with rustup before,
   ``rustup update stable`` brings it up to date.

What can go wrong:

- pip says "Cargo, the Rust package manager, is not installed or is not
  on PATH": Rust is not installed, or not on the path pip runs with. Open a new terminal, or run ``. "$HOME/.cargo/env"``,
  and run pip again.
- ``linker `cc` not found``: step 1 was skipped.
- A message that a package "requires rustc 1.85" or later: the Rust found
  is older, often a distribution's own package. Install rustup as above;
  its Rust comes first on the path.

A distribution's own Rust (``rustc`` and ``cargo``) serves too if it is new
enough; many long-term releases' are not, which is why rustup is given
here.

Using It from Rust
==================
.. code-block:: rust

   use tcscrc::{find, Crc, Params};

   // One of the catalogue's, by any of its names.
   let kermit = find("CRC-16/CCITT").expect("in the catalogue");
   assert_eq!(kermit.name, "CRC-16/KERMIT");
   let crc = Crc::new(kermit.params);
   assert_eq!(crc.checksum(b"123456789"), kermit.check);

   // One of your own, checked.
   let mine = Params::new(16, 0x1021, 0xffff, false, false, 0)
       .expect("parameters that describe a CRC");
   let crc = Crc::new(mine);

   // Over data that arrives in pieces.
   let mut digest = crc.digest();
   digest.update(b"1234");
   digest.update(b"56789");
   assert_eq!(digest.finish(), 0x29b1);

A ``Crc`` can be made at compile time, so flight software can keep its CRCs
in ``static`` items and make nothing as it starts:

.. code-block:: rust

   const CCSDS: tcscrc::Params =
       match tcscrc::Params::new(16, 0x1021, 0xffff, false, false, 0) {
           Ok(p) => p,
           Err(_) => panic!("not a CRC"),
       };
   static CRC: tcscrc::Crc = tcscrc::Crc::new(CCSDS);

``tcscrc::put`` and ``tcscrc::get`` write a CRC as bytes and read it back,
in either order, ``Order::Big`` (most significant byte first) or
``Order::Little``; ``Params::bytes`` says how many bytes a CRC takes.

The simple checksums are ``tcscrc::SIMPLE``, found by
``tcscrc::find_simple``; ``Simple::update`` goes on from the checksum of the
pieces before. ``tcscrc::Checksum::named`` finds either kind by name, and
computes either:

.. code-block:: rust

   let sum = tcscrc::find_simple("sum8").expect("a simple checksum");
   assert_eq!(sum.checksum(b"123456789"), 0xdd);
   let either = tcscrc::Checksum::named("XOR-8").expect("a checksum");
   assert_eq!((either.bytes(), either.checksum(b"123456789")), (1, 0x31));

The crate's API documentation is on `docs.rs <https://docs.rs/tcscrc>`__.

Using It from C and C++
=======================
Include ``tcscrc-c.h``, and link with ``libtcscrc-c``. With the package
installed:

1. Write the program; ``/opt/tcs/share/examples/tcscrc/check.c`` and
   ``check.cpp`` are complete ones.
2. Compile it::

      cc  check.c   $(pkg-config --cflags --libs tcscrc-c) -o check
      c++ check.cpp $(pkg-config --cflags --libs tcscrc-c) -o check

3. Run it. It prints the catalogue's size, finds ``crc-16/ccitt``, and
   prints its check value three ways, all ``0x...2189``.

In C:

.. code-block:: c

   #include "tcscrc-c.h"

   const tcscrc_algorithm *a = tcscrc_find("CRC-32C");
   tcscrc_params params;
   tcscrc_crc *crc;
   tcscrc_u128 value;

   if (!a || tcscrc_algorithm_params(a, &params, NULL, NULL) ||
       tcscrc_crc_new(&params, &crc))
           return 1;                  /* as the program starts */
   tcscrc_checksum(crc, data, len, &value);   /* value.lo is the CRC */
   tcscrc_crc_free(crc);

A CRC of up to 128 bits is a ``tcscrc_u128``, two 64-bit halves, ``hi`` and
``lo``; a CRC of 64 bits or fewer is all in ``lo``. A function that can fail
returns a ``tcscrc_status``, ``TCSCRC_OK`` (zero) when it did not, and
``tcscrc_status_message`` says what any other means.

``tcscrc_crc_new`` allocates the CRC's table and ``tcscrc_crc_free`` frees
it, so make your CRCs as the program starts. Nothing else allocates. A
running CRC over data in pieces is a ``tcscrc_digest``, which the caller
keeps: ``tcscrc_digest_begin``, ``tcscrc_digest_update`` and
``tcscrc_digest_finish``.

In C++, the class ``tcscrc::Crc`` frees its CRC itself, and may be made from
a name:

.. code-block:: cpp

   tcscrc::Crc crc("CRC-32C");
   tcscrc_u128 value;
   if (!crc.ok() || crc.checksum(data, len, value))
           return 1;

The simple checksums are found by ``tcscrc_find_simple`` and computed by
``tcscrc_simple_update``, given 0 as the checksum so far for the first piece;
nothing need be freed, since the library keeps them. In C++,
``tcscrc::Simple``:

.. code-block:: cpp

   tcscrc::Simple sum("SUM-16");
   if (!sum.ok() || sum.checksum(data, len, value))
           return 1;

The header is the documentation of every function, in Doxygen comments.

Using It from Python
====================
.. code-block:: python

   import tcscrc

   kermit = tcscrc.find("crc-16/ccitt")
   print(kermit.name, kermit.aliases, kermit.class_)
   crc = tcscrc.Crc(kermit.params)        # or tcscrc.Crc("CRC-16/CCITT")
   assert crc.checksum(b"123456789") == kermit.check

   mine = tcscrc.Params(16, 0x1021, init=0xFFFF)
   digest = tcscrc.Crc(mine).digest()
   digest.update(b"1234")
   digest.update(b"56789")
   print(hex(digest.finish()))            # 0x29b1

   tcscrc.put(0x29B1, "big", 2)           # b')\xb1'

   xor = tcscrc.Simple("xor8")            # SUM-8, SUM-16, SUM-32, XOR-8
   print(hex(xor.checksum(b"123456789"))) # 0x31

``tcscrc.ParamsError``, a ``ValueError``, says what is wrong with parameters
that describe no CRC. ``tcscrc.catalogue()`` is every algorithm, and
``tcscrc.simple()`` every simple checksum. Python
calls the Rust library through the extension module ``tcscrc._native``:
``help(tcscrc)`` documents each.

What Can Go Wrong
=================
A CRC from tcscrc differs from a device's.
   Compute both over ``123456789`` and compare with the catalogue's check
   value. The commonest cause is a name meaning two things, as
   "CRC-16/CCITT" does (see `Naming a CRC`_); the next is the CRC's bytes
   written in the other order.

``find`` gives nothing for a name.
   The catalogue has no algorithm of that name. Look it up in `The Catalogue
   of CRCs <catalogue.html>`__, or state the CRC by its parameters.

``Params::new``, ``tcscrc_crc_new`` or ``tcscrc.Params`` refuses parameters.
   The width is out of 1 to 128, or a value has a bit at or above the width,
   or the polynomial is even. Write the polynomial without its highest term,
   as the catalogue does: CRC-16/IBM-3740's is ``0x1021``, not ``0x11021``.

A C program cannot find ``libtcscrc-c.so.1`` when it runs.
   The loader does not know ``/opt/tcs/lib``. The package tells it, in
   ``/etc/ld.so.conf.d/tcscrc.conf``; installed from the source without
   ``HOOKS=1``, set ``LD_LIBRARY_PATH=/opt/tcs/lib``.

``import tcscrc`` fails with the package installed.
   Python does not know ``/opt/tcs/lib/python3/site-packages``. The package
   tells it in a ``.pth`` file; otherwise set ``PYTHONPATH`` to it.

See Also
========
- `The Catalogue of CRCs <catalogue.html>`__: every algorithm.
- `tcscrc Design <tcscrc-design.html>`__: its requirements, and how it
  meets them.
- `tcspecial's manual <https://vomlehn.github.io/tcspecial/docs/manual.html>`__,
  the hub of the TCS software's documents.
