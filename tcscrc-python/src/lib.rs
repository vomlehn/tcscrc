//! `tcscrc._native`: tcscrc for Python.
//!
//! The `tcscrc` package is this module and a docstring. Every rule is the
//! crate's; what is here turns Python's values into the crate's and back:
//! integers of any size, bytes and anything else with the buffer protocol,
//! and the crate's errors as Python's exceptions.
//!
//! Every class may be shared between threads: a `Crc` never changes once
//! made, and a `Digest` is guarded by `PyO3`'s borrow checking, so that two
//! threads updating one at once get an error rather than a wrong CRC.

#![forbid(unsafe_code)]

use pyo3::create_exception;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::pybacked::PyBackedBytes;
use pyo3::types::PyBytes;

create_exception!(
    _native,
    ParamsError,
    PyValueError,
    "Parameters that describe no CRC: a width out of 1 to 128, or a \
     polynomial, initial value or final XOR that does not fit it."
);

/// The bytes a caller passed: `bytes` and `bytearray` as they are, and
/// anything else with the buffer protocol, a `memoryview` among them,
/// copied into `bytes` first. The copy is Python's: the stable ABI of
/// Python 3.10, which this is built for, has no buffer protocol.
///
/// # Arguments
///
/// * `data` - What was passed.
///
/// # Returns
///
/// The bytes.
///
/// # Errors
///
/// `TypeError` for what has no buffer protocol.
fn bytes_of(data: &Bound<'_, PyAny>) -> PyResult<PyBackedBytes> {
    if let Ok(bytes) = data.extract::<PyBackedBytes>() {
        return Ok(bytes);
    }
    data.py()
        .get_type::<PyBytes>()
        .call1((data,))?
        .extract::<PyBackedBytes>()
        .map_err(Into::into)
}

/// The parameters of a CRC, in the Rocksoft model.
#[pyclass(frozen, eq, hash, module = "tcscrc")]
#[derive(Clone, PartialEq, Eq, Hash)]
struct Params {
    /// The crate's parameters.
    inner: tcscrc::Params,
}

#[pymethods]
impl Params {
    /// Parameters, checked.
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
    /// `ParamsError`, saying what is wrong.
    #[new]
    #[pyo3(signature = (width, poly, init=0, refin=false, refout=false,
                        xorout=0))]
    fn new(
        width: u8,
        poly: u128,
        init: u128,
        refin: bool,
        refout: bool,
        xorout: u128,
    ) -> PyResult<Params> {
        tcscrc::Params::new(width, poly, init, refin, refout, xorout)
            .map(|inner| Params { inner })
            .map_err(|why| ParamsError::new_err(why.to_string()))
    }

    /// The width in bits.
    #[getter]
    fn width(&self) -> u8 {
        self.inner.width
    }

    /// The polynomial.
    #[getter]
    fn poly(&self) -> u128 {
        self.inner.poly
    }

    /// The initial register.
    #[getter]
    fn init(&self) -> u128 {
        self.inner.init
    }

    /// Whether bytes go in reflected.
    #[getter]
    fn refin(&self) -> bool {
        self.inner.refin
    }

    /// Whether the result comes out reflected.
    #[getter]
    fn refout(&self) -> bool {
        self.inner.refout
    }

    /// The final XOR.
    #[getter]
    fn xorout(&self) -> u128 {
        self.inner.xorout
    }

    /// How many bytes the CRC takes when written whole.
    #[getter]
    fn bytes(&self) -> usize {
        self.inner.bytes()
    }

    /// The parameters as the catalogue writes them.
    ///
    /// # Returns
    ///
    /// The words.
    fn __repr__(&self) -> String {
        let p = &self.inner;
        format!(
            "Params(width={}, poly={:#x}, init={:#x}, refin={}, \
             refout={}, xorout={:#x})",
            p.width,
            p.poly,
            p.init,
            if p.refin { "True" } else { "False" },
            if p.refout { "True" } else { "False" },
            p.xorout
        )
    }
}

/// An algorithm of the catalogue.
#[pyclass(frozen, module = "tcscrc")]
struct Algorithm {
    /// The crate's algorithm.
    inner: &'static tcscrc::Algorithm,
}

#[pymethods]
impl Algorithm {
    /// Its name in the catalogue.
    #[getter]
    fn name(&self) -> &'static str {
        self.inner.name
    }

    /// Its other names.
    #[getter]
    fn aliases(&self) -> Vec<&'static str> {
        self.inner.aliases.to_vec()
    }

    /// How well the catalogue knows it is right: `attested`, `confirmed`,
    /// `academic` or `third-party`.
    #[getter]
    fn class_(&self) -> &'static str {
        self.inner.class.as_str()
    }

    /// Its parameters.
    #[getter]
    fn params(&self) -> Params {
        Params {
            inner: self.inner.params,
        }
    }

    /// Its CRC of the nine bytes `123456789`.
    #[getter]
    fn check(&self) -> u128 {
        self.inner.check
    }

    /// Its residue.
    #[getter]
    fn residue(&self) -> u128 {
        self.inner.residue
    }

    /// The algorithm, by name.
    ///
    /// # Returns
    ///
    /// The words.
    fn __repr__(&self) -> String {
        format!("tcscrc.find({:?})", self.inner.name)
    }
}

