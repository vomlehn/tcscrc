//! tcscrc for C and C++: the catalogue, and any CRC computed, behind one
//! header, `include/tcscrc-c.h`.
//!
//! The header is written by hand, and `tests/c_and_cpp.rs` holds it to
//! this file by compiling a program against it with gcc and with g++ and
//! running both. Everything here is a thin layer over [`tcscrc`], which is
//! where every rule is; what is here is only how C passes and is given
//! what tcscrc takes and gives.
//!
//! A 128-bit value is a [`tcscrc_u128`], two 64-bit halves, since C has no
//! 128-bit integer every compiler agrees on. A failure is a
//! [`tcscrc_status`]; a function that can fail returns one, and gives its
//! value through a pointer.
//!
//! # Threads
//!
//! Every function may be called from any number of threads at once. A
//! [`tcscrc_crc`] changes after it is made by nothing, so one may be used
//! by any number of threads at once; a [`tcscrc_digest`] is changed by
//! each update, so one is used by one thread at a time.
//!
//! # Allocation
//!
//! [`tcscrc_crc_new`] allocates the CRC's table, and [`tcscrc_crc_free`]
//! frees it: a program makes its CRCs as it starts. Nothing else
//! allocates.

// A C interface takes and gives raw pointers, and names its types as C
// does.
#![allow(non_camel_case_types, clippy::missing_safety_doc)]

mod names;

use core::ffi::{c_char, CStr};

use tcscrc::{
    Algorithm, Class, Combine, Crc, Order, Params, ParamsError, Simple,
    CATALOGUE, SIMPLE,
};

/// A value of up to 128 bits, as two halves.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct tcscrc_u128 {
    /// The more significant 64 bits.
    pub hi: u64,
    /// The less significant 64 bits.
    pub lo: u64,
}

impl From<u128> for tcscrc_u128 {
    fn from(value: u128) -> tcscrc_u128 {
        tcscrc_u128 {
            hi: (value >> 64) as u64,
            // The low half, and only it.
            #[allow(clippy::cast_possible_truncation)]
            lo: value as u64,
        }
    }
}

impl From<tcscrc_u128> for u128 {
    fn from(value: tcscrc_u128) -> u128 {
        (u128::from(value.hi) << 64) | u128::from(value.lo)
    }
}

/// What a call did.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum tcscrc_status {
    /// It did what was asked.
    TCSCRC_OK = 0,
    /// A pointer that must point at something was null.
    TCSCRC_NULL = 1,
    /// A width was 0 or more than 128.
    TCSCRC_BAD_WIDTH = 2,
    /// A polynomial was even, or did not fit its width.
    TCSCRC_BAD_POLY = 3,
    /// An initial value did not fit its width.
    TCSCRC_BAD_INIT = 4,
    /// A final XOR did not fit its width.
    TCSCRC_BAD_XOROUT = 5,
    /// More than 16 bytes were asked to hold a value.
    TCSCRC_TOO_LONG = 6,
}

/// How well the catalogue knows an algorithm is right: see
/// [`tcscrc::Class`].
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum tcscrc_class {
    /// A standard or the code of its system gives it, and sources agree.
    TCSCRC_CLASS_ATTESTED = 0,
    /// Codewords from a real system confirm it.
    TCSCRC_CLASS_CONFIRMED = 1,
    /// A standard or paper gives it, with nothing to confirm it.
    TCSCRC_CLASS_ACADEMIC = 2,
    /// Known only from a third party's account.
    TCSCRC_CLASS_THIRD_PARTY = 3,
}

/// How a simple checksum combines the bytes: see [`tcscrc::Combine`].
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum tcscrc_combine {
    /// Adds them, keeping the low bits of the sum.
    TCSCRC_SUM = 0,
    /// Combines them by exclusive or.
    TCSCRC_XOR = 1,
}

/// Which byte of a value goes first.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum tcscrc_order {
    /// The most significant byte first.
    TCSCRC_BIG = 0,
    /// The least significant byte first.
    TCSCRC_LITTLE = 1,
}

/// The parameters of a CRC: see [`tcscrc::Params`].
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct tcscrc_params {
    /// The width in bits, 1 to 128.
    pub width: u8,
    /// Whether bytes go in least significant bit first.
    pub refin: bool,
    /// Whether the register is reflected before the final XOR.
    pub refout: bool,
    /// The polynomial, without its highest term.
    pub poly: tcscrc_u128,
    /// The register before the first byte.
    pub init: tcscrc_u128,
    /// What the result is combined with by exclusive or.
    pub xorout: tcscrc_u128,
}

