// Vector-Vector Addition using ARM NEON intrinsics
// This requires ARM architecture with NEON support

#[cfg(target_arch = "aarch64")]
use std::arch::aarch64::*;

/// Optimized vector addition using NEON intrinsics for f32
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn vvadd_neon_f32(a: &[f32], b: &[f32], c: &mut [f32]) {
    assert_eq!(a.len(), b.len());
    assert_eq!(a.len(), c.len());

    let len = a.len();
    let mut i = 0;

    // Process 4 floats at a time using NEON
    while i + 4 <= len {
        // Load 4 f32 values from arrays a and b
        let va = vld1q_f32(a.as_ptr().add(i));
        let vb = vld1q_f32(b.as_ptr().add(i));

        // Perform vector addition
        let vc = vaddq_f32(va, vb);

        // Store result back to array c
        vst1q_f32(c.as_mut_ptr().add(i), vc);

        i += 4;
    }

    // Handle remaining elements (scalar fallback)
    while i < len {
        c[i] = a[i] + b[i];
        i += 1;
    }
}

/// Optimized vector addition using NEON intrinsics for f64
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn vvadd_neon_f64(a: &[f64], b: &[f64], c: &mut [f64]) {
    assert_eq!(a.len(), b.len());
    assert_eq!(a.len(), c.len());

    let len = a.len();
    let mut i = 0;

    // Process 2 doubles at a time using NEON
    while i + 2 <= len {
        // Load 2 f64 values from arrays a and b
        let va = vld1q_f64(a.as_ptr().add(i));
        let vb = vld1q_f64(b.as_ptr().add(i));

        // Perform vector addition
        let vc = vaddq_f64(va, vb);

        // Store result back to array c
        vst1q_f64(c.as_mut_ptr().add(i), vc);

        i += 2;
    }

    // Handle remaining elements (scalar fallback)
    while i < len {
        c[i] = a[i] + b[i];
        i += 1;
    }
}

/// Optimized vector addition using NEON intrinsics for i32
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn vvadd_neon_i32(a: &[i32], b: &[i32], c: &mut [i32]) {
    assert_eq!(a.len(), b.len());
    assert_eq!(a.len(), c.len());

    let len = a.len();
    let mut i = 0;

    // Process 4 i32 values at a time using NEON
    while i + 4 <= len {
        // Load 4 i32 values from arrays a and b
        let va = vld1q_s32(a.as_ptr().add(i));
        let vb = vld1q_s32(b.as_ptr().add(i));

        // Perform vector addition
        let vc = vaddq_s32(va, vb);

        // Store result back to array c
        vst1q_s32(c.as_mut_ptr().add(i), vc);

        i += 4;
    }

    // Handle remaining elements (scalar fallback)
    while i < len {
        c[i] = a[i] + b[i];
        i += 1;
    }
}

/// Highly optimized vector addition with unrolling for f32
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn vvadd_neon_f32_unrolled(a: &[f32], b: &[f32], c: &mut [f32]) {
    assert_eq!(a.len(), b.len());
    assert_eq!(a.len(), c.len());

    let len = a.len();
    let mut i = 0;

    // Process 16 floats at a time (4x unrolling)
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

    // Process 4 floats at a time
    while i + 4 <= len {
        let va = vld1q_f32(a.as_ptr().add(i));
        let vb = vld1q_f32(b.as_ptr().add(i));
        let vc = vaddq_f32(va, vb);
        vst1q_f32(c.as_mut_ptr().add(i), vc);
        i += 4;
    }

    // Handle remaining elements
    while i < len {
        c[i] = a[i] + b[i];
        i += 1;
    }
}

// Scalar fallback for non-ARM architectures
#[cfg(not(target_arch = "aarch64"))]
fn vvadd_scalar_f32(a: &[f32], b: &[f32], c: &mut [f32]) {
    assert_eq!(a.len(), b.len());
    assert_eq!(a.len(), c.len());

    for i in 0..a.len() {
        c[i] = a[i] + b[i];
    }
}

// Public API that dispatches to the right implementation
pub fn vvadd_f32(a: &[f32], b: &[f32], c: &mut [f32]) {
    #[cfg(target_arch = "aarch64")]
    unsafe {
        vvadd_neon_f32_unrolled(a, b, c);
    }

    #[cfg(not(target_arch = "aarch64"))]
    vvadd_scalar_f32(a, b, c);
}

pub fn vvadd_f64(a: &[f64], b: &[f64], c: &mut [f64]) {
    #[cfg(target_arch = "aarch64")]
    unsafe {
        vvadd_neon_f64(a, b, c);
    }

    #[cfg(not(target_arch = "aarch64"))]
    {
        assert_eq!(a.len(), b.len());
        assert_eq!(a.len(), c.len());
        for i in 0..a.len() {
            c[i] = a[i] + b[i];
        }
    }
}

pub fn vvadd_i32(a: &[i32], b: &[i32], c: &mut [i32]) {
    #[cfg(target_arch = "aarch64")]
    unsafe {
        vvadd_neon_i32(a, b, c);
    }

    #[cfg(not(target_arch = "aarch64"))]
    {
        assert_eq!(a.len(), b.len());
        assert_eq!(a.len(), c.len());
        for i in 0..a.len() {
            c[i] = a[i] + b[i];
        }
    }
}

fn main() {
    // Test with f32
    let size = 1000;
    let a: Vec<f32> = (0..size).map(|i| i as f32).collect();
    let b: Vec<f32> = (0..size).map(|i| (i * 2) as f32).collect();
    let mut c = vec![0.0f32; size];

    vvadd_f32(&a, &b, &mut c);

    println!("Vector addition (f32) results:");
    println!("First 10 elements:");
    for i in 0..10 {
        println!("  c[{}] = {} + {} = {}", i, a[i], b[i], c[i]);
    }

    // Verify correctness
    let correct = c.iter().zip(a.iter().zip(b.iter()))
        .all(|(c_val, (a_val, b_val))| (*c_val - (a_val + b_val)).abs() < 1e-6);

    println!("\nCorrectness check: {}", if correct { "PASSED" } else { "FAILED" });

    #[cfg(target_arch = "aarch64")]
    println!("\nUsing NEON intrinsics (ARM64)");

    #[cfg(not(target_arch = "aarch64"))]
    println!("\nUsing scalar fallback (not ARM64)");

    // Test with i32
    let a_i32: Vec<i32> = (0..100).collect();
    let b_i32: Vec<i32> = (100..200).collect();
    let mut c_i32 = vec![0i32; 100];

    vvadd_i32(&a_i32, &b_i32, &mut c_i32);

    println!("\nVector addition (i32) sample:");
    for i in 0..5 {
        println!("  c[{}] = {} + {} = {}", i, a_i32[i], b_i32[i], c_i32[i]);
    }
}
