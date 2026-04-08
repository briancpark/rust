// Benchmark: NEON vs Scalar Vector Addition
use std::time::Instant;

#[cfg(target_arch = "aarch64")]
use std::arch::aarch64::*;

// Scalar implementation
fn vvadd_scalar(a: &[f32], b: &[f32], c: &mut [f32]) {
    for i in 0..a.len() {
        c[i] = a[i] + b[i];
    }
}

// Basic NEON implementation
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn vvadd_neon_basic(a: &[f32], b: &[f32], c: &mut [f32]) {
    let len = a.len();
    let mut i = 0;

    while i + 4 <= len {
        let va = vld1q_f32(a.as_ptr().add(i));
        let vb = vld1q_f32(b.as_ptr().add(i));
        let vc = vaddq_f32(va, vb);
        vst1q_f32(c.as_mut_ptr().add(i), vc);
        i += 4;
    }

    while i < len {
        c[i] = a[i] + b[i];
        i += 1;
    }
}

// NEON with 2x unrolling
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn vvadd_neon_unroll2(a: &[f32], b: &[f32], c: &mut [f32]) {
    let len = a.len();
    let mut i = 0;

    while i + 8 <= len {
        let va0 = vld1q_f32(a.as_ptr().add(i));
        let vb0 = vld1q_f32(b.as_ptr().add(i));
        let vc0 = vaddq_f32(va0, vb0);
        vst1q_f32(c.as_mut_ptr().add(i), vc0);

        let va1 = vld1q_f32(a.as_ptr().add(i + 4));
        let vb1 = vld1q_f32(b.as_ptr().add(i + 4));
        let vc1 = vaddq_f32(va1, vb1);
        vst1q_f32(c.as_mut_ptr().add(i + 4), vc1);

        i += 8;
    }

    while i + 4 <= len {
        let va = vld1q_f32(a.as_ptr().add(i));
        let vb = vld1q_f32(b.as_ptr().add(i));
        let vc = vaddq_f32(va, vb);
        vst1q_f32(c.as_mut_ptr().add(i), vc);
        i += 4;
    }

    while i < len {
        c[i] = a[i] + b[i];
        i += 1;
    }
}

// NEON with 4x unrolling
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn vvadd_neon_unroll4(a: &[f32], b: &[f32], c: &mut [f32]) {
    let len = a.len();
    let mut i = 0;

    while i + 16 <= len {
        let va0 = vld1q_f32(a.as_ptr().add(i));
        let vb0 = vld1q_f32(b.as_ptr().add(i));
        let vc0 = vaddq_f32(va0, vb0);
        vst1q_f32(c.as_mut_ptr().add(i), vc0);

        let va1 = vld1q_f32(a.as_ptr().add(i + 4));
        let vb1 = vld1q_f32(b.as_ptr().add(i + 4));
        let vc1 = vaddq_f32(va1, vb1);
        vst1q_f32(c.as_mut_ptr().add(i + 4), vc1);

        let va2 = vld1q_f32(a.as_ptr().add(i + 8));
        let vb2 = vld1q_f32(b.as_ptr().add(i + 8));
        let vc2 = vaddq_f32(va2, vb2);
        vst1q_f32(c.as_mut_ptr().add(i + 8), vc2);

        let va3 = vld1q_f32(a.as_ptr().add(i + 12));
        let vb3 = vld1q_f32(b.as_ptr().add(i + 12));
        let vc3 = vaddq_f32(va3, vb3);
        vst1q_f32(c.as_mut_ptr().add(i + 12), vc3);

        i += 16;
    }

    while i + 4 <= len {
        let va = vld1q_f32(a.as_ptr().add(i));
        let vb = vld1q_f32(b.as_ptr().add(i));
        let vc = vaddq_f32(va, vb);
        vst1q_f32(c.as_mut_ptr().add(i), vc);
        i += 4;
    }

    while i < len {
        c[i] = a[i] + b[i];
        i += 1;
    }
}