/// An algorithm of the catalogue, which C sees only through a pointer.
#[derive(Clone, Copy)]
pub struct tcscrc_algorithm {
    /// Which, by its place in the catalogue.
    index: usize,
}

/// The algorithms, as C is handed them: one for each of the catalogue's,
/// at the same place.
static ALGORITHMS: [tcscrc_algorithm; names::NAMES.len()] = {
    let mut all = [tcscrc_algorithm { index: 0 }; names::NAMES.len()];
    let mut i = 0;
    while i < all.len() {
        all[i].index = i;
        i += 1;
    }
    all
};

/// A simple checksum, which C sees only through a pointer.
#[derive(Clone, Copy)]
pub struct tcscrc_simple {
    /// Which, by its place in [`SIMPLE`].
    index: usize,
}

/// The simple checksums, as C is handed them, at the places of
/// [`SIMPLE`]'s, with their names as C strings, which a test holds to
/// tcscrc's.
static SIMPLES: [(tcscrc_simple, &CStr); 4] = [
    (tcscrc_simple { index: 0 }, c"SUM-8"),
    (tcscrc_simple { index: 1 }, c"SUM-16"),
    (tcscrc_simple { index: 2 }, c"SUM-32"),
    (tcscrc_simple { index: 3 }, c"XOR-8"),
];

/// The simple checksum a pointer C holds is.
///
/// # Arguments
///
/// * `simple` - What the library gave, or null.
///
/// # Returns
///
/// The checksum, or `None` for null.
fn simple_of(simple: *const tcscrc_simple) -> Option<&'static Simple> {
    // SAFETY: the library gives only pointers into SIMPLES, which lives as
    // long as the program, and C is told to pass back only those.
    let index = unsafe { simple.as_ref() }?.index;
    SIMPLE.get(index)
}

/// How many simple checksums there are.
///
/// # Returns
///
/// The number.
#[no_mangle]
pub extern "C" fn tcscrc_simple_len() -> usize {
    SIMPLES.len()
}

/// A simple checksum, by its place.
///
/// # Arguments
///
/// * `index` - Its place, from 0.
///
/// # Returns
///
/// The checksum, or null past the last.
#[no_mangle]
pub extern "C" fn tcscrc_simple_at(index: usize) -> *const tcscrc_simple {
    SIMPLES
        .get(index)
        .map_or(core::ptr::null(), |(simple, _)| core::ptr::from_ref(simple))
}

/// Finds a simple checksum by its name, in any case, with or without its
/// punctuation.
///
/// # Arguments
///
/// * `name` - The name, a C string.
///
/// # Returns
///
/// The checksum, or null where there is none of that name, or `name` is
/// null or not UTF-8.
#[no_mangle]
pub unsafe extern "C" fn tcscrc_find_simple(
    name: *const c_char,
) -> *const tcscrc_simple {
    if name.is_null() {
        return core::ptr::null();
    }
    // SAFETY: the caller gives a C string, as the header says.
    let Ok(name) = unsafe { CStr::from_ptr(name) }.to_str() else {
        return core::ptr::null();
    };
    tcscrc::find_simple(name)
        .and_then(|found| SIMPLE.iter().position(|s| core::ptr::eq(s, found)))
        .map_or(core::ptr::null(), |i| tcscrc_simple_at(i))
}

/// A simple checksum's name.
///
/// # Arguments
///
/// * `simple` - The checksum.
///
/// # Returns
///
/// The name, a C string the library keeps; null for a null checksum.
#[no_mangle]
pub unsafe extern "C" fn tcscrc_simple_name(
    simple: *const tcscrc_simple,
) -> *const c_char {
    // SAFETY: as simple_of says.
    unsafe { simple.as_ref() }
        .and_then(|s| SIMPLES.get(s.index))
        .map_or(core::ptr::null(), |(_, name)| name.as_ptr())
}

