//! The C and C++ programs, built against `tcscrc-c.h` and run.
//!
//! What keeps the header honest. It is written by hand, so the only proof
//! that it says what the library does is a program that compiles against
//! it and works: `examples/check.c` with gcc and `examples/check.cpp` with
//! g++, each linked with the `libtcscrc_c.a` this crate builds. The two
//! must print the same lines, and the right ones, which the catalogue
//! states: KERMIT's check value, whole and in pieces, and CRC-82/DARC's.
//!
//! Where there is no gcc or g++ this says so and passes: it tests the
//! header, and a machine with no C compiler has no C program to break.

use std::path::{Path, PathBuf};
use std::process::Command;

/// What both programs print.
const EXPECTED: &str = "\
catalogue 113
found CRC-16/KERMIT, alias 0 CRC-16/BLUETOOTH, of 6
check 0x00000000000000000000000000002189
whole 0x00000000000000000000000000002189
pieces 0x00000000000000000000000000002189
bytes 2
darc 0x0000000000009ea83f625023801fd612
even the polynomial must be odd and fit the width, written without its \
highest term
big 12 34 56
little 56 34 12
unknown none
simple 4, SUM-16, 16 bits, sum
sum 0x000000000000000000000000000001dd
xor 0x00000000000000000000000000000031
";

/// This crate's directory.
///
/// # Returns
///
/// Its path.
fn here() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

/// The path cargo says it built a file at, from what `cargo build
/// --message-format=json` wrote: the quoted path among its artifacts that
/// ends in the file's name.
///
/// # Arguments
///
/// * `json` - What cargo wrote.
/// * `file` - The file's name, such as `libtcscrc_c.a`.
///
/// # Returns
///
/// Its path; none where cargo reported no such file.
fn reported(json: &str, file: &str) -> Option<PathBuf> {
    let end = format!("/{file}\"");
    json.match_indices(&end).find_map(|(at, _)| {
        let start = json[..at].rfind('"')? + 1;
        Some(PathBuf::from(&json[start..at + end.len() - 1]))
    })
}

/// Builds `libtcscrc_c.a` from the source as it is now, and says where it
/// is: `cargo test` builds this crate as an rlib and leaves the static
/// library as the last build left it, which may be older than the source.
///
/// # Returns
///
/// The library's path.
///
/// # Panics
///
/// If cargo cannot be run, the library does not build, or cargo reports
/// no library.
fn fresh_library() -> PathBuf {
    let mut cargo = Command::new(env!("CARGO"));
    cargo.args([
        "build",
        "--quiet",
        "-p",
        "tcscrc-c",
        "--lib",
        "--message-format=json",
    ]);
    if !cfg!(debug_assertions) {
        cargo.arg("--release");
    }
    let built = cargo.output().expect("cargo runs");
    assert!(
        built.status.success(),
        "the library does not build:\n{}",
        String::from_utf8_lossy(&built.stderr)
    );
    reported(&String::from_utf8_lossy(&built.stdout), "libtcscrc_c.a")
        .expect("cargo says where it put libtcscrc_c.a")
}

/// Compiles a program against `tcscrc-c.h` and the library.
///
/// # Arguments
///
/// * `compiler` - The compiler: "gcc" or "g++".
/// * `standard` - The language standard's flag, such as "-std=c11".
/// * `source`   - The program's file, in `examples/`.
/// * `library`  - The `libtcscrc_c.a` to link with.
/// * `out`      - Where the program is written.
///
/// # Returns
///
/// The program's path, or `None` where there is no such compiler.
///
/// # Panics
///
/// If the compiler cannot be run for another reason, or fails.
fn compiled(
    compiler: &str,
    standard: &str,
    source: &str,
    library: &Path,
    out: &Path,
) -> Option<PathBuf> {
    let ran = Command::new(compiler)
        .args([standard, "-Wall", "-Wextra", "-Werror", "-pedantic"])
        .arg(here().join("examples").join(source))
        .arg("-I")
        .arg(here().join("include"))
        .arg(library)
        .args(["-lpthread", "-ldl", "-lm", "-o"])
        .arg(out)
        .output();
    let ran = match ran {
        Ok(ran) => ran,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            eprintln!("there is no {compiler}, so {source} is not built");
            return None;
        }
        Err(e) => panic!("{compiler} could not be run: {e}"),
    };
    assert!(
        ran.status.success(),
        "{compiler} {source}:\n{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    Some(out.to_path_buf())
}

/// The C program and the C++ one print what the catalogue says, the same
/// lines each.
#[test]
fn c_and_cpp_print_the_catalogues_figures() {
    let library = fresh_library();
    let dir = std::env::temp_dir()
        .join(format!("tcscrc-c-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a directory");
    for (compiler, standard, source, program) in [
        ("gcc", "-std=c11", "check.c", "check-c"),
        ("g++", "-std=c++11", "check.cpp", "check-cpp"),
    ] {
        let Some(program) =
            compiled(compiler, standard, source, &library, &dir.join(program))
        else {
            continue;
        };
        let ran = Command::new(&program).output().expect("it runs");
        assert!(ran.status.success(), "{source} failed");
        assert_eq!(String::from_utf8_lossy(&ran.stdout), EXPECTED, "{source}");
    }
    std::fs::remove_dir_all(&dir).ok();
}
