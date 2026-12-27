use std::env;
use std::time::Instant;

use eisenstein::{E12, HexDisk};
use eisenstein_bench::{DEFAULT_ITERATIONS, DEFAULT_RADIUS, DEFAULT_ROTATIONS};

// ── Main ────────────────────────────────────────────────────────────────────
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("eisenstein-bench — Eisenstein integer benchmark suite");
        eprintln!();
        eprintln!("USAGE:");
        eprintln!("  eisenstein-bench drift [--rotations N]");
        eprintln!("  eisenstein-bench disk  [--radius N]");
        eprintln!("  eisenstein-bench snap  [--iterations N]");
        eprintln!("  eisenstein-bench norm  [--iterations N]");
        eprintln!("  eisenstein-bench full  [--json]");
        std::process::exit(1);
    }

    match args[1].as_str() {
        "drift" => cmd_drift(&args[2..]),
        "disk" => cmd_disk(&args[2..]),
        "snap" => cmd_snap(&args[2..]),
        "norm" => cmd_norm(&args[2..]),
        "full" => cmd_full(&args[2..]),
        _ => {
            eprintln!("Unknown subcommand: {}", args[1]);
            std::process::exit(1);
        }
    }
}

// ── Arg parsing helpers ─────────────────────────────────────────────────────
fn parse_flag<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.windows(2)
        .find(|w| w[0] == flag)
        .map(|w| w[1].as_str())
}

fn has_flag(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a == flag)
}

fn fmt_duration(dur: std::time::Duration) -> String {
    let us = dur.as_micros();
    if us < 1000 {
        format!("{}µs", us)
    } else if us < 1_000_000 {
        format!("{:.1}ms", dur.as_secs_f64() * 1000.0)
    } else {
        format!("{:.2}s", dur.as_secs_f64())
    }
}

