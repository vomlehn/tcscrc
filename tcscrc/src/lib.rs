//! Every CRC: the reveng catalogue's algorithms by name or by any of their
//! aliases, and any other a caller states by its parameters, of any width
//! from 1 to 128 bits.
//!
//! A CRC is stated in the Rocksoft model that Ross Williams set out and
//! Greg Cook's [catalogue of parametrised CRC algorithms][reveng] uses:
//! a width, a polynomial, an initial register, whether bytes go in and the
//! result comes out reflected, and a final XOR. [`Params`] holds those, and
//! [`Crc`] computes with them a byte at a time from a table it builds once.
//!
//! [`CATALOGUE`] is every algorithm of the catalogue, with its check value
//! (the CRC of the nine ASCII bytes `123456789`), its residue, its class
//! and its aliases, generated from the catalogue by `tools/gen-catalogue`.
//! [`find`] looks one up by what a person would write: its name or any
//! alias, in any case, with or without its hyphens, slashes and
//! underscores, so that `CRC-16/IBM-3740`, `crc16_ibm_3740` and
//! `CRC-16/CCITT-FALSE` are the same algorithm.
//!
//! ```
//! let kermit = tcscrc::find("CRC-16/CCITT").expect("an alias of KERMIT");
//! assert_eq!(kermit.name, "CRC-16/KERMIT");
//! let crc = tcscrc::Crc::new(kermit.params);
//! assert_eq!(crc.checksum(b"123456789"), kermit.check);
//! ```
//!
//! [`SIMPLE`] is the checksums that are not CRCs: the sum of the bytes, of
//! 8, 16 or 32 bits, and their exclusive or. A [`Checksum`] is either kind,
//! and [`Checksum::named`] finds one by any name of either.
//!
//! # For flight software
//!
//! Nothing here allocates, and the crate is `no_std`. A [`Crc`] is a
//! parameter set and a table of 256 registers, 4 KiB, made by a `const fn`,
//! so that it can be a `static`; a [`Digest`] is a running CRC over data
//! that arrives in pieces. Both are plain values, `Send` and `Sync`, and
//! may be shared by any number of threads, since computing changes
//! nothing in them.
//!
//! [reveng]: https://reveng.sourceforge.io/crc-catalogue/all.htm

#![no_std]
#![forbid(unsafe_code)]

// Generated, with the catalogue's numbers as the catalogue writes them, so
// that each can be found there as it is here.
#[allow(clippy::unreadable_literal)]
mod catalogue;

pub use catalogue::CATALOGUE;

// The sum and the exclusive or of the bytes, which are not CRCs but are
// named and found beside them.
mod simple;

pub use simple::{find_simple, Combine, Simple, SIMPLE};

/// The parameters of a CRC, in the Rocksoft model.
///
/// Every value is held in the low `width` bits of a `u128`, as the
/// catalogue writes it, whatever the width.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Params {
    /// The width of the register and the result, in bits: 1 to 128.
    pub width: u8,
    /// The polynomial, without its highest term.
    pub poly: u128,
    /// The register before the first byte.
    pub init: u128,
    /// Whether each byte goes in least significant bit first.
    pub refin: bool,
    /// Whether the register is reflected before the final XOR.
    pub refout: bool,
    /// What the result is combined with by exclusive or.
    pub xorout: u128,
}

/// What is wrong with parameters a caller stated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamsError {
    /// The width is 0 or more than 128.
    Width(u8),
    /// The polynomial has a bit at or above the width, or is even: every
    /// CRC polynomial has its lowest term.
    Poly,
    /// The initial register has a bit at or above the width.
    Init,
    /// The final XOR has a bit at or above the width.
    Xorout,
}

impl core::fmt::Display for ParamsError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ParamsError::Width(w) => {
                write!(f, "a CRC's width is 1 to 128 bits, not {w}")
            }
            ParamsError::Poly => f.write_str(
                "the polynomial must be odd and fit the width, \
                 written without its highest term",
            ),
            ParamsError::Init => {
                f.write_str("the initial value does not fit the width")
            }
            ParamsError::Xorout => {
                f.write_str("the final XOR does not fit the width")
            }
        }
    }
}

