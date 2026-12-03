use criterion::{Criterion, black_box, criterion_group, criterion_main};
use rcmg_core::{Mat4, Mat4Simd, XYZW};

fn bench_mat4_simd(c: &mut Criterion) {
    let m1 = Mat4::from_cols(
        XYZW::new(1.0, 2.0, 3.0, 4.0),
        XYZW::new(5.0, 6.0, 7.0, 8.0),
        XYZW::new(9.0, 10.0, 11.0, 12.0),
        XYZW::new(13.0, 14.0, 15.0, 16.0),
    );
    let m2 = Mat4::from_cols(
        XYZW::new(2.0, 0.0, 0.0, 0.0),
        XYZW::new(0.0, 2.0, 0.0, 0.0),
        XYZW::new(0.0, 0.0, 2.0, 0.0),
        XYZW::new(0.0, 0.0, 0.0, 2.0),
    );

    let s1 = Mat4Simd::from_mat4(m1);
    let s2 = Mat4Simd::from_mat4(m2);

    c.bench_function("Mat4Simd mul", |b| {
        b.iter(|| {
            let result = black_box(s1) * black_box(s2);
            black_box(result)
        })
    });

    c.bench_function("Mat4Simd mul (with conversion)", |b| {
        b.iter(|| {
            let s1 = Mat4Simd::from_mat4(black_box(m1));
            let s2 = Mat4Simd::from_mat4(black_box(m2));
            let result = s1 * s2;
            black_box(result.to_mat4())
        })
    });

    c.bench_function("Mat4Simd transpose", |b| {
        b.iter(|| {
            let result = black_box(s1).transpose();
            black_box(result)
        })
    });

    // 对比标准实现
    c.bench_function("Mat4 mul (standard)", |b| {
        b.iter(|| {
            let result = black_box(m1) * black_box(m2);
            black_box(result)
        })
    });

    c.bench_function("Mat4 mul_simd (current)", |b| {
        b.iter(|| {
            let result = black_box(m1).mul_simd(black_box(m2));
            black_box(result)
        })
    });
}

criterion_group!(benches, bench_mat4_simd);
criterion_main!(benches);