/// Finds an algorithm by its name or an alias, in any case, with or
/// without its punctuation.
///
/// # Arguments
///
/// * `name` - The name.
///
/// # Returns
///
/// The algorithm, or `None` where there is none of that name.
#[pyfunction]
fn find(name: &str) -> Option<Algorithm> {
    tcscrc::find(name).map(|inner| Algorithm { inner })
}

/// Every algorithm of the catalogue, in its order.
///
/// # Returns
///
/// The algorithms.
#[pyfunction]
fn catalogue() -> Vec<Algorithm> {
    tcscrc::CATALOGUE
        .iter()
        .map(|inner| Algorithm { inner })
        .collect()
}

/// A simple checksum: the sum or the exclusive or of the bytes.
#[pyclass(frozen, module = "tcscrc")]
struct Simple {
    /// The crate's checksum.
    inner: &'static tcscrc::Simple,
}

#[pymethods]
impl Simple {
    /// A simple checksum, by its name.
    ///
    /// # Arguments
    ///
    /// * `name` - The name: `SUM-8`, `SUM-16`, `SUM-32` or `XOR-8`, in any
    ///            case, with or without its hyphen.
    ///
    /// # Returns
    ///
    /// The checksum.
    ///
    /// # Errors
    ///
    /// `ValueError` for a name no simple checksum has.
    #[new]
    fn new(name: &str) -> PyResult<Simple> {
        tcscrc::find_simple(name)
            .map(|inner| Simple { inner })
            .ok_or_else(|| {
                PyValueError::new_err(format!(
                    "there is no simple checksum called {name:?}: there \
                     are SUM-8, SUM-16, SUM-32 and XOR-8"
                ))
            })
    }

    /// Its name.
    #[getter]
    fn name(&self) -> &'static str {
        self.inner.name
    }

    /// How it combines the bytes: `sum` or `xor`.
    #[getter]
    fn combine(&self) -> &'static str {
        match self.inner.combine {
            tcscrc::Combine::Sum => "sum",
            tcscrc::Combine::Xor => "xor",
        }
    }

    /// How many bits it keeps.
    #[getter]
    fn width(&self) -> u8 {
        self.inner.width
    }

    /// Its checksum of the nine bytes `123456789`.
    #[getter]
    fn check(&self) -> u128 {
        self.inner.check
    }

    /// The checksum of some bytes, or of these and the pieces before.
    ///
    /// # Arguments
    ///
    /// * `data`   - The bytes, or anything with the buffer protocol.
    /// * `so_far` - The checksum of the pieces before; 0 for none.
    ///
    /// # Returns
    ///
    /// The checksum.
    ///
    /// # Errors
    ///
    /// `TypeError` for what has no buffer protocol.
    #[pyo3(signature = (data, so_far = 0))]
    fn checksum(
        &self,
        data: &Bound<'_, PyAny>,
        so_far: u128,
    ) -> PyResult<u128> {
        Ok(self.inner.update(so_far, &bytes_of(data)?))
    }

    /// The checksum, by name.
    ///
    /// # Returns
    ///
    /// The words.
    fn __repr__(&self) -> String {
        format!("tcscrc.Simple({:?})", self.inner.name)
    }
}

/// Every simple checksum, in tcscrc's order.
///
/// # Returns
///
/// The checksums.
#[pyfunction]
fn simple() -> Vec<Simple> {
    tcscrc::SIMPLE
        .iter()
        .map(|inner| Simple { inner })
        .collect()
}

/// A CRC ready to compute.
#[pyclass(frozen, module = "tcscrc")]
struct Crc {
    /// The crate's CRC.
    inner: tcscrc::Crc,
}

#[pymethods]
impl Crc {
    /// A CRC, from its parameters or from the name of one of the
    /// catalogue's.
    ///
    /// # Arguments
    ///
    /// * `how` - A `Params`, or a name or alias.
    ///
    /// # Returns
    ///
    /// The CRC.
    ///
    /// # Errors
    ///
    /// `ValueError` for a name the catalogue does not have, and
    /// `TypeError` for anything but a name or a `Params`.
    #[new]
    fn new(how: &Bound<'_, PyAny>) -> PyResult<Crc> {
        let params = if let Ok(params) = how.cast::<Params>() {
            params.get().inner
        } else {
            let name: String = how.extract()?;
            tcscrc::find(&name)
                .ok_or_else(|| {
                    PyValueError::new_err(format!(
                        "the catalogue has no CRC called {name:?}"
                    ))
                })?
                .params
        };
        Ok(Crc {
            inner: tcscrc::Crc::new(params),
        })
    }

    /// Its parameters.
    #[getter]
    fn params(&self) -> Params {
        Params {
            inner: *self.inner.params(),
        }
    }

