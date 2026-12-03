use criterion::{Criterion, black_box, criterion_group, criterion_main};

fn rcmg_vec3_ops(c: &mut Criterion) {
    use rcmg_core::XYZ;

    c.bench_function("rcmg vec3 add", |b| {
        let a = XYZ::new(1.0, 2.0, 3.0);
        let b_vec = XYZ::new(4.0, 5.0, 6.0);
        b.iter(|| black_box(a + b_vec))
    });

    c.bench_function("rcmg vec3 mul", |b| {
        let a = XYZ::new(1.0, 2.0, 3.0);
        let scalar = 2.5;
        b.iter(|| black_box(a * scalar))
    });

    c.bench_function("rcmg vec3 dot", |b| {
        let a = XYZ::new(1.0, 2.0, 3.0);
        let b_vec = XYZ::new(4.0, 5.0, 6.0);
        b.iter(|| black_box(a.dot(b_vec)))
    });

    c.bench_function("rcmg vec3 cross", |b| {
        let a = XYZ::new(1.0, 2.0, 3.0);
        let b_vec = XYZ::new(4.0, 5.0, 6.0);
        b.iter(|| black_box(a.cross(b_vec)))
    });

    c.bench_function("rcmg vec3 length", |b| {
        let a = XYZ::new(1.0, 2.0, 3.0);
        b.iter(|| black_box(a.length()))
    });

    c.bench_function("rcmg vec3 normalize", |b| {
        let a = XYZ::new(1.0, 2.0, 3.0);
        b.iter(|| black_box(a.normalize()))
    });
}

criterion_group!(benches, rcmg_vec3_ops);
criterion_main!(benches);
