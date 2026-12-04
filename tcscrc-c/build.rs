//! Gives `libtcscrc-c.so` its soname, `libtcscrc-c.so.<ABI>`.
//!
//! A shared library without one is linked into a program by whatever name
//! it was found under, so a program built against `libtcscrc-c.so` would
//! ask for `libtcscrc-c.so` at run time -- the development symlink, which
//! points at whichever library was installed last. With the soname, a
//! program asks for the ABI it was built against, and is refused by the
//! loader, rather than misbehaving, on a machine that has only an
//! incompatible one.
//!
//! The ABI version is `abi-version`, a whole number on one line, kept apart
//! from the crate's version because it changes for another reason: it goes
//! up by one when, and only when, a program built against the old
//! `tcscrc-c.h` would no longer work with the new library -- a function's
//! signature or behaviour changing incompatibly, a function removed, or a
//! struct or enum in `tcscrc-c.h` changing its layout or its values. Adding
//! a function leaves it alone. The Makefile reads the same file for the
//! names it installs the library under, so the two cannot disagree.
//!
//! Only ELF platforms have sonames, so nothing is said to the linker
//! elsewhere; the file is still read, so that a bad one fails every build.

/// Reads the ABI version and gives the cdylib its soname.
///
/// # Panics
///
/// If `abi-version` cannot be read or does not hold a whole number.
fn main() {
    println!("cargo:rerun-if-changed=abi-version");
    let said = std::fs::read_to_string("abi-version")
        .expect("tcscrc-c/abi-version, the library's ABI version, is readable");
    let abi: u32 = said.trim().parse().unwrap_or_else(|_| {
        panic!(
            "tcscrc-c/abi-version holds {:?}: it must be one whole number, \
             the library's ABI version",
            said.trim()
        )
    });
    let family = std::env::var("CARGO_CFG_TARGET_FAMILY").unwrap_or_default();
    let vendor = std::env::var("CARGO_CFG_TARGET_VENDOR").unwrap_or_default();
    if !family.split(',').any(|f| f == "unix") || vendor == "apple" {
        return;
    }
    println!("cargo:rustc-cdylib-link-arg=-Wl,-soname,libtcscrc-c.so.{abi}");
}