// NEON with 8x unrolling (maximum)
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn vvadd_neon_unroll8(a: &[f32], b: &[f32], c: &mut [f32]) {
    let len = a.len();
    let mut i = 0;

    while i + 32 <= len {
        let va0 = vld1q_f32(a.as_ptr().add(i));
        let vb0 = vld1q_f32(b.as_ptr().add(i));
        let va1 = vld1q_f32(a.as_ptr().add(i + 4));
        let vb1 = vld1q_f32(b.as_ptr().add(i + 4));
        let va2 = vld1q_f32(a.as_ptr().add(i + 8));
        let vb2 = vld1q_f32(b.as_ptr().add(i + 8));
        let va3 = vld1q_f32(a.as_ptr().add(i + 12));
        let vb3 = vld1q_f32(b.as_ptr().add(i + 12));

        let vc0 = vaddq_f32(va0, vb0);
        let vc1 = vaddq_f32(va1, vb1);
        let vc2 = vaddq_f32(va2, vb2);
        let vc3 = vaddq_f32(va3, vb3);

        vst1q_f32(c.as_mut_ptr().add(i), vc0);
        vst1q_f32(c.as_mut_ptr().add(i + 4), vc1);
        vst1q_f32(c.as_mut_ptr().add(i + 8), vc2);
        vst1q_f32(c.as_mut_ptr().add(i + 12), vc3);

        let va4 = vld1q_f32(a.as_ptr().add(i + 16));
        let vb4 = vld1q_f32(b.as_ptr().add(i + 16));
        let va5 = vld1q_f32(a.as_ptr().add(i + 20));
        let vb5 = vld1q_f32(b.as_ptr().add(i + 20));
        let va6 = vld1q_f32(a.as_ptr().add(i + 24));
        let vb6 = vld1q_f32(b.as_ptr().add(i + 24));
        let va7 = vld1q_f32(a.as_ptr().add(i + 28));
        let vb7 = vld1q_f32(b.as_ptr().add(i + 28));

        let vc4 = vaddq_f32(va4, vb4);
        let vc5 = vaddq_f32(va5, vb5);
        let vc6 = vaddq_f32(va6, vb6);
        let vc7 = vaddq_f32(va7, vb7);

        vst1q_f32(c.as_mut_ptr().add(i + 16), vc4);
        vst1q_f32(c.as_mut_ptr().add(i + 20), vc5);
        vst1q_f32(c.as_mut_ptr().add(i + 24), vc6);
        vst1q_f32(c.as_mut_ptr().add(i + 28), vc7);

        i += 32;
    }

    while i + 4 <= len {
        let va = vld1q_f32(a.as_ptr().add(i));
        let vb = vld1q_f32(b.as_ptr().add(i));
        let vc = vaddq_f32(va, vb);
        vst1q_f32(c.as_mut_ptr().add(i), vc);
        i += 4;
    }

    while i < len {
        c[i] = a[i] + b[i];
        i += 1;
    }
}

fn benchmark<F>(name: &str, sizes: &[usize], mut func: F)
where
    F: FnMut(&[f32], &[f32], &mut [f32]),
{
    println!("\n{}", name);
    println!("{:-<70}", "");

    for &size in sizes {
        let a: Vec<f32> = (0..size).map(|i| i as f32).collect();
        let b: Vec<f32> = (0..size).map(|i| (i * 2) as f32).collect();
        let mut c = vec![0.0f32; size];

        // Warmup
        for _ in 0..5 {
            func(&a, &b, &mut c);
        }

        // Benchmark
        let iterations = if size < 10000 { 10000 } else { 1000 };
        let start = Instant::now();
        for _ in 0..iterations {
            func(&a, &b, &mut c);
        }
        let duration = start.elapsed();

        let avg_time_ns = duration.as_nanos() / iterations;
        let throughput_gb_s = (size as f64 * 12.0 * iterations as f64) /
                              (duration.as_secs_f64() * 1e9);

        println!(
            "  Size: {:>8} | Time: {:>8} ns | Throughput: {:>6.2} GB/s",
            size, avg_time_ns, throughput_gb_s
        );
    }
}

fn main() {
    println!("╔═══════════════════════════════════════════════════════════════════╗");
    println!("║          Vector Addition Benchmark: NEON vs Scalar               ║");
    println!("╚═══════════════════════════════════════════════════════════════════╝");

    #[cfg(target_arch = "aarch64")]
    println!("\n✓ Running on ARM64 with NEON support");

    #[cfg(not(target_arch = "aarch64"))]
    println!("\n✗ Not running on ARM64 - NEON benchmarks unavailable");

    let sizes = vec![64, 256, 1024, 4096, 16384, 65536, 262144, 1048576];

    // Scalar baseline
    benchmark("Scalar (baseline)", &sizes, |a, b, c| {
        vvadd_scalar(a, b, c);
    });

    #[cfg(target_arch = "aarch64")]
    {
        // NEON basic
        benchmark("NEON (basic, no unroll)", &sizes, |a, b, c| {
            unsafe { vvadd_neon_basic(a, b, c) };
        });

        // NEON 2x unroll
        benchmark("NEON (2x unroll)", &sizes, |a, b, c| {
            unsafe { vvadd_neon_unroll2(a, b, c) };
        });

        // NEON 4x unroll
        benchmark("NEON (4x unroll)", &sizes, |a, b, c| {
            unsafe { vvadd_neon_unroll4(a, b, c) };
        });

        // NEON 8x unroll
        benchmark("NEON (8x unroll)", &sizes, |a, b, c| {
            unsafe { vvadd_neon_unroll8(a, b, c) };
        });
    }

    println!("\n{:=<70}", "");
    println!("Benchmark complete!");
    println!("\nNotes:");
    println!("  - Throughput = (size * 12 bytes) / time");
    println!("  - 12 bytes = 3 arrays * 4 bytes/float (read a, read b, write c)");
    println!("  - Higher throughput = better performance");
}