fn fmt_comma(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

// ── 60° rotation: multiply by (1+ω) = E12(1,1) ─────────────────────────────
// (a + bω)(1 + ω) = (a-b) + aω
fn rotate60(z: E12) -> E12 {
    E12::new(z.a() - z.b(), z.a())
}

// ── E12 → cartesian ────────────────────────────────────────────────────────
fn e12_to_cart(z: E12) -> (f64, f64) {
    let x = z.a() as f64 - z.b() as f64 * 0.5;
    let y = z.b() as f64 * 0.8660254037844386;
    (x, y)
}

// ── Drift command ───────────────────────────────────────────────────────────
//
// Strategy: multiply E12(2, 1) by itself N times using squaring chain.
// The norm grows as (2²-2·1+1²)^N = 3^N. For N=30, norm = 3^30 ≈ 2e14.
// Float complex multiplication will drift from exact integer arithmetic.
fn cmd_drift(args: &[String]) {
    let rotations = parse_flag(args, "--rotations")
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_ROTATIONS);

    let start = E12::new(5, 0);
    let rotor = E12::new(2, 1); // norm 3, angle ≈ 40.9°
    let _rotor_norm = rotor.norm(); // 3

    // ── E12: multiply by rotor N times ──
    // Use E12(1,0) as initial identity, multiply by rotor^rotations
    // But norm grows as 3^N so for large N we'd overflow i32.
    // Instead: do N rotations of start by rotor, tracking norm growth.
    // For large N, reduce: since rotor^6 has norm 3^6 = 729, we can only
    // do ~20 rotations before i32 overflow. So we do batches:
    // each batch: multiply start by rotor, check norm, continue.
    // After each cycle of 6, check if we're back.

    // Better approach: just do pure 60° rotations (which always return to start)
    // and compare with float doing 60° rotations.
    // Then ALSO do a multiplication chain with small rotor to show drift.

    // Part 1: 60° rotation stability
    let total_rots = rotations;
    let t0 = Instant::now();
    let mut e12_pos = start;
    for _ in 0..total_rots {
        e12_pos = rotate60(e12_pos);
    }
    let e12_rot_time = t0.elapsed();

    let mut expected = start;
    for _ in 0..(total_rots % 6) {
        expected = rotate60(expected);
    }
    let e12_rot_exact = e12_pos == expected;

    // Float 60° rotation
    let (cos60, sin60) = (0.5_f64, 0.8660254037844386_f64);
    let (mut fx, mut fy) = e12_to_cart(start);

    let t0 = Instant::now();
    for _ in 0..total_rots {
        let nx = fx * cos60 - fy * sin60;
        let ny = fx * sin60 + fy * cos60;
        fx = nx;
        fy = ny;
    }
    let float_rot_time = t0.elapsed();

    let (exp_x, exp_y) = e12_to_cart(expected);
    let rot_drift = ((fx - exp_x).powi(2) + (fy - exp_y).powi(2)).sqrt();

    // Part 2: Multiplication drift
    // Multiply E12(7,3) by E12(3,-1) repeatedly (norm 7 each, grows as 7^N)
    // Use N = min(rotations, 30) to avoid overflow
    let mul_iters = if rotations > 30 { 30u64 } else { rotations };
    let mul_a = E12::new(7, 3); // norm 37
    let mul_b = E12::new(3, -1); // norm 13
    // norm of product grows: each step adds log2(37*13)/log2(2) ≈ 9 bits
    // After 6 steps: 54 bits → near i64 overflow. Stop at 6.
    let mul_iters = if mul_iters > 6 { 6u64 } else { mul_iters };

    let t0 = Instant::now();
    let mut e12_prod = mul_a;
    for _ in 0..mul_iters {
        e12_prod = e12_prod * mul_b;
    }
    let e12_mul_time = t0.elapsed();

    // Float complex multiplication
    // (a + bω)(c + dω) in cartesian is complex multiplication with ω = e^{2πi/3}
    let omega = std::f64::consts::TAU / 3.0;
    let (omega_r, omega_i) = (omega.cos(), omega.sin()); // (-0.5, 0.866)

    // Convert to complex: z = a + b*omega
    let mut f_complex_r = mul_a.a() as f64 + mul_a.b() as f64 * omega_r;
    let mut f_complex_i = mul_a.b() as f64 * omega_i;
    let mul_b_r = mul_b.a() as f64 + mul_b.b() as f64 * omega_r;
    let mul_b_i = mul_b.b() as f64 * omega_i;

    let t0 = Instant::now();
    for _ in 0..mul_iters {
        let nr = f_complex_r * mul_b_r - f_complex_i * mul_b_i;
        let ni = f_complex_r * mul_b_i + f_complex_i * mul_b_r;
        f_complex_r = nr;
        f_complex_i = ni;
    }
    let float_mul_time = t0.elapsed();

    // Compare multiplication results
    let (e12_cart_r, e12_cart_i) = e12_to_complex(e12_prod);
    let mul_drift =
        ((f_complex_r - e12_cart_r).powi(2) + (f_complex_i - e12_cart_i).powi(2)).sqrt();

    // ── Output ──
    println!(
        "E12 Drift Benchmark — {} rotations + {} multiplications",
        fmt_comma(total_rots),
        mul_iters
    );
    println!("════════════════════════════════════════════════════════════");
    println!();
    println!(
        "── Rotation Test: {} × 60° rotation of (5, 0) ──",
        fmt_comma(total_rots)
    );
    println!(
        "E12:   (5, 0) → ({}, {})    norm: {}    time: {}",
        e12_pos.a(),
        e12_pos.b(),
        e12_pos.norm(),
        fmt_duration(e12_rot_time),
    );
    println!(
        "Float: → ({:.10}, {:.10})   time: {}",
        fx,
        fy,
        fmt_duration(float_rot_time),
    );
    println!("                        rotation drift: {:.15}", rot_drift,);
    if e12_rot_exact && rot_drift < 1e-10 {
        println!(
            "✅ BOTH EXACT — E12 and float agree at {} rotations.",
            fmt_comma(total_rots)
        );
    } else if e12_rot_exact {
        println!(
            "✅ ZERO DRIFT — E12 exact. Float drifted {:.15} units.",
            rot_drift
        );
    } else {
        println!("⚠️  DRIFT DETECTED — E12 mismatch!");
    }

    println!();
    println!(
        "── Multiplication Test: (7,3) × (3,-1) repeated {} times ──",
        mul_iters
    );
    println!(
        "E12:   ({}, {})    norm: {}    time: {}",
        e12_prod.a(),
        e12_prod.b(),
        e12_prod.norm(),
        fmt_duration(e12_mul_time),
    );
    println!(
        "Float: ({:.6}, {:.6})   time: {}",
        f_complex_r,
        f_complex_i,
        fmt_duration(float_mul_time),
    );
    println!(
        "                        multiplication drift: {:.15}",
        mul_drift,
    );
    println!(
        "                        E12 exact: ({:.6}, {:.6})",
        e12_cart_r, e12_cart_i,
    );

    if mul_drift < 1e-10 {
        println!("✅ Float matches E12 within tolerance.");
    } else {
        println!(
            "⚠️  Float drifted {:.15} from E12 exact after {} multiplications.",
            mul_drift, mul_iters
        );
    }
}