/// The mask of the low `width` bits.
///
/// # Arguments
///
/// * `width` - 1 to 128.
///
/// # Returns
///
/// The mask.
const fn mask(width: u8) -> u128 {
    if width >= 128 {
        u128::MAX
    } else {
        (1u128 << width) - 1
    }
}

/// Reflects the low `width` bits of a value.
///
/// # Arguments
///
/// * `value` - The value; bits at or above the width are ignored.
/// * `width` - 1 to 128.
///
/// # Returns
///
/// The bits in the opposite order, in the low `width` bits.
const fn reflect(value: u128, width: u8) -> u128 {
    value.reverse_bits() >> (128 - width as u32)
}

impl Params {
    /// Parameters a caller states, checked.
    ///
    /// # Arguments
    ///
    /// * `width`  - The width in bits, 1 to 128.
    /// * `poly`   - The polynomial, without its highest term.
    /// * `init`   - The register before the first byte.
    /// * `refin`  - Whether bytes go in least significant bit first.
    /// * `refout` - Whether the register is reflected before the XOR.
    /// * `xorout` - What the result is combined with by exclusive or.
    ///
    /// # Returns
    ///
    /// The parameters.
    ///
    /// # Errors
    ///
    /// [`ParamsError`] for a width out of range, or a value that does not
    /// fit it, or an even polynomial.
    pub const fn new(
        width: u8,
        poly: u128,
        init: u128,
        refin: bool,
        refout: bool,
        xorout: u128,
    ) -> Result<Params, ParamsError> {
        if width == 0 || width > 128 {
            return Err(ParamsError::Width(width));
        }
        let m = mask(width);
        if poly & !m != 0 || poly & 1 == 0 {
            return Err(ParamsError::Poly);
        }
        if init & !m != 0 {
            return Err(ParamsError::Init);
        }
        if xorout & !m != 0 {
            return Err(ParamsError::Xorout);
        }
        Ok(Params {
            width,
            poly,
            init,
            refin,
            refout,
            xorout,
        })
    }

    /// How many bytes the CRC takes when written whole.
    ///
    /// # Returns
    ///
    /// The width rounded up to whole bytes.
    #[must_use]
    pub const fn bytes(&self) -> usize {
        (self.width as usize).div_ceil(8)
    }

    /// The CRC of some bytes a bit at a time, straight from the model:
    /// slow, and here to hold [`Crc`]'s table to.
    ///
    /// # Arguments
    ///
    /// * `data` - The bytes.
    ///
    /// # Returns
    ///
    /// The CRC, in the low `width` bits.
    #[must_use]
    pub fn bitwise(&self, data: &[u8]) -> u128 {
        let m = mask(self.width);
        let top = 1u128 << (self.width - 1);
        let mut register = self.init & m;
        for &byte in data {
            for i in 0..8 {
                let bit = if self.refin {
                    (byte >> i) & 1
                } else {
                    (byte >> (7 - i)) & 1
                };
                let feedback = (register & top != 0) ^ (bit != 0);
                register = (register << 1) & m;
                if feedback {
                    register ^= self.poly;
                }
            }
        }
        if self.refout {
            register = reflect(register, self.width);
        }
        (register ^ self.xorout) & m
    }
}

/// An algorithm of the catalogue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Algorithm {
    /// Its name in the catalogue, such as `CRC-16/IBM-3740`.
    pub name: &'static str,
    /// The other names the catalogue gives it, such as
    /// `CRC-16/CCITT-FALSE`.
    pub aliases: &'static [&'static str],
    /// How well the catalogue knows it is right.
    pub class: Class,
    /// Its parameters.
    pub params: Params,
    /// Its CRC of the nine ASCII bytes `123456789`.
    pub check: u128,
    /// The register left after a correct message and its CRC have gone
    /// through it, before the final XOR.
    pub residue: u128,
}

/// How the catalogue knows an algorithm's parameters are right: its own
/// classes, strongest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Class {
    /// A standard or the code of the system that uses it gives it, and
    /// independent sources agree.
    Attested,
    /// Codewords from a real system confirm it, though no standard
    /// gives it whole.
    Confirmed,
    /// A standard or paper gives it, with no real codewords to confirm
    /// it.
    Academic,
    /// Known only from a third party's account.
    ThirdParty,
}

