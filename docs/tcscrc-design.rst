=============
tcscrc Design
=============

.. contents:: Table of Contents
   :depth: 2
   :local:

What It Is For
==============
The TCS software computes CRCs in several places: tcspecial checks what it
keeps on storage and the frames a device sends, and expectb's scripts check
what a device says. Each had a CRC of its own: tcspecial one, through
tcs-xtce's routine, and expectb a table of the whole catalogue. tcscrc is the
one they share, so that a CRC is named, stated and computed one way across
the TCS software, and a mistake in it is fixed once.

The qualities that decide its design are the TCS software's, in their order:
**reliability**, then **ease of use**, then **maintainability**, then
**flexibility**.

Requirements
============
Each requirement says why it is there. A requirement the code no longer
meets is a bug in one or the other.

One implementation
------------------
Requirement
   There is one implementation of the CRC, in Rust, the ``tcscrc`` crate.
   C, C++ and Python use it through bridges -- ``tcscrc-c`` and
   ``tcscrc-python`` -- that hold no CRC arithmetic of their own.

   Why: two implementations are two sets of bugs, and a CRC two languages
   computed differently is a link that fails only between them.

Every CRC
---------
Requirement
   Any CRC of the Rocksoft model can be stated: a width from 1 to 128 bits,
   a polynomial, an initial register, whether bytes go in reflected,
   whether the result comes out reflected, and a final XOR, each value in
   the low *width* bits. Parameters outside that -- a width out of range, a
   value with a bit at or above the width, an even polynomial -- are
   refused, with what is wrong, when they are stated, not computed with.

   Why: a device may use any CRC, and a configuration that states a
   CRC wrongly should be refused when it is loaded, not fail in flight.
   Input and output reflection are separate because some CRCs, such as
   CRC-12/UMTS, reflect one and not the other.

Requirement
   Every algorithm of the reveng catalogue is in ``tcscrc::CATALOGUE``,
   with its name, aliases, class, parameters, check value and residue.
   The table is generated from the catalogue by ``tools/gen-catalogue``,
   and a test holds every entry to the ``crc-catalog`` crate's statement of
   it, a second reading of the same catalogue.

   Why: typed in by hand, 113 sets of parameters are 113 chances of a typo;
   generated and checked against a second source, a mistake in either is
   found.

Requirement
   Every algorithm gives its check value, computed by the table and by the
   model a bit at a time, and the two agree on data of every length up to
   three bytes past a table's span, whole and in pieces.

   Why: the check value is the catalogue's own test of an algorithm;
   comparing with the bitwise model as well tests the table on data the
   check value does not cover.

The simple checksums
--------------------
Requirement
   Beside the CRCs, the sum of the bytes in 8, 16 and 32 bits and their
   exclusive or in 8 are in ``tcscrc::SIMPLE``, named ``SUM-8``,
   ``SUM-16``, ``SUM-32`` and ``XOR-8``, each with its check value, which a
   test holds them to. ``tcscrc::Checksum`` is either kind, and
   ``Checksum::named`` finds either by any name, the CRCs first.

   Why: some devices check their frames with a sum or an XOR and no CRC,
   and a configuration naming the checksum a device uses should name either
   kind the one way. They are not put in the catalogue's table, which holds
   only the catalogue's algorithms and is generated from it.

Names
-----
Requirement
   An algorithm is found by its name or any of its aliases, comparing only
   letters and digits and ignoring case. No two names of the catalogue and
   the simple checksums are the same name when compared so, and a test
   checks every pair.

   Why: a configuration's author writes the name they know, in the case and
   punctuation they remember -- ``CRC-32C``, ``crc32c``, ``crc16_kermit``,
   which is how expectb's scripts spelled them -- and a lookup that missed
   on a hyphen would be a configuration refused for nothing. Ignoring so
   much is safe only while it never makes two algorithms one, which is what
   the test holds it to.

Requirement
   The aliases are the catalogue's, and no others. The simple checksums
   have none.

   Why: the catalogue is the one authority on what a name means; a TCS
   alias of its own would be a name nobody else uses the same way.