    /// The CRC of some bytes.
    ///
    /// # Arguments
    ///
    /// * `data` - The bytes, or anything with the buffer protocol.
    ///
    /// # Returns
    ///
    /// The CRC.
    ///
    /// # Errors
    ///
    /// `TypeError` for what has no buffer protocol.
    fn checksum(&self, data: &Bound<'_, PyAny>) -> PyResult<u128> {
        Ok(self.inner.checksum(&bytes_of(data)?))
    }

    /// Begins a CRC of bytes that arrive in pieces.
    ///
    /// # Returns
    ///
    /// The running CRC.
    fn digest(slf: &Bound<'_, Crc>) -> Digest {
        let state = slf.get().inner.digest().state();
        Digest {
            crc: slf.clone().unbind(),
            state,
        }
    }
}

/// A CRC running over bytes that arrive in pieces.
#[pyclass(module = "tcscrc")]
struct Digest {
    /// The CRC it computes.
    crc: Py<Crc>,
    /// Its state, as the crate keeps it.
    state: u128,
}

#[pymethods]
impl Digest {
    /// Runs more bytes through the CRC.
    ///
    /// # Arguments
    ///
    /// * `data` - The bytes, or anything with the buffer protocol.
    ///
    /// # Errors
    ///
    /// `TypeError` for what has no buffer protocol.
    fn update(&mut self, data: &Bound<'_, PyAny>) -> PyResult<()> {
        let py = data.py();
        let data = bytes_of(data)?;
        let crc = &self.crc.bind(py).get().inner;
        let mut running = crc.resume(self.state);
        running.update(&data);
        self.state = running.state();
        Ok(())
    }

    /// The CRC of every byte so far; the digest may go on after.
    ///
    /// # Returns
    ///
    /// The CRC.
    fn finish(&self, py: Python<'_>) -> u128 {
        self.crc.bind(py).get().inner.resume(self.state).finish()
    }
}

/// The order a word names.
///
/// # Arguments
///
/// * `order` - `"big"` or `"little"`, as Python's `int.to_bytes` says.
///
/// # Returns
///
/// The order.
///
/// # Errors
///
/// `ValueError` for any other word.
fn order_of(order: &str) -> PyResult<tcscrc::Order> {
    match order {
        "big" => Ok(tcscrc::Order::Big),
        "little" => Ok(tcscrc::Order::Little),
        other => Err(PyValueError::new_err(format!(
            "the order is \"big\" or \"little\", not {other:?}"
        ))),
    }
}

/// Writes a value as some number of bytes: `int.to_bytes`, but dropping
/// what does not fit rather than refusing it, as a CRC's width asks.
///
/// # Arguments
///
/// * `value` - The value.
/// * `order` - `"big"` or `"little"`.
/// * `n`     - How many bytes, at most 16.
///
/// # Returns
///
/// The bytes.
///
/// # Errors
///
/// `ValueError` for an order that is neither, or more than 16 bytes.
#[pyfunction]
fn put<'py>(
    py: Python<'py>,
    value: u128,
    order: &str,
    n: usize,
) -> PyResult<Bound<'py, PyBytes>> {
    if n > 16 {
        return Err(PyValueError::new_err("a value is at most 16 bytes"));
    }
    let mut out = [0u8; 16];
    tcscrc::put(value, order_of(order)?, &mut out[..n]);
    Ok(PyBytes::new(py, &out[..n]))
}

/// Reads a value written as some number of bytes.
///
/// # Arguments
///
/// * `order` - `"big"` or `"little"`.
/// * `data`  - The bytes, at most 16, or anything with the buffer
///             protocol.
///
/// # Returns
///
/// The value.
///
/// # Errors
///
/// `ValueError` for an order that is neither, or more than 16 bytes.
#[pyfunction]
fn get(order: &str, data: &Bound<'_, PyAny>) -> PyResult<u128> {
    let data = bytes_of(data)?;
    if data.len() > 16 {
        return Err(PyValueError::new_err("a value is at most 16 bytes"));
    }
    Ok(tcscrc::get(order_of(order)?, &data))
}

/// The module.
///
/// # Arguments
///
/// * `m` - The module, filled in.
///
/// # Returns
///
/// Nothing, once filled.
///
/// # Errors
///
/// Whatever adding to the module raised.
#[pymodule]
#[pyo3(name = "_native")]
fn native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("ParamsError", m.py().get_type::<ParamsError>())?;
    m.add_class::<Params>()?;
    m.add_class::<Algorithm>()?;
    m.add_class::<Crc>()?;
    m.add_class::<Digest>()?;
    m.add_class::<Simple>()?;
    m.add_function(wrap_pyfunction!(simple, m)?)?;
    m.add_function(wrap_pyfunction!(find, m)?)?;
    m.add_function(wrap_pyfunction!(catalogue, m)?)?;
    m.add_function(wrap_pyfunction!(put, m)?)?;
    m.add_function(wrap_pyfunction!(get, m)?)?;
    Ok(())
}