impl Class {
    /// The class as the catalogue spells it.
    ///
    /// # Returns
    ///
    /// `attested`, `confirmed`, `academic` or `third-party`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Class::Attested => "attested",
            Class::Confirmed => "confirmed",
            Class::Academic => "academic",
            Class::ThirdParty => "third-party",
        }
    }
}

/// Whether two names are the same name, as [`find`] compares them: in any
/// case, with every character but a letter or a digit left out.
///
/// # Arguments
///
/// * `a` - One name.
/// * `b` - The other.
///
/// # Returns
///
/// Whether they are the same.
#[must_use]
pub fn same_name(a: &str, b: &str) -> bool {
    let mut a = a
        .bytes()
        .filter(u8::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase());
    let mut b = b
        .bytes()
        .filter(u8::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase());
    loop {
        match (a.next(), b.next()) {
            (None, None) => return true,
            (x, y) if x == y => {}
            _ => return false,
        }
    }
}

/// Finds an algorithm of the catalogue by its name or any of its aliases,
/// as [`same_name`] compares them.
///
/// # Arguments
///
/// * `name` - What was written, such as `CRC-32C` or `crc16_modbus`.
///
/// # Returns
///
/// The algorithm, or `None` where the catalogue has none of that name.
#[must_use]
pub fn find(name: &str) -> Option<&'static Algorithm> {
    CATALOGUE.iter().find(|algorithm| {
        same_name(algorithm.name, name)
            || algorithm.aliases.iter().any(|alias| same_name(alias, name))
    })
}

/// Any checksum this crate computes: a CRC, or a simple checksum.
///
/// What a caller holds when a person names the checksum, and either kind
/// may be named.
// A CRC's table is in the value, 4 KiB, where a simple checksum is a
// pointer: the crate has no allocator to box it with, and a checksum is
// made once, as a program starts, and kept, so its size costs nothing
// later.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Checksum {
    /// A CRC, ready to compute.
    Crc(Crc),
    /// The sum or the exclusive or of the bytes.
    Simple(&'static Simple),
}

impl Checksum {
    /// Finds a checksum by any of its names: a CRC of the catalogue by its
    /// name or an alias, or a simple checksum by its name, compared as
    /// [`same_name`] compares them. No name is both.
    ///
    /// # Arguments
    ///
    /// * `name` - What was written, such as `CRC-16/KERMIT` or `sum8`.
    ///
    /// # Returns
    ///
    /// The checksum, its CRC's table made, or `None` where nothing has that
    /// name.
    #[must_use]
    pub fn named(name: &str) -> Option<Checksum> {
        find(name)
            .map(|algorithm| Checksum::Crc(Crc::new(algorithm.params)))
            .or_else(|| find_simple(name).map(Checksum::Simple))
    }

    /// How many bytes the checksum is written in.
    ///
    /// # Returns
    ///
    /// A CRC's width in bytes, rounded up, or a simple checksum's.
    #[must_use]
    pub fn bytes(&self) -> usize {
        match self {
            Checksum::Crc(crc) => crc.params().bytes(),
            Checksum::Simple(simple) => simple.bytes(),
        }
    }

    /// Computes the checksum of some bytes.
    ///
    /// # Arguments
    ///
    /// * `data` - The bytes.
    ///
    /// # Returns
    ///
    /// The checksum.
    #[must_use]
    pub fn checksum(&self, data: &[u8]) -> u128 {
        match self {
            Checksum::Crc(crc) => crc.checksum(data),
            Checksum::Simple(simple) => simple.checksum(data),
        }
    }
}

/// A CRC ready to compute: its parameters and the table it computes a byte
/// at a time with.
///
/// The register is kept in whichever form makes a byte one step for every
/// width: reflected and in the low bits where bytes go in reflected, and
/// otherwise in the high bits of the `u128`, so that a width of less than
/// eight is no different from any other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crc {
    /// What it computes.
    params: Params,
    /// What each value of the byte the register meets does to it.
    table: [u128; 256],
}