/// How a simple checksum combines the bytes.
///
/// # Arguments
///
/// * `simple` - The checksum.
///
/// # Returns
///
/// `TCSCRC_SUM` or `TCSCRC_XOR`; `TCSCRC_SUM` for a null checksum.
#[no_mangle]
pub unsafe extern "C" fn tcscrc_simple_combine(
    simple: *const tcscrc_simple,
) -> tcscrc_combine {
    match simple_of(simple).map(|s| s.combine) {
        Some(Combine::Xor) => tcscrc_combine::TCSCRC_XOR,
        _ => tcscrc_combine::TCSCRC_SUM,
    }
}

/// How many bits a simple checksum keeps.
///
/// # Arguments
///
/// * `simple` - The checksum.
///
/// # Returns
///
/// 8, 16 or 32; 0 for a null checksum.
#[no_mangle]
pub unsafe extern "C" fn tcscrc_simple_width(
    simple: *const tcscrc_simple,
) -> u8 {
    simple_of(simple).map_or(0, |s| s.width)
}

/// Goes on computing a simple checksum of bytes that arrive in pieces, or
/// computes it of the first.
///
/// # Arguments
///
/// * `simple` - The checksum.
/// * `so_far` - The checksum of the pieces before; 0 for the first.
/// * `data`   - The next piece; may be null where `len` is 0.
/// * `len`    - How many bytes.
/// * `out`    - Where the checksum of every piece so far goes.
///
/// # Returns
///
/// `TCSCRC_OK`, or `TCSCRC_NULL`.
#[no_mangle]
pub unsafe extern "C" fn tcscrc_simple_update(
    simple: *const tcscrc_simple,
    so_far: tcscrc_u128,
    data: *const u8,
    len: usize,
    out: *mut tcscrc_u128,
) -> tcscrc_status {
    // SAFETY: each is null or the caller's, as the header says.
    let (Some(simple), Some(data), Some(out)) =
        (simple_of(simple), unsafe { bytes(data, len) }, unsafe {
            out.as_mut()
        })
    else {
        return tcscrc_status::TCSCRC_NULL;
    };
    *out = simple.update(so_far.into(), data).into();
    tcscrc_status::TCSCRC_OK
}

/// A CRC ready to compute, which C sees only through a pointer.
pub struct tcscrc_crc {
    /// The CRC.
    crc: Crc,
}

/// A CRC running over bytes that arrive in pieces, kept by the caller.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct tcscrc_digest {
    /// The CRC it computes.
    pub crc: *const tcscrc_crc,
    /// Its state, which means nothing outside the library.
    pub state: tcscrc_u128,
}

impl tcscrc_params {
    /// These parameters, checked, as tcscrc holds them.
    ///
    /// # Returns
    ///
    /// The parameters.
    ///
    /// # Errors
    ///
    /// The status of what is wrong with them.
    fn checked(&self) -> Result<Params, tcscrc_status> {
        Params::new(
            self.width,
            self.poly.into(),
            self.init.into(),
            self.refin,
            self.refout,
            self.xorout.into(),
        )
        .map_err(|why| match why {
            ParamsError::Width(_) => tcscrc_status::TCSCRC_BAD_WIDTH,
            ParamsError::Poly => tcscrc_status::TCSCRC_BAD_POLY,
            ParamsError::Init => tcscrc_status::TCSCRC_BAD_INIT,
            ParamsError::Xorout => tcscrc_status::TCSCRC_BAD_XOROUT,
        })
    }
}

impl From<Params> for tcscrc_params {
    fn from(p: Params) -> tcscrc_params {
        tcscrc_params {
            width: p.width,
            refin: p.refin,
            refout: p.refout,
            poly: p.poly.into(),
            init: p.init.into(),
            xorout: p.xorout.into(),
        }
    }
}

/// The algorithm a pointer C holds is.
///
/// # Arguments
///
/// * `algorithm` - What the library gave, or null.
///
/// # Returns
///
/// The algorithm, or `None` for null.
fn algorithm_of(
    algorithm: *const tcscrc_algorithm,
) -> Option<&'static Algorithm> {
    // SAFETY: the library gives only pointers into ALGORITHMS, which lives
    // as long as the program, and C is told to pass back only those.
    let index = unsafe { algorithm.as_ref() }?.index;
    CATALOGUE.get(index)
}

/// How many algorithms the catalogue has.
///
/// # Returns
///
/// The number.
#[no_mangle]
pub extern "C" fn tcscrc_catalogue_len() -> usize {
    CATALOGUE.len()
}