Flight software
---------------
Requirement
   The ``tcscrc`` crate is ``no_std`` and allocates nothing. A ``Crc`` can
   be made by a ``const fn``, so that it can be a ``static``.

   Why: it runs on the vehicle, where nothing may allocate once a program
   is running, and may run where there is no operating system.

Requirement
   Computing a CRC allocates nothing in any language. The C bridge
   allocates a CRC's table only in ``tcscrc_crc_new``, which a program
   calls as it starts; the Python bridge allocates the objects Python
   makes for every value.

Requirement
   Every type may be sent between threads, and every type but a digest may
   be shared by threads at once. A ``Crc`` never changes once made; a
   digest changes with each update.

C and C++
---------
Requirement
   C and C++ include one header, ``tcscrc-c.h``, which serves both: the C
   declarations under ``extern "C"``, and, for C++ alone, a class that
   frees its CRC itself. A test compiles a program against it with gcc as
   C11 and with g++ as C++11, with every warning an error, and runs both,
   which must print the catalogue's figures.

   Why: the header is written by hand, so nothing else proves it says what
   the library does.

Requirement
   The shared library's soname is ``libtcscrc-c.so.<ABI>``, the ABI's
   version in ``tcscrc-c/abi-version``, which goes up only when a program
   built against the old header would no longer work.

Python
------
Requirement
   Python uses the crate through an extension module, built with PyO3 for
   the stable ABI of Python 3.10, so that one build serves every Python
   from 3.10 on and a wheel needs nothing compiled where it is installed.

Delivery
--------
Requirement
   tcscrc is delivered as the ``tcscrc`` crate on crates.io; the ``tcscrc``
   .deb and .rpm packages, holding the C/C++ library and the Python
   package under ``/opt/tcs``; and the ``tcscrc`` distribution on PyPI.
   Everything here is operational code, and named as operational code is:
   ``tcs`` followed by a letter.

How It Works
============

The register
------------
A CRC is a register of *width* bits that each bit of the data is shifted
through. ``Params::bitwise`` does exactly that, a bit at a time, and is the
model the rest is tested against; it is too slow to fly.

``Crc`` does it a byte at a time, from a table of what each value of the byte
the register meets does to it. To make one loop serve every width, the
register is kept where a byte lines up with it whatever the width:

- Where bytes go in reflected, the register is kept reflected, in the low
  bits of a ``u128``, and a byte meets its low eight bits.
- Otherwise it is kept in the *high* bits of the ``u128``, and a byte meets
  its top eight.

So a CRC-3 and a CRC-82 take the same steps, and a width less than eight
needs nothing special. At the end the register is moved back to the low bits
and reflected if the output's reflection differs from the input's, which is
how CRC-12/UMTS comes out right.

The table is 256 ``u128`` registers, 4 KiB, made by ``Crc::new``, a
``const fn``.

A digest's state
----------------
A ``Digest`` borrows its ``Crc``. A C or Python caller cannot hold a Rust
borrow between calls, so ``Digest::state`` gives the register, and
``Crc::resume`` takes it up again; the bridges keep the state in the
caller's ``tcscrc_digest`` or ``Digest`` object. The state means nothing
outside the library.

The catalogue
-------------
``tools/gen-catalogue`` reads the catalogue's page of every algorithm and
writes four files:

- ``tcscrc/src/catalogue.rs``, the table;
- ``tcscrc/tests/against_crc_catalog.rs``, the test against
  ``crc-catalog``;
- ``tcscrc-c/src/names.rs``, the names as C strings, which a test holds to
  the table's;
- ``docs/catalogue.rst``, the manual's list.

It takes only facts from the page: numbers and names. The page is not kept
here; ``make catalogue PAGE=<all.htm>`` remakes the four files from a copy
saved from https://reveng.sourceforge.io/crc-catalogue/all.htm.

Where It Is Used
================
- tcspecial's ``tcsprotocol`` names and computes the CRCs a configuration
  states, such as a framing node's checksum, through tcscrc.
- expectb's scripts name a CRC as tcscrc does.