/// Convert E12 to true complex number: a + b*ω where ω = e^{2πi/3}
fn e12_to_complex(z: E12) -> (f64, f64) {
    let omega_angle = std::f64::consts::TAU / 3.0;
    let r = z.a() as f64 + z.b() as f64 * omega_angle.cos();
    let i = z.b() as f64 * omega_angle.sin();
    (r, i)
}

// ── Disk command ────────────────────────────────────────────────────────────
fn cmd_disk(args: &[String]) {
    let radius = parse_flag(args, "--radius")
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_RADIUS);

    let disk = HexDisk::radius(radius);
    let expected = disk.count();

    let t0 = Instant::now();
    let count = disk.iter().count() as u64;
    let elapsed = t0.elapsed();

    println!("HexDisk Benchmark — radius {}", fmt_comma(radius as u64));
    println!("════════════════════════════════════════════════════════════");
    println!("Formula: 3R² + 3R + 1 = {} points", fmt_comma(expected));
    println!("Iterated: {} points", fmt_comma(count));
    println!("Time:     {}", fmt_duration(elapsed));

    if count == expected {
        println!("✅ Count matches formula exactly.");
    } else {
        println!(
            "❌ Count mismatch! Expected {}, got {}",
            fmt_comma(expected),
            fmt_comma(count)
        );
    }
}

// ── Snap command ────────────────────────────────────────────────────────────
fn cmd_snap(args: &[String]) {
    let iterations = parse_flag(args, "--iterations")
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_ITERATIONS);

    let angles: Vec<f64> = (0..iterations)
        .map(|i| {
            let state = i
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state as f64 / u64::MAX as f64) * 2.0 * std::f64::consts::PI
        })
        .collect();

    let t0 = Instant::now();
    for &angle in &angles {
        let _ = E12::snap_from_angle(angle);
    }
    let elapsed = t0.elapsed();

    let per_call = elapsed.as_nanos() as f64 / iterations as f64;

    println!("Snap Benchmark — {} iterations", fmt_comma(iterations));
    println!("════════════════════════════════════════════════════════════");
    println!("Total time:  {}", fmt_duration(elapsed));
    println!("Per call:    {per_call:.0} ns");
    println!(
        "Throughput:  {:.0} calls/sec",
        iterations as f64 / elapsed.as_secs_f64()
    );
}

// ── Norm command ────────────────────────────────────────────────────────────
fn cmd_norm(args: &[String]) {
    let iterations = parse_flag(args, "--iterations")
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_ITERATIONS);

    let pairs: Vec<(E12, E12)> = (0..iterations)
        .map(|i| {
            let s = i
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let a1 = ((s >> 32) & 0xFF) as i32 - 128;
            let b1 = ((s >> 16) & 0xFF) as i32 - 128;
            let a2 = ((s >> 8) & 0xFF) as i32 - 128;
            let b2 = (s & 0xFF) as i32 - 128;
            (E12::new(a1, b1), E12::new(a2, b2))
        })
        .collect();

    // E12 norm
    let t0 = Instant::now();
    let mut e12_sum = 0u64;
    for &(z, _) in &pairs {
        e12_sum += z.norm();
    }
    let e12_time = t0.elapsed();

    // Float hypot equivalent: sqrt(a² - ab + y²)
    let t0 = Instant::now();
    let mut float_sum = 0.0_f64;
    for &(z, _) in &pairs {
        let a = z.a() as f64;
        let b = z.b() as f64;
        float_sum += (a * a - a * b + b * b).sqrt();
    }
    let float_time = t0.elapsed();

    println!("Norm Benchmark — {} iterations", fmt_comma(iterations));
    println!("════════════════════════════════════════════════════════════");
    println!(
        "E12 norm (a²-ab+b², integer):  {}   time: {}",
        fmt_comma(e12_sum),
        fmt_duration(e12_time)
    );
    println!(
        "Float sqrt(a²-ab+b²):          {:.0}   time: {}",
        float_sum,
        fmt_duration(float_time)
    );
    let e12_per = e12_time.as_nanos() as f64 / iterations as f64;
    let float_per = float_time.as_nanos() as f64 / iterations as f64;
    println!("Per call — E12: {e12_per:.1} ns | Float: {float_per:.1} ns");
    if e12_per < float_per {
        println!(
            "✅ E12 norm is {:.1}x faster than float hypot",
            float_per / e12_per
        );
    } else {
        println!(
            "⚡ Float hypot is {:.1}x faster (but E12 is exact)",
            e12_per / float_per
        );
    }
}

// ── Full benchmark ──────────────────────────────────────────────────────────
struct BenchResult {
    name: &'static str,
    time_us: u128,
    detail: String,
    verdict: String,
}

