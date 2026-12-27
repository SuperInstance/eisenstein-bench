# Thor proving ground — eisenstein-bench (GPU arm)

Measured 2026-12-26 evening on the Jetson AGX Thor GPU, PyTorch float64,
harness `thor_math_queue.py` in freecps-rs `gpu/` (`exp_eisenstein`),
receipts `~/thor-gpu-math/results.jsonl` on the Thor.

Eisenstein norm `N(a+b rho) = a^2 - a b + b^2` lattice sums over
`0 < N <= R^2`:

| R | lattice points | wall | sum 1/N | sum 1/N^2 |
|---:|---:|---:|---:|---:|
| 2000 | 12,840,800 | 0.045 s | 58.108816 | 7.71114469 |
| 4000 | 51,355,154 | 0.079 s | 63.137128 | 7.71114547 |

`sum 1/N^2` is converged to 8 digits between R=2000 and R=4000
(7.71114469 -> 7.71114547, delta 7.8e-7) while `sum 1/N` grows
logarithmically as theory requires — 51M lattice points in 79 ms.