/// An algorithm of the catalogue, by its place.
///
/// # Arguments
///
/// * `index` - Its place, from 0.
///
/// # Returns
///
/// The algorithm, or null past the last.
#[no_mangle]
pub extern "C" fn tcscrc_catalogue_at(index: usize) -> *const tcscrc_algorithm {
    ALGORITHMS
        .get(index)
        .map_or(core::ptr::null(), core::ptr::from_ref)
}

/// Finds an algorithm by its name or an alias, in any case, with or
/// without its punctuation.
///
/// # Arguments
///
/// * `name` - The name, a C string.
///
/// # Returns
///
/// The algorithm, or null where there is none of that name, or `name` is
/// null or not UTF-8.
#[no_mangle]
pub unsafe extern "C" fn tcscrc_find(
    name: *const c_char,
) -> *const tcscrc_algorithm {
    if name.is_null() {
        return core::ptr::null();
    }
    // SAFETY: the caller gives a C string, as the header says.
    let Ok(name) = unsafe { CStr::from_ptr(name) }.to_str() else {
        return core::ptr::null();
    };
    tcscrc::find(name)
        .and_then(|found| {
            CATALOGUE.iter().position(|a| core::ptr::eq(a, found))
        })
        .map_or(core::ptr::null(), |i| core::ptr::from_ref(&ALGORITHMS[i]))
}

/// An algorithm's name in the catalogue.
///
/// # Arguments
///
/// * `algorithm` - The algorithm.
///
/// # Returns
///
/// The name, a C string the library keeps; null for a null algorithm.
#[no_mangle]
pub unsafe extern "C" fn tcscrc_algorithm_name(
    algorithm: *const tcscrc_algorithm,
) -> *const c_char {
    algorithm_of(algorithm).map_or(core::ptr::null(), |_| {
        // SAFETY: algorithm_of found it, so it is one of ALGORITHMS.
        names::NAMES[unsafe { &*algorithm }.index].as_ptr()
    })
}

/// How many aliases an algorithm has.
///
/// # Arguments
///
/// * `algorithm` - The algorithm.
///
/// # Returns
///
/// The number; 0 for a null algorithm.
#[no_mangle]
pub unsafe extern "C" fn tcscrc_algorithm_alias_count(
    algorithm: *const tcscrc_algorithm,
) -> usize {
    algorithm_of(algorithm).map_or(0, |a| a.aliases.len())
}

/// One of an algorithm's aliases.
///
/// # Arguments
///
/// * `algorithm` - The algorithm.
/// * `index`     - Which alias, from 0.
///
/// # Returns
///
/// The alias, a C string the library keeps; null past the last, or for a
/// null algorithm.
#[no_mangle]
pub unsafe extern "C" fn tcscrc_algorithm_alias(
    algorithm: *const tcscrc_algorithm,
    index: usize,
) -> *const c_char {
    if algorithm_of(algorithm).is_none() {
        return core::ptr::null();
    }
    // SAFETY: algorithm_of found it, so it is one of ALGORITHMS.
    let at = unsafe { &*algorithm }.index;
    names::ALIASES[at]
        .get(index)
        .map_or(core::ptr::null(), |alias| alias.as_ptr())
}

/// How well the catalogue knows an algorithm is right.
///
/// # Arguments
///
/// * `algorithm` - The algorithm.
///
/// # Returns
///
/// Its class; `TCSCRC_CLASS_THIRD_PARTY`, the weakest, for a null one.
#[no_mangle]
pub unsafe extern "C" fn tcscrc_algorithm_class(
    algorithm: *const tcscrc_algorithm,
) -> tcscrc_class {
    match algorithm_of(algorithm).map(|a| a.class) {
        Some(Class::Attested) => tcscrc_class::TCSCRC_CLASS_ATTESTED,
        Some(Class::Confirmed) => tcscrc_class::TCSCRC_CLASS_CONFIRMED,
        Some(Class::Academic) => tcscrc_class::TCSCRC_CLASS_ACADEMIC,
        Some(Class::ThirdParty) | None => {
            tcscrc_class::TCSCRC_CLASS_THIRD_PARTY
        }
    }
}

