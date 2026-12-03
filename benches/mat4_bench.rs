use criterion::{Criterion, black_box, criterion_group, criterion_main};

fn rcmg_mat4_ops(c: &mut Criterion) {
    use rcmg_core::{Mat4, XYZ, XYZW};

    c.bench_function("rcmg mat4 mul mat4", |b| {
        let a = Mat4::from_scale(XYZ::new(2.0, 2.0, 2.0));
        let b_mat = Mat4::from_translation(XYZ::new(1.0, 2.0, 3.0));
        b.iter(|| black_box(a * b_mat))
    });

    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    c.bench_function("rcmg mat4 mul mat4 (SIMD)", |b| {
        let a = Mat4::from_scale(XYZ::new(2.0, 2.0, 2.0));
        let b_mat = Mat4::from_translation(XYZ::new(1.0, 2.0, 3.0));
        b.iter(|| black_box(a.mul_simd(b_mat)))
    });

    c.bench_function("rcmg mat4 mul vec4", |b| {
        let m = Mat4::from_scale(XYZ::new(2.0, 2.0, 2.0));
        let v = XYZW::new(1.0, 2.0, 3.0, 1.0);
        b.iter(|| black_box(m * v))
    });

    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    c.bench_function("rcmg mat4 mul vec4 (SIMD)", |b| {
        let m = Mat4::from_scale(XYZ::new(2.0, 2.0, 2.0));
        let v = XYZW::new(1.0, 2.0, 3.0, 1.0);
        b.iter(|| black_box(m.mul_vec_simd(v)))
    });

    c.bench_function("rcmg mat4 transpose", |b| {
        let m = Mat4::from_translation(XYZ::new(1.0, 2.0, 3.0));
        b.iter(|| black_box(m.transpose()))
    });

    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    c.bench_function("rcmg mat4 transpose (SIMD)", |b| {
        let m = Mat4::from_translation(XYZ::new(1.0, 2.0, 3.0));
        b.iter(|| black_box(m.transpose_simd()))
    });
}

criterion_group!(benches, rcmg_mat4_ops);
criterion_main!(benches);