fn cmd_full(args: &[String]) {
    let json = has_flag(args, "--json");
    let mut results: Vec<BenchResult> = Vec::new();

    // Drift rotation
    {
        let rotations = 10_000u64;
        let start = E12::new(5, 0);
        let t0 = Instant::now();
        let mut current = start;
        for _ in 0..rotations {
            current = rotate60(current);
        }
        let elapsed = t0.elapsed();
        let mut expected = start;
        for _ in 0..(rotations % 6) {
            expected = rotate60(expected);
        }
        let exact = current == expected;
        results.push(BenchResult {
            name: "drift (rotate)",
            time_us: elapsed.as_micros(),
            detail: format!("{} rotations of (5,0)", fmt_comma(rotations)),
            verdict: if exact {
                "✅ ZERO DRIFT".into()
            } else {
                "❌ DRIFT".into()
            },
        });

        // Float drift
        let (cos60, sin60) = (0.5_f64, 0.8660254037844386_f64);
        let (mut fx, mut fy) = e12_to_cart(start);
        let t0 = Instant::now();
        for _ in 0..rotations {
            let nx = fx * cos60 - fy * sin60;
            let ny = fx * sin60 + fy * cos60;
            fx = nx;
            fy = ny;
        }
        let float_elapsed = t0.elapsed();
        let (exp_x, exp_y) = e12_to_cart(expected);
        let drift = ((fx - exp_x).powi(2) + (fy - exp_y).powi(2)).sqrt();
        results.push(BenchResult {
            name: "drift (float)",
            time_us: float_elapsed.as_micros(),
            detail: format!("drift: {:.15}", drift),
            verdict: format!("drift: {:.15}", drift),
        });
    }

    // Disk
    {
        let radius = 1_000u32;
        let disk = HexDisk::radius(radius);
        let t0 = Instant::now();
        let count = disk.iter().count() as u64;
        let elapsed = t0.elapsed();
        results.push(BenchResult {
            name: "disk",
            time_us: elapsed.as_micros(),
            detail: format!(
                "radius={}, {} pts",
                fmt_comma(radius as u64),
                fmt_comma(count)
            ),
            verdict: format!("{} pts in {}", fmt_comma(count), fmt_duration(elapsed)),
        });
    }

    // Snap
    {
        let iterations = 100_000u64;
        let t0 = Instant::now();
        for i in 0..iterations {
            let state = i
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let angle = (state as f64 / u64::MAX as f64) * 2.0 * std::f64::consts::PI;
            let _ = E12::snap_from_angle(angle);
        }
        let elapsed = t0.elapsed();
        let per = elapsed.as_nanos() as f64 / iterations as f64;
        results.push(BenchResult {
            name: "snap",
            time_us: elapsed.as_micros(),
            detail: format!("{} calls", fmt_comma(iterations)),
            verdict: format!("{:.0} ns/call", per),
        });
    }

    // Norm
    {
        let iterations = 100_000u64;
        let t0 = Instant::now();
        let mut sum = 0u64;
        for i in 0..iterations {
            let s = i
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let a = ((s >> 32) & 0xFF) as i32 - 128;
            let b = ((s >> 16) & 0xFF) as i32 - 128;
            sum += E12::new(a, b).norm();
        }
        let elapsed = t0.elapsed();
        let per = elapsed.as_nanos() as f64 / iterations as f64;
        results.push(BenchResult {
            name: "norm",
            time_us: elapsed.as_micros(),
            detail: format!("{} calls, sum={}", fmt_comma(iterations), fmt_comma(sum)),
            verdict: format!("{:.0} ns/call", per),
        });
    }

    if json {
        println!("[");
        for (i, r) in results.iter().enumerate() {
            let comma = if i + 1 < results.len() { "," } else { "" };
            println!(
                "  {{\"name\": \"{}\", \"time_us\": {}, \"detail\": \"{}\", \"verdict\": \"{}\"}}{}",
                r.name, r.time_us, r.detail, r.verdict, comma
            );
        }
        println!("]");
    } else {
        println!("┌────────────────┬──────────────┬──────────────────────────────────────────┐");
        println!("│ Benchmark      │ Time         │ Detail                                   │");
        println!("├────────────────┼──────────────┼──────────────────────────────────────────┤");
        for r in &results {
            let detail_trunc: String = r.detail.chars().take(40).collect();
            println!(
                "│ {:<14} │ {:>12} │ {:<40} │",
                r.name,
                fmt_duration(std::time::Duration::from_micros(r.time_us as u64)),
                detail_trunc
            );
        }
        println!("└────────────────┴──────────────┴──────────────────────────────────────────┘");
        for r in &results {
            println!("  {} — {}", r.name, r.verdict);
        }
    }
}
