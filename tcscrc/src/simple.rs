//! The simple checksums: the sum of the bytes, and their exclusive or.
//!
//! Older devices and protocols check a frame with no CRC at all, only the
//! sum of its bytes, cut to a width, or the exclusive or of them all (which
//! some call a longitudinal redundancy check). Neither finds what a CRC
//! finds -- two bytes swapped give the same sum -- but a device that sends
//! one has to be checked by it, so they are named here as the CRCs are, and
//! found by [`crate::Checksum::named`] beside them.

use crate::same_name;

/// How a simple checksum combines the bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Combine {
    /// Adds them, keeping the low bits of the sum.
    Sum,
    /// Combines them by exclusive or.
    Xor,
}

/// A simple checksum, named.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Simple {
    /// Its name, which [`find_simple`] finds it by.
    pub name: &'static str,
    /// How it combines the bytes.
    pub combine: Combine,
    /// How many bits of the result are kept: 8, 16 or 32.
    pub width: u8,
    /// What it gives for the nine ASCII bytes `123456789`, as a CRC's check
    /// value is.
    pub check: u128,
}

/// Every simple checksum, by name.
pub static SIMPLE: &[Simple] = &[
    Simple {
        name: "SUM-8",
        combine: Combine::Sum,
        width: 8,
        check: 0xdd,
    },
    Simple {
        name: "SUM-16",
        combine: Combine::Sum,
        width: 16,
        check: 0x01dd,
    },
    Simple {
        name: "SUM-32",
        combine: Combine::Sum,
        width: 32,
        check: 0x0000_01dd,
    },
    Simple {
        name: "XOR-8",
        combine: Combine::Xor,
        width: 8,
        check: 0x31,
    },
];

impl Simple {
    /// How many bytes the result is written in.
    ///
    /// # Returns
    ///
    /// The width in bytes.
    #[must_use]
    pub const fn bytes(&self) -> usize {
        self.width as usize / 8
    }

    /// Computes the checksum of some bytes.
    ///
    /// # Arguments
    ///
    /// * `data` - The bytes.
    ///
    /// # Returns
    ///
    /// The checksum, in the low `width` bits.
    #[must_use]
    pub fn checksum(&self, data: &[u8]) -> u128 {
        self.update(0, data)
    }

    /// Goes on computing the checksum of bytes that arrive in pieces.
    ///
    /// # Arguments
    ///
    /// * `so_far` - The checksum of the pieces before, 0 for the first.
    /// * `data`   - The next piece.
    ///
    /// # Returns
    ///
    /// The checksum of every piece so far, in the low `width` bits.
    #[must_use]
    pub fn update(&self, so_far: u128, data: &[u8]) -> u128 {
        let mask = (1u128 << self.width) - 1;
        let value = match self.combine {
            Combine::Sum => data.iter().fold(so_far, |sum, &byte| {
                sum.wrapping_add(u128::from(byte)) & mask
            }),
            Combine::Xor => {
                data.iter().fold(so_far, |x, &byte| x ^ u128::from(byte))
            }
        };
        value & mask
    }
}

/// Finds a simple checksum by its name, as [`same_name`] compares names:
/// `SUM-8`, `sum8`, `xor_8`.
///
/// # Arguments
///
/// * `name` - What was written.
///
/// # Returns
///
/// The checksum, or `None` where there is none of that name.
#[must_use]
pub fn find_simple(name: &str) -> Option<&'static Simple> {
    SIMPLE.iter().find(|simple| same_name(simple.name, name))
}
