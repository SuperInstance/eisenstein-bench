//! # eisenstein-bench
//!
//! Benchmark suite comparing exact Eisenstein (hexagonal lattice)
//! arithmetic against IEEE 754 floating point for drift, iteration,
//! snapping and norms.
//!
//! The proof runs on your hardware, not ours: this crate ships a
//! command-line benchmark binary, and this library target exists so
//! the defaults and the underlying exact-arithmetic types are
//! documented and reusable from other crates.
//!
//! ## Install the binary
//!
//! ```bash
//! cargo install eisenstein-bench
//! ```
//!
//! ## Commands
//!
//! ```text
//! eisenstein-bench drift [--rotations N]    Rotate N times, compare E12 vs float drift
//! eisenstein-bench disk  [--radius N]        Benchmark HexDisk iteration at radius N
//! eisenstein-bench snap  [--iterations N]    Benchmark angle snapping throughput
//! eisenstein-bench norm  [--iterations N]    Benchmark norm vs float hypot
//! eisenstein-bench full  [--json]            Run everything, print summary table
//! ```
//!
//! Defaults: [`DEFAULT_ROTATIONS`] rotations, radius
//! [`DEFAULT_RADIUS`], [`DEFAULT_ITERATIONS`] iterations. Override
//! any of them with flags.

/// Default number of rotations for the `drift` benchmark.
pub const DEFAULT_ROTATIONS: u64 = 10_000;
/// Default disk radius for the `disk` benchmark.
pub const DEFAULT_RADIUS: u32 = 1_000;
/// Default iteration count for the `snap` and `norm` benchmarks.
pub const DEFAULT_ITERATIONS: u64 = 100_000;

/// The exact Eisenstein-integer types the benchmarks exercise,
/// re-exported from the [`eisenstein`] crate for convenience.
pub use eisenstein::{E12, HexDisk};
