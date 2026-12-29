# Changelog - cross-cutting

Changes that span the engines or the whole repository. A change to one part goes
in its own log: [rust/](rust/CHANGELOG.md), [swift/](swift/CHANGELOG.md),
[ts/](ts/CHANGELOG.md).

## [Unreleased]

### Added

- A second engine, in Swift (`swift/`), for Swift programs that want art without
  a Rust toolchain. Rust stays the reference. `fixtures/` holds renders both have
  to reproduce, and `scripts/parity.py` compares them on random options.
