# Changelog

## 1.0.3 - 2026-12-01

- Retain typed errors in `OptimizerStatus::Failed(Error)` instead of display strings. `OptimizerStatus` no longer implements `Clone`, `PartialEq` or `Eq`.
- Return an exact-size iterator of borrowed optimizers from `get_optimizers`, without exposing boxed storage.
- Warn when consuming chain or binary-optimizer builders are discarded.
- Separate reports from chain execution and discover guide examples recursively.
- Replace comparison documentation and placeholder optimizers with Rust guides and a working custom optimizer example.
- Enforce selected ownership, collection and consuming-builder Clippy lints.

### Upgrading from 1.0.2

- Match `OptimizerStatus::Failed(error)` as an `Error`; use `error.to_string()` when display text is needed. Status values no longer implement `Clone`, `PartialEq` or `Eq`.
- Iterate `chain.get_optimizers()` directly instead of calling `.iter()`. Use `.nth(index)` for indexed access and `.len()` for the configured count.

## 1.0.2 - 2026-11-30

- Update dependencies to their latest stable versions.

## 1.0.1 - 2026-11-24

- Give safe output and optimization reports a dedicated guide, including filesystem limits.

## 1.0.0 - 2026-11-24

- Compile all guide examples with rustdoc using hidden setup, and execute the same examples in native-tool tests.
- Add opt-in safe output, size-based acceptance and atomic replacement where supported by the filesystem.
- Add optimization reports with candidate size, published savings, timings and per-optimizer outcomes.
- Document error handling, unchanged output, destination preservation and filesystem limits.
- Port the seven native optimizers, chain configuration, quality defaults, logging, timeouts and error policies.
- Add binary and self-handling custom optimizers through one trait and RAII cleanup for AVIF intermediates.
- Add standalone Cargo tooling, guide pages and portable and native-tool integration suites.
