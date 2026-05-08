# eisenstein-bench

CLI benchmark suite for [Eisenstein hexagonal arithmetic](https://crates.io/crates/eisenstein).

Compares E12 exact integer arithmetic vs IEEE 754 float drift for hexagonal lattice operations.

## Install

```bash
cargo install --git https://github.com/SuperInstance/eisenstein-bench
```

## Commands

```
eisenstein-bench drift [--rotations N]    — Rotate N times, compare E12 vs float drift
eisenstein-bench disk [--radius N]        — Benchmark HexDisk iteration at radius N
eisenstein-bench snap [--iterations N]    — Benchmark angle snapping throughput
eisenstein-bench norm [--iterations N]    — Benchmark norm vs float hypot
eisenstein-bench full [--json]            — Run all, print summary table
```

## Defaults

| Parameter    | Default    |
|-------------|-----------|
| `--rotations`  | 10,000    |
| `--radius`     | 1,000     |
| `--iterations` | 100,000   |

## Example Output

```
$ eisenstein-bench full
┌────────────────┬──────────────┬──────────────────────────────────────────┐
│ Benchmark      │ Time         │ Detail                                   │
├────────────────┼──────────────┼──────────────────────────────────────────┤
│ drift (rotate) │          0µs │ 10,000 rotations of (5,0)                │
│ drift (float)  │         19µs │ drift: 0.000000000000002                 │
│ disk           │        5.5ms │ radius=1,000, 3,003,001 pts              │
│ snap           │       32.6ms │ 100,000 calls                            │
│ norm           │        110µs │ 100,000 calls, sum=1,092,277,422         │
└────────────────┴──────────────┴──────────────────────────────────────────┘
  drift (rotate) — ✅ ZERO DRIFT
  drift (float) — drift: 0.000000000000002
  disk — 3,003,001 pts in 5.5ms
  snap — 326 ns/call
  norm — 1 ns/call
```

## Why E12?

Eisenstein integers (a + bω where ω = e^(2πi/3)) provide **exact** arithmetic on the hexagonal lattice. No floating-point drift, ever. The norm a²-ab+b² is always an integer, and all D6 symmetry operations are exact.

Float rotation accumulates error with each operation. E12 does not.

## Eisenstein Ecosystem

Part of the **[Eisenstein hex integer ecosystem](https://github.com/SuperInstance/eisenstein)** — exact hex arithmetic from microcontrollers to browsers to formal verification.

| Project | Description |
|---------|-------------|
| **[eisenstein](https://github.com/SuperInstance/eisenstein)** | Core Rust crate — exact hex arithmetic, zero deps |
| **[eisenstein-c](https://github.com/SuperInstance/eisenstein-c)** | Same math, for microcontrollers. 1KB `.text`. |
| **[eisenstein-wasm](https://github.com/SuperInstance/eisenstein-wasm)** | Same math, for browsers and Node.js |
| **[eisenstein-bench](https://github.com/SuperInstance/eisenstein-bench)** | Benchmark all implementations side-by-side |
| **[eisenstein-fuzz](https://github.com/SuperInstance/eisenstein-fuzz)** | Property-based fuzzing across the ecosystem |
| **[eisenstein-do178c](https://github.com/SuperInstance/eisenstein-do178c)** | DO-178C formally verified for safety-critical systems |
| **[arm-neon-eisenstein-bench](https://github.com/SuperInstance/arm-neon-eisenstein-bench)** | 4× parallel hex math on ARM NEON |
| **[hexgrid-gen](https://github.com/SuperInstance/hexgrid-gen)** | Code generation for any language in the ecosystem |
| **[constraint-theory-core](https://github.com/SuperInstance/constraint-theory-core)** | Production constraint framework built on Eisenstein math |
| **[flux-lucid](https://github.com/SuperInstance/flux-lucid)** | Unified intent-directed ecosystem orchestrator |

**Next →** Fuzz the ecosystem: **[eisenstein-fuzz](https://github.com/SuperInstance/eisenstein-fuzz)**

## License

MIT