impl Crc {
    /// Builds the table for a CRC.
    ///
    /// # Arguments
    ///
    /// * `params` - The CRC.
    ///
    /// # Returns
    ///
    /// The CRC, ready to compute.
    #[must_use]
    pub const fn new(params: Params) -> Crc {
        let mut table = [0u128; 256];
        let mut i = 0;
        while i < 256 {
            let mut register;
            if params.refin {
                let poly = reflect(params.poly, params.width);
                register = i as u128;
                let mut bit = 0;
                while bit < 8 {
                    register = if register & 1 != 0 {
                        (register >> 1) ^ poly
                    } else {
                        register >> 1
                    };
                    bit += 1;
                }
            } else {
                let poly = params.poly << (128 - params.width as u32);
                register = (i as u128) << 120;
                let mut bit = 0;
                while bit < 8 {
                    register = if register & (1 << 127) != 0 {
                        (register << 1) ^ poly
                    } else {
                        register << 1
                    };
                    bit += 1;
                }
            }
            table[i] = register;
            i += 1;
        }
        Crc { params, table }
    }

    /// The CRC's parameters.
    ///
    /// # Returns
    ///
    /// Them.
    #[must_use]
    pub const fn params(&self) -> &Params {
        &self.params
    }

    /// The CRC of some bytes.
    ///
    /// # Arguments
    ///
    /// * `data` - The bytes.
    ///
    /// # Returns
    ///
    /// The CRC, in the low `width` bits.
    #[must_use]
    pub fn checksum(&self, data: &[u8]) -> u128 {
        let mut digest = self.digest();
        digest.update(data);
        digest.finish()
    }

    /// Takes up a running CRC from the state [`Digest::state`] gave: how a
    /// caller that cannot hold a [`Digest`], which borrows its [`Crc`] --
    /// a C or Python caller, through the bridges -- keeps one between
    /// pieces.
    ///
    /// # Arguments
    ///
    /// * `state` - What [`Digest::state`] gave, for a digest of this CRC.
    ///
    /// # Returns
    ///
    /// The running CRC, as it was.
    #[must_use]
    pub const fn resume(&self, state: u128) -> Digest<'_> {
        Digest {
            crc: self,
            register: state,
        }
    }

    /// Begins a CRC of bytes that arrive in pieces.
    ///
    /// # Returns
    ///
    /// The running CRC, of nothing yet.
    #[must_use]
    pub const fn digest(&self) -> Digest<'_> {
        let init = self.params.init;
        let register = if self.params.refin {
            reflect(init, self.params.width)
        } else {
            init << (128 - self.params.width as u32)
        };
        Digest {
            crc: self,
            register,
        }
    }
}

/// A CRC running over bytes that arrive in pieces.
#[derive(Debug, Clone)]
pub struct Digest<'a> {
    /// The CRC being computed.
    crc: &'a Crc,
    /// The register, in the form [`Crc`] keeps it.
    register: u128,
}

impl Digest<'_> {
    /// Runs more bytes through the CRC.
    ///
    /// # Arguments
    ///
    /// * `data` - The next bytes.
    pub fn update(&mut self, data: &[u8]) {
        let table = &self.crc.table;
        if self.crc.params.refin {
            for &byte in data {
                let index =
                    ((self.register ^ u128::from(byte)) & 0xff) as usize;
                self.register = (self.register >> 8) ^ table[index];
            }
        } else {
            for &byte in data {
                let index = ((self.register >> 120) as u8 ^ byte) as usize;
                self.register = (self.register << 8) ^ table[index];
            }
        }
    }

    /// The running CRC's state, for [`Crc::resume`]: the register, in the
    /// form the CRC keeps it, which means nothing to anything else.
    ///
    /// # Returns
    ///
    /// The state.
    #[must_use]
    pub const fn state(&self) -> u128 {
        self.register
    }

    /// The CRC of every byte so far.
    ///
    /// # Returns
    ///
    /// The CRC, in the low `width` bits.
    #[must_use]
    pub fn finish(&self) -> u128 {
        let p = &self.crc.params;
        let mut value = if p.refin {
            self.register
        } else {
            self.register >> (128 - u32::from(p.width))
        };
        // The register is reflected already where bytes went in reflected,
        // so reflecting out is then what it already is.
        if p.refin != p.refout {
            value = reflect(value, p.width);
        }
        (value ^ p.xorout) & mask(p.width)
    }
}

/// Which byte of a CRC, or of a length, is written first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Order {
    /// The most significant byte first.
    Big,
    /// The least significant byte first.
    Little,
}

