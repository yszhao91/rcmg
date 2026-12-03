use criterion::{Criterion, black_box, criterion_group, criterion_main};

fn rcmg_quat_ops(c: &mut Criterion) {
    use rcmg_core::{Quat, XYZ};

    c.bench_function("rcmg quat mul quat", |b| {
        let a = Quat::from_xyzw(0.5, 0.5, 0.5, 0.5);
        let b_quat = Quat::from_xyzw(0.3, 0.3, 0.3, 0.3);
        b.iter(|| black_box(a * b_quat))
    });

    c.bench_function("rcmg quat mul vec3", |b| {
        let q = Quat::from_xyzw(0.0, 0.707, 0.0, 0.707);
        let v = XYZ::new(1.0, 0.0, 0.0);
        b.iter(|| black_box(q * v))
    });

    c.bench_function("rcmg quat normalize", |b| {
        let q = Quat::from_xyzw(1.0, 2.0, 3.0, 4.0);
        b.iter(|| black_box(q.normalize()))
    });

    c.bench_function("rcmg quat slerp", |b| {
        let a = Quat::from_xyzw(0.0, 0.0, 0.0, 1.0);
        let b_quat = Quat::from_xyzw(0.0, 0.707, 0.0, 0.707);
        b.iter(|| black_box(a.slerp(b_quat, 0.5)))
    });

    c.bench_function("rcmg quat slerp_fast", |b| {
        let a = Quat::from_xyzw(0.0, 0.0, 0.0, 1.0);
        let b_quat = Quat::from_xyzw(0.0, 0.707, 0.0, 0.707);
        b.iter(|| black_box(a.slerp_fast(b_quat, 0.5)))
    });
}

criterion_group!(benches, rcmg_quat_ops);
criterion_main!(benches);