/// An algorithm's parameters, check value and residue.
///
/// # Arguments
///
/// * `algorithm` - The algorithm.
/// * `params`    - Where its parameters go, or null.
/// * `check`     - Where its CRC of `123456789` goes, or null.
/// * `residue`   - Where its residue goes, or null.
///
/// # Returns
///
/// `TCSCRC_OK`, or `TCSCRC_NULL` for a null algorithm.
#[no_mangle]
pub unsafe extern "C" fn tcscrc_algorithm_params(
    algorithm: *const tcscrc_algorithm,
    params: *mut tcscrc_params,
    check: *mut tcscrc_u128,
    residue: *mut tcscrc_u128,
) -> tcscrc_status {
    let Some(a) = algorithm_of(algorithm) else {
        return tcscrc_status::TCSCRC_NULL;
    };
    // SAFETY: each is null or where the caller wants the value.
    unsafe {
        if let Some(out) = params.as_mut() {
            *out = a.params.into();
        }
        if let Some(out) = check.as_mut() {
            *out = a.check.into();
        }
        if let Some(out) = residue.as_mut() {
            *out = a.residue.into();
        }
    }
    tcscrc_status::TCSCRC_OK
}

/// Says what a status means, in words.
///
/// # Arguments
///
/// * `status` - The status.
///
/// # Returns
///
/// A C string the library keeps.
#[no_mangle]
pub extern "C" fn tcscrc_status_message(
    status: tcscrc_status,
) -> *const c_char {
    let said: &'static CStr = match status {
        tcscrc_status::TCSCRC_OK => c"no error",
        tcscrc_status::TCSCRC_NULL => c"a pointer that must not be null was",
        tcscrc_status::TCSCRC_BAD_WIDTH => c"a CRC's width is 1 to 128 bits",
        tcscrc_status::TCSCRC_BAD_POLY => {
            c"the polynomial must be odd and \
              fit the width, written without its highest term"
        }
        tcscrc_status::TCSCRC_BAD_INIT => {
            c"the initial value does not fit the width"
        }
        tcscrc_status::TCSCRC_BAD_XOROUT => {
            c"the final XOR does not fit the width"
        }
        tcscrc_status::TCSCRC_TOO_LONG => c"a value is at most 16 bytes",
    };
    said.as_ptr()
}

/// Checks parameters a caller states.
///
/// # Arguments
///
/// * `params` - The parameters.
///
/// # Returns
///
/// `TCSCRC_OK`, or what is wrong with them.
#[no_mangle]
pub unsafe extern "C" fn tcscrc_params_check(
    params: *const tcscrc_params,
) -> tcscrc_status {
    // SAFETY: null or the caller's parameters.
    match unsafe { params.as_ref() } {
        None => tcscrc_status::TCSCRC_NULL,
        Some(p) => p.checked().err().unwrap_or(tcscrc_status::TCSCRC_OK),
    }
}

/// Makes a CRC ready to compute, allocating its table: done as a program
/// starts.
///
/// # Arguments
///
/// * `params` - Its parameters.
/// * `out`    - Where the CRC goes; null on failure.
///
/// # Returns
///
/// `TCSCRC_OK`, or what is wrong.
#[no_mangle]
pub unsafe extern "C" fn tcscrc_crc_new(
    params: *const tcscrc_params,
    out: *mut *mut tcscrc_crc,
) -> tcscrc_status {
    // SAFETY: each is null or the caller's.
    let (Some(params), Some(out)) =
        (unsafe { params.as_ref() }, unsafe { out.as_mut() })
    else {
        return tcscrc_status::TCSCRC_NULL;
    };
    *out = core::ptr::null_mut();
    match params.checked() {
        Ok(p) => {
            // The one allocation, made as the program starts: see the
            // module's documentation.
            *out = Box::into_raw(Box::new(tcscrc_crc { crc: Crc::new(p) }));
            tcscrc_status::TCSCRC_OK
        }
        Err(status) => status,
    }
}

/// Frees a CRC [`tcscrc_crc_new`] made. Null does nothing.
///
/// # Arguments
///
/// * `crc` - The CRC, which is not used again.
#[no_mangle]
pub unsafe extern "C" fn tcscrc_crc_free(crc: *mut tcscrc_crc) {
    if !crc.is_null() {
        // SAFETY: made by tcscrc_crc_new, and freed once, as C is told.
        drop(unsafe { Box::from_raw(crc) });
    }
}

/// How many bytes a CRC takes when written whole.
///
/// # Arguments
///
/// * `crc` - The CRC.
///
/// # Returns
///
/// Its width rounded up to whole bytes; 0 for a null CRC.
#[no_mangle]
pub unsafe extern "C" fn tcscrc_crc_bytes(crc: *const tcscrc_crc) -> usize {
    // SAFETY: null or one tcscrc_crc_new made.
    unsafe { crc.as_ref() }.map_or(0, |c| c.crc.params().bytes())
}