/// Writes a value as some number of bytes.
///
/// # Arguments
///
/// * `value` - The value; bits beyond `out`'s length are dropped.
/// * `order` - Which byte goes first.
/// * `out`   - Where it goes, as many bytes as are to be written: at most
///             16.
pub fn put(value: u128, order: Order, out: &mut [u8]) {
    let n = out.len();
    for (i, byte) in out.iter_mut().enumerate() {
        let shift = match order {
            Order::Big => 8 * (n - 1 - i),
            Order::Little => 8 * i,
        };
        // The byte this position holds, and only it: truncating is the
        // point.
        #[allow(clippy::cast_possible_truncation)]
        {
            *byte = (value >> shift) as u8;
        }
    }
}

/// Reads a value written as some number of bytes.
///
/// # Arguments
///
/// * `order` - Which byte went first.
/// * `bytes` - The bytes: at most 16.
///
/// # Returns
///
/// The value.
#[must_use]
pub fn get(order: Order, bytes: &[u8]) -> u128 {
    let n = bytes.len();
    bytes.iter().enumerate().fold(0u128, |value, (i, &byte)| {
        let shift = match order {
            Order::Big => 8 * (n - 1 - i),
            Order::Little => 8 * i,
        };
        value | (u128::from(byte) << shift)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every algorithm's table gives its check value, and agrees with the
    /// model computed a bit at a time over data of every length up to
    /// three bytes past a table's span, in one piece and in several.
    #[test]
    fn every_algorithm_gives_its_check() {
        let data: [u8; 19] = [
            0x00, 0xff, 0x31, 0x80, 0x01, 0x7e, 0xa5, 0x5a, 0x12, 0x34, 0x56,
            0x78, 0x9a, 0xbc, 0xde, 0xf0, 0x0f, 0xe1, 0x3c,
        ];
        for algorithm in CATALOGUE {
            let crc = Crc::new(algorithm.params);
            assert_eq!(
                crc.checksum(b"123456789"),
                algorithm.check,
                "{}",
                algorithm.name
            );
            assert_eq!(
                algorithm.params.bitwise(b"123456789"),
                algorithm.check,
                "{} a bit at a time",
                algorithm.name
            );
            for n in 0..=data.len() {
                let whole = crc.checksum(&data[..n]);
                assert_eq!(whole, algorithm.params.bitwise(&data[..n]));
                let mut pieces = crc.digest();
                for piece in data[..n].chunks(3) {
                    pieces.update(piece);
                }
                assert_eq!(pieces.finish(), whole, "{}", algorithm.name);
            }
        }
    }

    /// The catalogue's parameters are ones [`Params::new`] accepts.
    #[test]
    fn every_algorithm_is_well_formed() {
        for a in CATALOGUE {
            let p = a.params;
            assert_eq!(
                Params::new(
                    p.width, p.poly, p.init, p.refin, p.refout, p.xorout
                ),
                Ok(p),
                "{}",
                a.name
            );
        }
    }

    /// Names and aliases are found in any spelling, and no two of the
    /// catalogue's names are the same name as find compares them, so that
    /// a name finds one algorithm and never another's.
    #[test]
    fn names_are_found_and_unique() {
        assert_eq!(
            find("crc16_ibm_3740").map(|a| a.name),
            Some("CRC-16/IBM-3740")
        );
        assert_eq!(
            find("CRC-16/CCITT-FALSE").map(|a| a.name),
            Some("CRC-16/IBM-3740")
        );
        assert_eq!(find("crc-32c").map(|a| a.name), Some("CRC-32/ISCSI"));
        assert_eq!(find("X-25").map(|a| a.name), Some("CRC-16/IBM-SDLC"));
        assert_eq!(find("CRC-32").map(|a| a.name), Some("CRC-32/ISO-HDLC"));
        assert_eq!(find("CRC-99/NOTHING"), None);
        // In any case at all, name and alias alike.
        assert_eq!(
            find("cRc-16/kErMiT").map(|a| a.name),
            Some("CRC-16/KERMIT")
        );
        assert_eq!(find("crc-16/ccitt").map(|a| a.name), Some("CRC-16/KERMIT"));
        assert_eq!(
            find("XMODEM").map(|a| a.name),
            find("xmodem").map(|a| a.name)
        );
        // The simple checksums' names among them: no name is both.
        let every = || {
            CATALOGUE
                .iter()
                .flat_map(|a| core::iter::once(&a.name).chain(a.aliases))
                .chain(SIMPLE.iter().map(|s| &s.name))
        };
        for (i, one) in every().enumerate() {
            for other in every().skip(i + 1) {
                assert!(!same_name(one, other), "{one} and {other}");
            }
        }
    }

    /// The simple checksums give their check values, found by any spelling
    /// of their names, whole and in pieces, and a name finds either kind.
    #[test]
    fn simple_checksums_give_their_checks() {
        for simple in SIMPLE {
            assert_eq!(simple.checksum(b"123456789"), simple.check);
            let pieces = simple.update(simple.update(0, b"1234"), b"56789");
            assert_eq!(pieces, simple.check, "{}", simple.name);
        }
        assert_eq!(find_simple("sum8").map(|s| s.name), Some("SUM-8"));
        assert_eq!(find_simple("Xor_8").map(|s| s.name), Some("XOR-8"));
        // A sum keeps only its width: 0xff and 0x02 make 0x01 in eight bits.
        assert_eq!(find_simple("SUM-8").unwrap().checksum(&[0xff, 2]), 1);
        assert_eq!(find_simple("SUM-16").unwrap().checksum(&[0xff, 2]), 0x101);
        let sum = Checksum::named("sum-16").unwrap();
        assert_eq!((sum.bytes(), sum.checksum(b"123456789")), (2, 0x1dd));
        let kermit = Checksum::named("crc-16/ccitt").unwrap();
        assert_eq!(kermit.checksum(b"123456789"), 0x2189);
        assert!(Checksum::named("SUM-12").is_none());
    }

    /// Parameters out of range are refused, each with its own reason.
    #[test]
    fn bad_parameters_are_refused() {
        assert_eq!(
            Params::new(0, 1, 0, false, false, 0),
            Err(ParamsError::Width(0))
        );
        assert_eq!(
            Params::new(129, 1, 0, false, false, 0),
            Err(ParamsError::Width(129))
        );
        assert_eq!(
            Params::new(8, 0x107, 0, false, false, 0),
            Err(ParamsError::Poly)
        );
        assert_eq!(
            Params::new(8, 0x06, 0, false, false, 0),
            Err(ParamsError::Poly)
        );
        assert_eq!(
            Params::new(8, 0x07, 0x100, false, false, 0),
            Err(ParamsError::Init)
        );
        assert_eq!(
            Params::new(8, 0x07, 0, false, false, 0x1ff),
            Err(ParamsError::Xorout)
        );
        assert!(Params::new(128, 1, u128::MAX, true, true, 0).is_ok());
    }

    /// A value written in either order reads back.
    #[test]
    fn values_are_written_and_read_in_order() {
        let mut out = [0u8; 3];
        put(0x0012_3456, Order::Big, &mut out);
        assert_eq!(out, [0x12, 0x34, 0x56]);
        assert_eq!(get(Order::Big, &out), 0x12_3456);
        put(0x0012_3456, Order::Little, &mut out);
        assert_eq!(out, [0x56, 0x34, 0x12]);
        assert_eq!(get(Order::Little, &out), 0x12_3456);
    }

    /// A digest's state, taken up again, goes on as the digest would have.
    #[test]
    fn a_digest_resumes_from_its_state() {
        let crc = Crc::new(find("CRC-32C").expect("there").params);
        let mut first = crc.digest();
        first.update(b"1234");
        let mut again = crc.resume(first.state());
        again.update(b"56789");
        assert_eq!(again.finish(), 0xe306_9283);
    }

    /// A CRC can be made at compile time, as flight software keeps one.
    #[test]
    fn a_crc_is_made_at_compile_time() {
        const PARAMS: Params =
            match Params::new(16, 0x1021, 0xffff, false, false, 0) {
                Ok(p) => p,
                Err(_) => panic!("CCSDS"),
            };
        static CCSDS: Crc = Crc::new(PARAMS);
        assert_eq!(CCSDS.checksum(b"123456789"), 0x29b1);
    }
}
