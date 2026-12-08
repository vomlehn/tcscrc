# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog][kac], and the project follows
[Semantic Versioning][semver]. The version is the crates' and the Python
distribution's; the C ABI's is `tcscrc-c/abi-version`, which moves only
when a program built against the old header would no longer work.

[kac]: https://keepachangelog.com/en/1.1.0/
[semver]: https://semver.org/spec/v2.0.0.html

## [Unreleased]

### Added

- `make release-set`, which `make check` runs, fails where a TCS
  deliverable this is built from is at another version than tcs-helpers'
  release set, or comes from a checkout of another project. It needs
  tcs-helpers 0.15.0.

## [0.1.0]

C ABI: 1.

### Added

- The `tcscrc` crate: every algorithm of the reveng catalogue, found by
  name or alias in any case and punctuation, and any CRC of the Rocksoft
  model from 1 to 128 bits, computed a byte at a time from a table a
  `const fn` makes; `no_std`, allocating nothing.
- The simple checksums, which are not CRCs but are named and found beside
  them: `SUM-8`, `SUM-16`, `SUM-32` and `XOR-8`, in every language; and
  `Checksum`, either kind, by any name.
- `libtcscrc-c` and its header `tcscrc-c.h`, for C and C++.
- The `tcscrc` Python package, over the crate through `tcscrc._native`.
- The `tcscrc` .deb and .rpm packages.