/// The bytes a caller passed, as a slice.
///
/// # Arguments
///
/// * `data` - The first byte, or null where `len` is 0.
/// * `len`  - How many.
///
/// # Returns
///
/// The bytes, or `None` for null with a length.
unsafe fn bytes<'a>(data: *const u8, len: usize) -> Option<&'a [u8]> {
    if len == 0 {
        return Some(&[]);
    }
    if data.is_null() {
        return None;
    }
    // SAFETY: the caller gives len bytes at data, as the header says.
    Some(unsafe { core::slice::from_raw_parts(data, len) })
}

/// The CRC of some bytes.
///
/// # Arguments
///
/// * `crc`  - The CRC.
/// * `data` - The bytes; may be null where `len` is 0.
/// * `len`  - How many.
/// * `out`  - Where the CRC goes.
///
/// # Returns
///
/// `TCSCRC_OK`, or `TCSCRC_NULL`.
#[no_mangle]
pub unsafe extern "C" fn tcscrc_checksum(
    crc: *const tcscrc_crc,
    data: *const u8,
    len: usize,
    out: *mut tcscrc_u128,
) -> tcscrc_status {
    // SAFETY: each is null or the caller's, as the header says.
    let (Some(crc), Some(data), Some(out)) = (
        unsafe { crc.as_ref() },
        unsafe { bytes(data, len) },
        unsafe { out.as_mut() },
    ) else {
        return tcscrc_status::TCSCRC_NULL;
    };
    *out = crc.crc.checksum(data).into();
    tcscrc_status::TCSCRC_OK
}

/// Begins a CRC of bytes that arrive in pieces.
///
/// # Arguments
///
/// * `crc`    - The CRC, which must outlive the digest.
/// * `digest` - The digest, the caller's, begun.
///
/// # Returns
///
/// `TCSCRC_OK`, or `TCSCRC_NULL`.
#[no_mangle]
pub unsafe extern "C" fn tcscrc_digest_begin(
    crc: *const tcscrc_crc,
    digest: *mut tcscrc_digest,
) -> tcscrc_status {
    // SAFETY: each is null or the caller's.
    let (Some(c), Some(digest)) =
        (unsafe { crc.as_ref() }, unsafe { digest.as_mut() })
    else {
        return tcscrc_status::TCSCRC_NULL;
    };
    *digest = tcscrc_digest {
        crc,
        state: c.crc.digest().state().into(),
    };
    tcscrc_status::TCSCRC_OK
}

/// Runs more bytes through a digest.
///
/// # Arguments
///
/// * `digest` - The digest.
/// * `data`   - The bytes; may be null where `len` is 0.
/// * `len`    - How many.
///
/// # Returns
///
/// `TCSCRC_OK`, or `TCSCRC_NULL`.
#[no_mangle]
pub unsafe extern "C" fn tcscrc_digest_update(
    digest: *mut tcscrc_digest,
    data: *const u8,
    len: usize,
) -> tcscrc_status {
    // SAFETY: each is null or the caller's; a digest's CRC is one
    // tcscrc_digest_begin was given, which outlives it.
    let (Some(digest), Some(data)) =
        (unsafe { digest.as_mut() }, unsafe { bytes(data, len) })
    else {
        return tcscrc_status::TCSCRC_NULL;
    };
    let Some(c) = (unsafe { digest.crc.as_ref() }) else {
        return tcscrc_status::TCSCRC_NULL;
    };
    let mut running = c.crc.resume(digest.state.into());
    running.update(data);
    digest.state = running.state().into();
    tcscrc_status::TCSCRC_OK
}

/// The CRC of every byte a digest has had.
///
/// # Arguments
///
/// * `digest` - The digest, which may go on after.
/// * `out`    - Where the CRC goes.
///
/// # Returns
///
/// `TCSCRC_OK`, or `TCSCRC_NULL`.
#[no_mangle]
pub unsafe extern "C" fn tcscrc_digest_finish(
    digest: *const tcscrc_digest,
    out: *mut tcscrc_u128,
) -> tcscrc_status {
    // SAFETY: each is null or the caller's.
    let (Some(digest), Some(out)) =
        (unsafe { digest.as_ref() }, unsafe { out.as_mut() })
    else {
        return tcscrc_status::TCSCRC_NULL;
    };
    let Some(c) = (unsafe { digest.crc.as_ref() }) else {
        return tcscrc_status::TCSCRC_NULL;
    };
    *out = c.crc.resume(digest.state.into()).finish().into();
    tcscrc_status::TCSCRC_OK
}

/// The order tcscrc takes for the order C names.
///
/// # Arguments
///
/// * `order` - C's.
///
/// # Returns
///
/// tcscrc's.
fn order_of(order: tcscrc_order) -> Order {
    match order {
        tcscrc_order::TCSCRC_BIG => Order::Big,
        tcscrc_order::TCSCRC_LITTLE => Order::Little,
    }
}

/// Writes a value as some number of bytes.
///
/// # Arguments
///
/// * `value` - The value; bits beyond `len` bytes are dropped.
/// * `order` - Which byte goes first.
/// * `out`   - Where it goes.
/// * `len`   - How many bytes: at most 16.
///
/// # Returns
///
/// `TCSCRC_OK`, `TCSCRC_NULL` or `TCSCRC_TOO_LONG`.
#[no_mangle]
pub unsafe extern "C" fn tcscrc_put(
    value: tcscrc_u128,
    order: tcscrc_order,
    out: *mut u8,
    len: usize,
) -> tcscrc_status {
    if len > 16 {
        return tcscrc_status::TCSCRC_TOO_LONG;
    }
    if len == 0 {
        return tcscrc_status::TCSCRC_OK;
    }
    if out.is_null() {
        return tcscrc_status::TCSCRC_NULL;
    }
    // SAFETY: the caller gives len bytes at out.
    let out = unsafe { core::slice::from_raw_parts_mut(out, len) };
    tcscrc::put(value.into(), order_of(order), out);
    tcscrc_status::TCSCRC_OK
}

/// Reads a value written as some number of bytes.
///
/// # Arguments
///
/// * `order` - Which byte went first.
/// * `data`  - The bytes.
/// * `len`   - How many: at most 16.
/// * `out`   - Where the value goes.
///
/// # Returns
///
/// `TCSCRC_OK`, `TCSCRC_NULL` or `TCSCRC_TOO_LONG`.
#[no_mangle]
pub unsafe extern "C" fn tcscrc_get(
    order: tcscrc_order,
    data: *const u8,
    len: usize,
    out: *mut tcscrc_u128,
) -> tcscrc_status {
    if len > 16 {
        return tcscrc_status::TCSCRC_TOO_LONG;
    }
    // SAFETY: each is null or the caller's.
    let (Some(data), Some(out)) =
        (unsafe { bytes(data, len) }, unsafe { out.as_mut() })
    else {
        return tcscrc_status::TCSCRC_NULL;
    };
    *out = tcscrc::get(order_of(order), data).into();
    tcscrc_status::TCSCRC_OK
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The simple checksums as C has them are tcscrc's, in its order.
    #[test]
    fn the_simple_names_are_tcscrcs() {
        assert_eq!(SIMPLES.len(), SIMPLE.len());
        for (i, ((simple, name), real)) in
            SIMPLES.iter().zip(SIMPLE).enumerate()
        {
            assert_eq!(simple.index, i);
            assert_eq!(name.to_str(), Ok(real.name));
        }
    }

    /// The C names are tcscrc's, in the same order, aliases and all.
    #[test]
    fn the_names_are_tcscrcs() {
        assert_eq!(names::NAMES.len(), CATALOGUE.len());
        for (i, a) in CATALOGUE.iter().enumerate() {
            assert_eq!(names::NAMES[i].to_str(), Ok(a.name));
            let aliases: Vec<&str> = names::ALIASES[i]
                .iter()
                .map(|c| c.to_str().expect("UTF-8"))
                .collect();
            assert_eq!(aliases, a.aliases, "{}", a.name);
        }
    }

    /// A value goes through its two halves and back.
    #[test]
    fn a_value_goes_through_its_halves() {
        let v = 0x0123_4567_89ab_cdef_fedc_ba98_7654_3210_u128;
        let halves = tcscrc_u128::from(v);
        assert_eq!(halves.hi, 0x0123_4567_89ab_cdef);
        assert_eq!(u128::from(halves), v);
    }
}
